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

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [values, cleanup] = runPlan(plan, variables, record);
  return [values[values.length - 1], cleanup];
}

/** Returns the value of each node of `plan`, constructed on `record`. */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: unknown[] = [];
  /** Keyed by node index. `nestedNodes` is the field's value with each record replaced by its nested run. */
  const fieldsWithNestedPlan = new Map<
    number,
    {
      readonly item: ReturnType<RunnableField>[0];
      readonly nestedNodes: unknown;
    }
  >();
  const cleanups: CleanupFn[] = [];
  for (const node of plan) {
    switch (node.kind) {
      case 'Field': {
        const field = node.field() as unknown as RunnableField;
        const [item, cleanup] = field({
          data: node.dataIndex == null ? null : values[node.dataIndex],
          parameters: substitute(node.args, variables),
          self: record,
        });
        const nestedPlan = node.nestedPlan;
        if (nestedPlan == null) {
          values.push(item.value);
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
        fieldsWithNestedPlan.set(values.length, { item, nestedNodes });
        values.push(item.value);
        break;
      }
      case 'ApplySelectionSet': {
        const { item, nestedNodes } = fieldsWithNestedPlan.get(
          node.fieldIndex,
        )!;
        const selectionSetIndex = node.selectionSetIndex;
        values.push(
          // This relies on `map` composing: `run` is the nested run of one record.
          item.map(
            nestedNodes,
            (run) => (run as ReadonlyArray<unknown>)[selectionSetIndex],
          ),
        );
        break;
      }
      case 'SelectionSet': {
        values.push(selectionData(node.selectionSet, values));
        break;
      }
    }
  }
  return [values, () => disposeInReverse(cleanups)];
}

function selectionData(
  selectionSet: SelectionSet,
  values: ReadonlyArray<unknown>,
): { readonly [alias: SelectionName]: unknown } {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const { alias, nodeIndex } of selectionSet) {
    data[alias] = values[nodeIndex];
  }
  return data;
}

function substitute(args: Args, variables: Variables): FieldParameters {
  const parameters: { [name: ArgumentName]: JsonValue } = {};
  for (const { name, value } of args) {
    const substituted = argumentValue(value, variables);
    if (substituted !== undefined) {
      parameters[name] = substituted;
    }
  }
  return parameters;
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
    case 'Object': {
      const object: { [key: string]: JsonValue } = {};
      for (const [name, entry] of value.value) {
        object[name] = argumentValue(entry, variables) ?? null;
      }
      return object;
    }
    case 'List':
      return value.value.map((item) => argumentValue(item, variables) ?? null);
  }
}

function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  for (const cleanup of [...cleanups].reverse()) {
    cleanup();
  }
}
