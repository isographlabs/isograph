import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import { createConstantCell, type ReadonlyCell } from './cell';

/**
 * Steps that run in order on one record. Each step appends its results to one
 * array of values, which `Selection.valueIndex` indexes.
 */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep =
  | FieldStep
  | SelectionSetStep
  | MemberStep
  | SelectVariantStep
  | LoadableStep;

/** Calls the function of a field. */
type FieldStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep;

/**
 * Calls the function of a field declared with `to` and without `@disposable`.
 * The function returns a `ConstructedField`.
 *
 * When `nested` is not null, it returns the plan of the records that the field
 * points to. The step calls `mergedSelectionSet` once, with a `constructRecord`
 * that runs that plan's `steps` on one record. The step then calls
 * `readerSelectionSet` once for each distinct reader and appends each result in
 * order. When `selectedWithoutSelectionSet` is true, the first reader is the
 * one without a selection set, which receives the record itself. The other
 * readers are the entries of that plan's `selectionSets`.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: (() => NestedPlan) | null;
};

/**
 * A `ConstructField` step for a field declared with `@disposable`. The field's
 * function returns the `ConstructedField` in a pair with a cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: (() => NestedPlan) | null;
};

/**
 * Calls the function of a field declared without `to` and without
 * `@disposable`, and appends the value that the function returns.
 */
type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * A `ConstructOpaqueField` step for a field declared with `@disposable`. The
 * field's function returns the value in a pair with a cleanup.
 */
type ConstructDisposableOpaqueFieldStep = {
  readonly kind: 'ConstructDisposableOpaqueField';
  readonly field: DisposableOpaqueFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/** Reads the member `name` of the record, which is a struct. */
type MemberStep =
  | SelectMemberStep
  | SelectNestedMemberStep
  | SelectNestedListMemberStep;

/** Appends the value of the member. */
type SelectMemberStep = {
  readonly kind: 'SelectMember';
  readonly name: string;
};

/**
 * Runs the `steps` of `nested` on the value of the member. Appends one value
 * for each entry of the `selectionSets` of `nested`.
 */
type SelectNestedMemberStep = {
  readonly kind: 'SelectNestedMember';
  readonly name: string;
  readonly nested: () => NestedPlan;
};

/**
 * A `SelectNestedMember` step for a member that is a list. The `steps` of
 * `nested` run on each item. Each value is the list of what an entry of
 * `selectionSets` reads for each item, in the order of the items.
 */
type SelectNestedListMemberStep = {
  readonly kind: 'SelectNestedListMember';
  readonly name: string;
  readonly nested: () => NestedPlan;
};

/** Appends the object of a selection set. */
type SelectionSetStep = {
  readonly kind: 'SelectionSet';
  readonly data: SelectionSet;
};

/**
 * Appends one value for each entry of the `selectionSets` of `nested`. When
 * `variant` is the `kind` of the record of this step, the `steps` of `nested`
 * run on the payload of the record, which is null for a unit variant, and each
 * entry reads their values. Otherwise no step runs and each value is null.
 */
type SelectVariantStep = {
  readonly kind: 'SelectVariant';
  readonly variant: `${string}.${string}`;
  readonly nested: () => NestedPlan;
};

/**
 * Appends a function that runs `plan` on the record of this step. The
 * variables of `plan` are this plan's variables at the indexes in `captured`,
 * then the arguments of the call.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  readonly plan: () => NestedPlan;
  readonly captured: ReadonlyArray<number>;
};

/**
 * `steps` runs on each record that a field declared with `to`, a member or a
 * variant leads to. `selectionSets` has one entry for each distinct selection
 * set that readers wrote under it, and each entry reads the values of `steps`.
 *
 * A step holds a function that returns the `NestedPlan`, so that a step of a
 * `NestedPlan` can hold that same `NestedPlan`.
 */
export type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<Reader>;
};

declare const selectionNameBrand: unique symbol;
export type SelectionName = string & { readonly [selectionNameBrand]: true };

/** One value for each argument definition of the step's field, in order. */
type Args = ReadonlyArray<ArgumentValue>;

type SelectionSet = ReadonlyArray<Selection>;

type Reader = (values: ReadonlyArray<unknown>) => object;

/**
 * The property `alias` of a selection set's object holds the value at
 * `valueIndex` in the plan's values.
 */
type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: number;
};

/** The object of a selection set. */
type SelectionData = { readonly [alias: SelectionName]: unknown };

/** A variable index refers to the loadable's variables array. */
type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: number }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

type Variables = ReadonlyArray<unknown>;

type FieldInput = {
  /**
   * The object of the selection set that the field's declaration reads, in a
   * cell. The objects of nested selection sets are not in cells.
   */
  readonly data: ReadonlyCell<SelectionData> | null;
  readonly parameters: ReadonlyArray<unknown>;
  readonly self: unknown;
};

