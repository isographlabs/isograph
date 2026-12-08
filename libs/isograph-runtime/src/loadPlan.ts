import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import type { ArgumentValue } from './normalizationAst';
import type { JsonValue, Variables } from './store';

/**
 * The default export of a `load_plan.ts` artifact: every field an entrypoint constructs. Flat, deduplicated, in
 * dependency order: a node refers only to earlier nodes. Node 0 is the root node, which sits on no record. The last
 * node is the entrypoint's field.
 */
export type LoadPlan = readonly [
  LoadPlanNode & { readonly parentRecord: null },
  ...ReadonlyArray<LoadPlanNode & { readonly parentRecord: number }>,
];

/** A field on a record. */
export type LoadPlanNode = {
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /**
   * The index of the earlier node whose value backs the record the field sits on. `null` only for node 0, the root
   * node, which sits on no record.
   */
  readonly parentRecord: number | null;
  /** `null` for a field with no selection set, and non-empty otherwise. */
  readonly selects: Selects | null;
};

/** The field's arguments by name. */
export type Args = { readonly [name: string]: ArgumentValue };

export type Selects = readonly [Select, ...ReadonlyArray<Select>];
/** `node` is the index of an earlier node, whose value becomes `data[alias]`. */
export type Select = { readonly alias: string; readonly node: number };

/** A field's arguments with the entrypoint's variables substituted. */
export type FieldParameters = { readonly [name: string]: JsonValue };

/** What `loadEntrypoint` calls a field with. */
export type FieldInput = {
  /** The values of the nodes in `selects`, by alias; `null` when `selects` is null. */
  readonly data: unknown;
  readonly parameters: FieldParameters;
  /** The backing data of the record the field sits on; `null` for the root node. */
  readonly self: unknown;
};

/**
 * A field's constructor, as the load plan stores it. Each field declares the precise `data` and `self` its selection
 * set and record give it, so the load plan cannot store them under one parameter type. A parameter of type `never`
 * accepts every field without a cast; `loadEntrypoint` calls it as an `UntypedFieldFn`. The compiler guarantees that
 * the values `loadEntrypoint` passes match what each field declares.
 */
export type FieldFn = (input: never) => ItemCleanupPair<unknown>;
type UntypedFieldFn = (input: FieldInput) => ItemCleanupPair<unknown>;

/** The field of a selection set, and of the REST root node: its value is its data. */
export const identity = ({
  data,
}: {
  readonly data: unknown;
}): ItemCleanupPair<unknown> => [data, () => {}];

/**
 * One forward pass, synchronously: for each node, call its field with `data` (its selects' values), `parameters` (its
 * args with `variables` substituted) and `self` (its parent record's value). Returns the last node's value and a
 * cleanup that calls every field's cleanup once, in reverse order.
 *
 * If a field throws, the fields constructed so far are cleaned up in reverse order and the error is rethrown.
 *
 * The returned cleanup throws if called a second time: a second call means two owners dispose the same value, which is
 * a bug in the caller, and a no-op would hide it.
 */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
): ItemCleanupPair<unknown> {
  const values: unknown[] = [];
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of plan.entries()) {
      // The one place types are erased: see FieldFn.
      const field = node.field() as UntypedFieldFn;
      const [value, cleanup] = field({
        data:
          node.selects == null
            ? null
            : selectionData(node.selects, values, index),
        parameters: substitute(node.args, variables),
        self:
          node.parentRecord == null
            ? null
            : earlierValue(values, node.parentRecord, index),
      });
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

/** The value of node `ref`, which must come before node `index`. */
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
): { readonly [alias: string]: unknown } {
  return Object.fromEntries(
    selects.map(({ alias, node }) => [
      alias,
      earlierValue(values, node, index),
    ]),
  );
}

/**
 * Each argument with `variables` substituted. An argument whose variable is absent from `variables` is omitted: an
 * absent variable is an omitted optional argument.
 */
function substitute(args: Args, variables: Variables): FieldParameters {
  return Object.fromEntries(
    Object.entries(args).flatMap(([name, value]) => {
      const substituted = argumentValue(value, variables);
      return substituted === undefined ? [] : [[name, substituted]];
    }),
  );
}

/** `undefined` when `value` is a variable absent from `variables`. Inside an object or a list, an absent variable is
 * `null`. */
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

/** Calls every cleanup, last first, even if some throw. Returns what they threw, in call order. */
function runInReverse(
  cleanups: ReadonlyArray<CleanupFn>,
): ReadonlyArray<unknown> {
  const errors: unknown[] = [];
  for (let i = cleanups.length - 1; i >= 0; i--) {
    try {
      cleanups[i]?.();
    } catch (error) {
      errors.push(error);
    }
  }
  return errors;
}

/** Throws the one error, or an AggregateError of all of them, so that no error is dropped. */
function throwAll(errors: ReadonlyArray<unknown>, message: string): never {
  if (errors.length === 1) {
    throw errors[0];
  }
  throw new AggregateError(errors, message);
}
