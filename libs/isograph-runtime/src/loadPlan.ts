import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** Each node refers only to earlier nodes. The last node's value is the plan's value. */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  readonly field: () => FieldFn;
  readonly args: Args;
  /** Points to the SelectionSet node whose value the field receives as `data`. */
  readonly dataIndex: number | null;
  /** Runs on each record the field's value points to. */
  readonly nestedPlan: LoadPlan | null;
};

/** Its value is what the field's `map` returns when it picks node `selectionSetIndex` from each record's nested run. */
export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  /** Points to a Field node that has a nested plan. */
  readonly fieldIndex: number;
  /** Points to a SelectionSet node in that field's nested plan. */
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
  /** Points to a Field or ApplySelectionSet node. */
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
  /** The backing data of the record the field is on. */
  readonly self: unknown;
};

/** Takes `never` so that any field's function can be stored as a `FieldFn`. */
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
  /** Set only for a Field node that has a nested plan. */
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
  const last = nodes[nodes.length - 1];
  if (last === undefined) {
    throw new Error('loadEntrypoint: the plan has no nodes.');
  }

  let disposed = false;
  return [
    last.value,
    () => {
      if (disposed) {
        throw new Error(
          'loadEntrypoint: the cleanup should only be called once.',
        );
      }
      disposed = true;
      cleanup();
    },
  ];
}

function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<ConstructedNode>> {
  const nodes: ConstructedNode[] = [];
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of plan.entries()) {
      switch (node.kind) {
        case 'Field': {
          const field = node.field() as unknown as RunnableField;
          const [item, cleanup] = field({
            data:
              node.dataIndex == null
                ? null
                : earlierNode(nodes, node.dataIndex, index).value,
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
          // Registered before `map` runs, so that the catch also cleans up this field if a nested run throws.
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
          const mapNestedNodes = earlierNode(
            nodes,
            node.fieldIndex,
            index,
          ).mapNestedNodes;
          if (mapNestedNodes == null) {
            throw new Error(
              `loadEntrypoint: node ${index} applies a selection set to node ${node.fieldIndex}, which is not a field with a nested plan.`,
            );
          }
          const selectionSetIndex = node.selectionSetIndex;
          nodes.push({
            value: mapNestedNodes(
              (nestedNodes) => nestedNode(nestedNodes, selectionSetIndex).value,
            ),
            mapNestedNodes: null,
          });
          break;
        }
        case 'SelectionSet': {
          nodes.push({
            value: selectionData(node.selectionSet, nodes, index),
            mapNestedNodes: null,
          });
          break;
        }
      }
    }
  } catch (error) {
    throwAll(
      [error, ...runInReverse(cleanups)],
      'loadEntrypoint: a field threw, and cleaning up the constructed fields threw.',
    );
  }
  return [nodes, () => disposeInReverse(cleanups)];
}

function earlierNode(
  nodes: ReadonlyArray<ConstructedNode>,
  ref: number,
  index: number,
): ConstructedNode {
  // Also rejects a negative or fractional `ref`, since `nodes[ref]` is then undefined.
  const node = ref < index ? nodes[ref] : undefined;
  if (node === undefined) {
    throw new Error(
      `loadEntrypoint: node ${index} refers to node ${ref}, which does not come before it.`,
    );
  }
  return node;
}

function nestedNode(
  nestedNodes: ReadonlyArray<ConstructedNode>,
  ref: number,
): ConstructedNode {
  const node = nestedNodes[ref];
  if (node === undefined) {
    throw new Error(`loadEntrypoint: the nested plan has no node ${ref}.`);
  }
  return node;
}

function selectionData(
  selectionSet: SelectionSet,
  nodes: ReadonlyArray<ConstructedNode>,
  index: number,
): { readonly [alias: SelectionName]: unknown } {
  return Object.fromEntries(
    selectionSet.map(({ alias, nodeIndex }) => [
      alias,
      earlierNode(nodes, nodeIndex, index).value,
    ]),
  );
}

/** Drops an argument whose variable is missing from `variables`. */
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

function runInReverse(
  cleanups: ReadonlyArray<CleanupFn>,
): ReadonlyArray<unknown> {
  const errors: unknown[] = [];
  for (const cleanup of [...cleanups].reverse()) {
    try {
      cleanup();
    } catch (error) {
      errors.push(error);
    }
  }
  return errors;
}

function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  const errors = runInReverse(cleanups);
  if (errors.length > 0) {
    throwAll(errors, 'loadEntrypoint: more than one cleanup threw.');
  }
}

function throwAll(errors: ReadonlyArray<unknown>, message: string): never {
  if (errors.length === 1) {
    throw errors[0];
  }
  throw new AggregateError(errors, message);
}