/**
 * What the function of a field declared with `to` returns. `R` is the type of
 * the records that the field points to.
 *
 * `mergedSelectionSet` is called once. It calls `constructRecord` once on each
 * record that the field points to. `constructRecord` constructs the fields
 * selected on that record and returns an object that holds them, which is never
 * null, in a pair with their cleanup, which the caller of `constructRecord`
 * owns. `mergedSelectionSet` returns the results in the field's own structure,
 * in a pair with a cleanup for them.
 *
 * `readerSelectionSet` is called once for each distinct reader of the field,
 * with the result of `mergedSelectionSet` as `constructed`. `read` returns what
 * the reader receives for one record. For a reader with a selection set, that
 * is an object of the selected fields. For a reader without one, it is the
 * record itself. `readerSelectionSet` returns `constructed` with the result of
 * `constructRecord` for each record replaced by the result of `read`.
 *
 * `TConstructed` is the return type of `mergedSelectionSet`. When a field's
 * function is checked against this type, `TConstructed` is `never`, so a
 * `readerSelectionSet` with any type of first parameter is accepted.
 */
export type ConstructedField<R, TConstructed = never> = {
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<unknown>;
  readonly readerSelectionSet: <C, T>(
    constructed: TConstructed,
    read: (constructedRecord: C) => T,
  ) => unknown;
};

/**
 * The `ConstructedField` of a field whose record exists when the field is
 * constructed. A reader without a selection set receives `record`, and a reader
 * with a selection set receives its object for `record`.
 */
export const applyDirectly = <R>(
  record: R,
): {
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<C>;
  readonly readerSelectionSet: <C, T>(
    constructed: C,
    read: (constructedRecord: C) => T,
  ) => T;
} => ({
  mergedSelectionSet: (constructRecord) => constructRecord(record),
  readerSelectionSet: (constructed, read) => read(constructed),
});

const noCleanup: CleanupFn = () => {};

type EnumValue = { readonly kind: string; readonly value: unknown };

type StructValue = { readonly [member: string]: unknown };

type MatchArm = {
  readonly kind: `${string}.${string}`;
  readonly valueIndex: number;
  readonly payload: 'Unit' | 'Selected';
};

export function readMatch(arms: ReadonlyArray<MatchArm>): Reader {
  return (values) => {
    for (const { kind, valueIndex, payload } of arms) {
      const selected = values[valueIndex];
      if (selected != null) {
        return { kind, value: payload === 'Unit' ? null : selected };
      }
    }
    throw new Error('The record did not match any declared variant.');
  };
}

// A step stores its field as one of these types with `never` as the input type,
// because every field's function is assignable to that type. The executor calls
// the field through the same type with `FieldInput` as the input type. For a
// field declared with `to`, `TConstructed` is `never` on the step and `unknown`
// at the call, where the executor passes the result of `mergedSelectionSet` to
// `readerSelectionSet`.

type FieldFn<TInput, TConstructed> = (
  input: TInput,
) => ConstructedField<unknown, TConstructed>;

type DisposableFieldFn<TInput, TConstructed> = (
  input: TInput,
) => ItemCleanupPair<ConstructedField<unknown, TConstructed>>;

type OpaqueFieldFn<TInput> = (input: TInput) => unknown;

type DisposableOpaqueFieldFn<TInput> = (
  input: TInput,
) => ItemCleanupPair<unknown>;

/** The first argument of a top-level `fn`. */
export type Environment = { readonly store: Store };

/**
 * Runs `plan` on `record` and can keep what the plan constructs. The caller
 * must run the returned cleanup exactly once.
 */
export type Store = {
  readonly execute: (
    plan: ExecutionPlan,
    variables: Variables,
    record: unknown,
  ) => ItemCleanupPair<unknown>;
};

/**
 * The returned store keeps nothing, so each call constructs everything. A field
 * or reader that throws during construction prevents the caller from receiving
 * the cleanup for earlier steps. A cleanup that throws stops the reverse walk.
 */
export function createNoopStore(): Store {
  return { execute };
}

function execute(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [values, dispose] = runPlan(plan, variables, record);
  return [values[values.length - 1], dispose];
}

/**
 * Runs each step of `plan` on `record`. Returns the plan's values in a pair
 * with a cleanup that disposes, in reverse order, everything the steps
 * constructed.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          fieldInput(step, values, variables, record),
        );
        cleanups.push(
          pushSelectionSetResults(values, constructedField, step, variables),
        );
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(fieldInput(step, values, variables, record));
        cleanups.push(cleanup);
        cleanups.push(
          pushSelectionSetResults(values, constructedField, step, variables),
        );
        break;
      }
      case 'ConstructOpaqueField': {
        values.push(
          (step.field as OpaqueFieldFn<FieldInput>)(
            fieldInput(step, values, variables, record),
          ),
        );
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(fieldInput(step, values, variables, record));
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
      case 'SelectionSet': {
        values.push(selectionData(step.data, values));
        break;
      }
      case 'SelectMember': {
        values.push((record as StructValue)[step.name]);
        break;
      }
      case 'SelectNestedMember': {
        const member = (record as StructValue)[step.name];
        cleanups.push(
          pushNestedResults(values, step.nested(), variables, member),
        );
        break;
      }
      case 'SelectNestedListMember': {
        const { steps, selectionSets } = step.nested();
        const items = (record as StructValue)[
          step.name
        ] as ReadonlyArray<unknown>;
        const constructed = items.map((item) =>
          runPlan(steps, variables, item),
        );
        cleanups.push(...constructed.map(([, cleanup]) => cleanup));
        values.push(
          ...selectionSets.map((read) =>
            constructed.map(([itemValues]) => read(itemValues)),
          ),
        );
        break;
      }
      case 'SelectVariant': {
        const { kind, value } = record as EnumValue;
        const nested = step.nested();
        if (kind !== step.variant) {
          values.push(...nested.selectionSets.map(() => null));
          break;
        }
        cleanups.push(pushNestedResults(values, nested, variables, value));
        break;
      }
      case 'Loadable': {
        values.push(loadableFunction(step, variables, record));
        break;
      }
    }
  }
  return [
    values,
    function dispose() {
      disposeInReverse(cleanups);
    },
  ];
}

/**
 * Runs the `steps` of `nested` on `record`. Appends what each entry of its
 * `selectionSets` reads to `mutableValues`. Returns the cleanup of the steps.
 */
