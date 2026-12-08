import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** Deduplicated and in dependency order: a node refers only to earlier nodes. The last node is the entrypoint's field. */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /** The index of the earlier node whose value is `self`. `null` for a field on the root record, whose `self` is null. */
  readonly parentRecord: number | null;
  /** Empty for a field with no selection set. */
  readonly selects: Selects;
};

/** The field that builds a selection set's value on the record `parentRecord` backs. */
export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly field: () => FieldFn;
  readonly parentRecord: number;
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
};

/**
 * Each field declares its own `data` and `self` types, so the plan stores fields under a `never` parameter, which accepts
 * every field without a cast. The compiler guarantees that what `loadEntrypoint` passes matches each declaration.
 */
export type FieldFn = (input: never) => ItemCleanupPair<unknown>;
type UntypedFieldFn = (input: FieldInput) => ItemCleanupPair<unknown>;

/** The field of a selection set: its value is the object of the values the selection set selects. */
export const identity = ({
  data,
}: {
  readonly data: unknown;
}): ItemCleanupPair<unknown> => [data, () => {}];

/** The returned cleanup throws on a second call: two owners disposing one value is a caller bug that a no-op would hide. */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
): ItemCleanupPair<unknown> {
  const values: unknown[] = [];
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of plan.entries()) {
      const field = node.field() as UntypedFieldFn;
      const [value, cleanup] = field(
        fieldInput(node, values, index, variables),
      );
      values.push(value);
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
    values[values.length - 1],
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

function fieldInput(
  node: LoadPlanNode,
  values: ReadonlyArray<unknown>,
  index: number,
  variables: Variables,
): FieldInput {
  switch (node.kind) {
    case 'Field':
      return {
        data: selectionData(node.selects, values, index),
        parameters: substitute(node.args, variables),
        self:
          node.parentRecord == null
            ? null
            : earlierValue(values, node.parentRecord, index),
      };
    case 'SelectionSet':
      return {
        data: selectionData(node.selects, values, index),
        parameters: {},
        self: earlierValue(values, node.parentRecord, index),
      };
  }
}

function earlierValue(
  values: ReadonlyArray<unknown>,
  ref: number,
  index: number,
): unknown {
  if (!Number.isInteger(ref) || ref < 0 || ref >= index) {
    throw new Error(
      `loadEntrypoint: node ${index} refers to node ${ref}, which does not come before it.`,
    );
  }
  return values[ref];
}

function selectionData(
  selects: Selects,
  values: ReadonlyArray<unknown>,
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
