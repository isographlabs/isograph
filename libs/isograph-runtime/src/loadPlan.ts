import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/**
 * Deduplicated and in dependency order: a node refers only to earlier nodes. A run from node `i` constructs, in index
 * order, every node `i` reaches through `data` and `selects` (not through `selectionSet`), all on one record, and its
 * value is node `i`'s value. The entrypoint runs from the last node; a field runs from its `selectionSet`.
 */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /** The index of the field's own selection set, whose value becomes `data`. `null` when the field's literal has no braces. */
  readonly data: number | null;
  /**
   * The index of the selection set written under the field at this use site, which `getSelectionSet` runs from. `null`
   * when none is written: `name`, not `name {}`.
   */
  readonly selectionSet: number | null;
};

export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selects: Selects;
};

declare const selectionNameBrand: unique symbol;
/** An alias in a selection set. */
export type SelectionName = string & { readonly [selectionNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

export type Args = { readonly [name: ArgumentName]: ArgumentValue };

/** Each value is the index of an earlier node, whose value becomes `data[alias]`. */
export type Selects = { readonly [alias: SelectionName]: number };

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
  /** The backing data of the record the field sits on. */
  readonly self: unknown;
  /** Loads the field's `selectionSet` on the record given, and returns the selection set's value. */
  readonly getSelectionSet:
    | ((record: unknown) => ItemCleanupPair<unknown>)
    | null;
};

/**
 * Each field declares its own `data` and `self` types, so the plan stores fields under a `never` parameter, which accepts
 * every field without a cast. The compiler guarantees that what `loadEntrypoint` passes matches each declaration.
 */
export type FieldFn = (input: never) => ItemCleanupPair<unknown>;
type UntypedFieldFn = (input: FieldInput) => ItemCleanupPair<unknown>;

/** The returned cleanup throws on a second call: two owners disposing one value is a caller bug that a no-op would hide. */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  return loadFrom(plan, reachable(plan, plan.length - 1), variables, record);
}

/** Constructs `nodes`, a run's nodes in index order, on `record`. The run's value is the last node's value. */
function loadFrom(
  plan: LoadPlan,
  nodes: ReadonlyArray<readonly [number, LoadPlanNode]>,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const values = new Map<number, unknown>();
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of nodes) {
      const [value, cleanup] = construct(
        plan,
        node,
        values,
        index,
        variables,
        record,
      );
      values.set(index, value);
      cleanups.push(cleanup);
    }
  } catch (error) {
    throwAll(
      [error, ...runInReverse(cleanups)],
      'loadEntrypoint: a field threw, and cleaning up the constructed fields threw.',
    );
  }

  let disposed = false;
  return [
    values.get(nodes[nodes.length - 1]?.[0] ?? -1),
    () => {
      if (disposed) {
        throw new Error(
          'loadEntrypoint: the cleanup should only be called once.',
        );
      }
      disposed = true;
      const errors = runInReverse(cleanups);
      if (errors.length > 0) {
        throwAll(errors, 'loadEntrypoint: more than one field cleanup threw.');
      }
    },
  ];
}

/** The nodes a run from `root` constructs: those `root` reaches through `data` and `selects`, in index order. */
function reachable(
  plan: LoadPlan,
  root: number,
): ReadonlyArray<readonly [number, LoadPlanNode]> {
  const reached = new Map<number, LoadPlanNode>();
  const pending = [root];
  for (let index = pending.pop(); index !== undefined; index = pending.pop()) {
    const node = plan[index];
    if (node === undefined) {
      throw new Error(`loadEntrypoint: node ${index} does not exist.`);
    }
    if (!reached.has(index)) {
      reached.set(index, node);
      pending.push(...references(node));
    }
  }
  return [...reached].sort(([a], [b]) => a - b);
}

/** The nodes whose values `node` reads in the same run. */
function references(node: LoadPlanNode): ReadonlyArray<number> {
  switch (node.kind) {
    case 'Field':
      return node.data == null ? [] : [node.data];
    case 'SelectionSet':
      return Object.values(node.selects);
  }
}

function construct(
  plan: LoadPlan,
  node: LoadPlanNode,
  values: ReadonlyMap<number, unknown>,
  index: number,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  switch (node.kind) {
    case 'Field': {
      const field = node.field() as UntypedFieldFn;
      const nodes =
        node.selectionSet == null
          ? null
          : reachable(plan, earlierIndex(node.selectionSet, index));
      return field({
        data: node.data == null ? null : earlierValue(values, node.data, index),
        parameters: substitute(node.args, variables),
        self: record,
        getSelectionSet:
          nodes == null
            ? null
            : (target) => loadFrom(plan, nodes, variables, target),
      });
    }
    case 'SelectionSet':
      return [selectionData(node.selects, values, index), () => {}];
  }
}

function earlierIndex(ref: number, index: number): number {
  if (!Number.isInteger(ref) || ref < 0 || ref >= index) {
    throw new Error(
      `loadEntrypoint: node ${index} refers to node ${ref}, which does not come before it.`,
    );
  }
  return ref;
}

function earlierValue(
  values: ReadonlyMap<number, unknown>,
  ref: number,
  index: number,
): unknown {
  return values.get(earlierIndex(ref, index));
}

function selectionData(
  selects: Selects,
  values: ReadonlyMap<number, unknown>,
  index: number,
): { readonly [alias: SelectionName]: unknown } {
  return Object.fromEntries(
    Object.entries(selects).map(([alias, node]) => [
      alias,
      earlierValue(values, node, index),
    ]),
  );
}

/** An absent variable is an omitted optional argument. */
function substitute(args: Args, variables: Variables): FieldParameters {
  return Object.fromEntries(
    Object.entries(args).flatMap(([name, value]) => {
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

function throwAll(errors: ReadonlyArray<unknown>, message: string): never {
  if (errors.length === 1) {
    throw errors[0];
  }
  throw new AggregateError(errors, message);
}