function pushNestedResults(
  mutableValues: Array<unknown>,
  { steps, selectionSets }: NestedPlan,
  variables: Variables,
  record: unknown,
): CleanupFn {
  const [values, cleanup] = runPlan(steps, variables, record);
  mutableValues.push(...selectionSets.map((read) => read(values)));
  return cleanup;
}

function fieldInput(
  step: FieldStep,
  values: ReadonlyArray<unknown>,
  variables: Variables,
  record: unknown,
): FieldInput {
  return {
    data:
      step.data == null
        ? null
        : createConstantCell(selectionData(step.data, values)),
    parameters: substitute(step.args, variables),
    self: record,
  };
}

function loadableFunction(
  step: LoadableStep,
  variables: Variables,
  record: unknown,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const captured = step.captured.map((index) => variables[index]);
  return (...parameters) =>
    execute(step.plan().steps, [...captured, ...parameters], record);
}

/**
 * What `constructRecord` returns when a reader without a selection set receives
 * the record. The object is never null, although `record` can be.
 */
type KeptRecord = { readonly record: unknown };

const readRecord = ({ record }: KeptRecord): unknown => record;

type KeptRecordAndValues = KeptRecord & {
  readonly values: ReadonlyArray<unknown>;
};

/**
 * Appends the value of each distinct reader of the field to `mutableValues`,
 * first the reader without a selection set and then one for each selection set.
 * `mergedSelectionSet` constructs the selected fields on each record that the
 * field points to. Returns the cleanup of what it constructed.
 *
 * That cleanup can keep everything that `constructRecord` returned in memory,
 * so `constructRecord` returns the record only when a reader receives it.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
): CleanupFn {
  if (step.nested == null) {
    const [constructed, dispose] = constructedField.mergedSelectionSet(
      (record): ItemCleanupPair<KeptRecord> => [{ record }, noCleanup],
    );
    mutableValues.push(
      constructedField.readerSelectionSet(constructed, readRecord),
    );
    return dispose;
  }

  const { steps, selectionSets } = step.nested();
  if (!step.selectedWithoutSelectionSet) {
    const [constructed, dispose] = constructedField.mergedSelectionSet(
      (record) => runPlan(steps, variables, record),
    );
    for (const read of selectionSets) {
      mutableValues.push(
        constructedField.readerSelectionSet(constructed, read),
      );
    }
    return dispose;
  }

  const [constructed, dispose] = constructedField.mergedSelectionSet(
    (record): ItemCleanupPair<KeptRecordAndValues> => {
      const [values, disposeValues] = runPlan(steps, variables, record);
      return [{ record, values }, disposeValues];
    },
  );
  mutableValues.push(
    constructedField.readerSelectionSet(constructed, readRecord),
  );
  for (const read of selectionSets) {
    mutableValues.push(
      constructedField.readerSelectionSet(
        constructed,
        ({ values }: KeptRecordAndValues) => read(values),
      ),
    );
  }
  return dispose;
}

export function readFields(selectionSet: SelectionSet): Reader {
  return (values) => selectionData(selectionSet, values);
}

function selectionData(
  selectionSet: SelectionSet,
  values: ReadonlyArray<unknown>,
): SelectionData {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const { alias, valueIndex } of selectionSet) {
    data[alias] = values[valueIndex];
  }
  return data;
}

function substitute(args: Args, variables: Variables): ReadonlyArray<unknown> {
  return args.map((value) => argumentValue(value, variables));
}

function argumentValue(value: ArgumentValue, variables: Variables): unknown {
  switch (value.kind) {
    case 'Variable':
      return variables[value.index];
    case 'Literal':
      return value.value;
    case 'Object':
      return Object.fromEntries(
        value.value.map(([name, entry]) => [
          name,
          argumentValue(entry, variables),
        ]),
      );
    case 'List':
      return value.value.map((item) => argumentValue(item, variables));
  }
}

function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  for (let index = cleanups.length - 1; index >= 0; index--) {
    cleanups[index]!();
  }
}
