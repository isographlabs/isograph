import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nestedPlan: LoadPlan | null;
};

export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  readonly fieldIndex: number;
  readonly selectionSetIndex: number;
};

export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selectionSet: SelectionSet;
};

declare const selectionNameBrand: unique symbol;
export type SelectionName = string & { readonly [selectionNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

export type Args = ReadonlyArray<{
  readonly name: ArgumentName;
  readonly value: ArgumentValue;
}>;

export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly nodeIndex: number;
}>;

export type FieldParameters = { readonly [name: ArgumentName]: JsonValue };

export type ArgumentValue =
  | { readonly kind: 'Variable'; readonly name: VariableName }
  | { readonly kind: 'Literal'; readonly value: number | boolean | null }
  | { readonly kind: 'String'; readonly value: string }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

declare const variableNameBrand: unique symbol;
export type VariableName = string & { readonly [variableNameBrand]: true };

export type Variables = { readonly [name: VariableName]: JsonValue };

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue };

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};

export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

type RunnableField = (input: FieldInput) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
}>;

type ConstructedNode = {
  readonly value: unknown;
  readonly mapNestedNodes:
    | ((
        pick: (nestedNodes: ReadonlyArray<ConstructedNode>) => unknown,
      ) => unknown)
    | null;
};

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [nodes, cleanup] = runPlan(plan, variables, record);
  return [nodes[nodes.length - 1]!.value, cleanup];
}

function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<ConstructedNode>> {
  const nodes: ConstructedNode[] = [];
  const cleanups: CleanupFn[] = [];
  for (const node of plan) {
    switch (node.kind) {
      case 'Field': {
        const field = node.field() as unknown as RunnableField;
        const [item, cleanup] = field({
          data: node.dataIndex == null ? null : nodes[node.dataIndex]!.value,
          parameters: substitute(node.args, variables),
          self: record,
        });
        const nestedPlan = node.nestedPlan;
        if (nestedPlan == null) {
          nodes.push({ value: item.value, mapNestedNodes: null });
          cleanups.push(cleanup);
          break;
        }
        const nestedCleanups: CleanupFn[] = [];
        cleanups.push(() => disposeInReverse([cleanup, ...nestedCleanups]));
        const nestedNodes = item.map(item.value, (target) => {
          const [run, runCleanup] = runPlan(nestedPlan, variables, target);
          nestedCleanups.push(runCleanup);
          return run;
        });
        nodes.push({
          value: item.value,
          // This relies on `map` composing: `run` is the nested nodes of one record.
          mapNestedNodes: (pick) =>
            item.map(nestedNodes, (run) =>
              pick(run as ReadonlyArray<ConstructedNode>),
            ),
        });
        break;
      }
      case 'ApplySelectionSet': {
        const selectionSetIndex = node.selectionSetIndex;
        nodes.push({
          value: nodes[node.fieldIndex]!.mapNestedNodes!(
            (nestedNodes) => nestedNodes[selectionSetIndex]!.value,
          ),
          mapNestedNodes: null,
        });
        break;
      }
      case 'SelectionSet': {
        nodes.push({
          value: selectionData(node.selectionSet, nodes),
          mapNestedNodes: null,
        });
        break;
      }
    }
  }
  return [nodes, () => disposeInReverse(cleanups)];
}

function selectionData(
  selectionSet: SelectionSet,
  nodes: ReadonlyArray<ConstructedNode>,
): { readonly [alias: SelectionName]: unknown } {
  return Object.fromEntries(
    selectionSet.map(({ alias, nodeIndex }) => [
      alias,
      nodes[nodeIndex]!.value,
    ]),
  );
}

function substitute(args: Args, variables: Variables): FieldParameters {
  return Object.fromEntries(
    args.flatMap(({ name, value }) => {
      const substituted = argumentValue(value, variables);
      return substituted === undefined ? [] : [[name, substituted]];
    }),
  );
}

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
): JsonValue | undefined {
  switch (value.kind) {
    case 'Variable':
      return Object.hasOwn(variables, value.name)
        ? variables[value.name]
        : undefined;
    case 'Literal':
    case 'String':
      return value.value;
    case 'Object':
      return Object.fromEntries(
        value.value.map(([name, entry]) => [
          name,
          argumentValue(entry, variables) ?? null,
        ]),
      );
    case 'List':
      return value.value.map((item) => argumentValue(item, variables) ?? null);
  }
}

function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  for (const cleanup of [...cleanups].reverse()) {
    cleanup();
  }
}
