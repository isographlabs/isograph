import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/**
 * Steps that run in order on one record. Each step appends its results to one
 * array of values, which `Selection.valueIndex` indexes.
 */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | LoadableStep;

/**
 * Calls the function of a field declared with `to` and without `@disposable`.
 * The function returns a `ConstructedField`.
 *
 * When `selectedWithoutSelectionSet` is true, the step appends the result of
 * `noSelectionSet`. When `nested` is not null, it returns the plan of the
 * records that the field points to. The step calls `mergedSelectionSet` once,
 * with a `constructRecord` that runs that plan's `steps` on one record. The
 * step then calls `readerSelectionSet` once for each entry of that plan's
 * `selectionSets` and appends each result in order.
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
 * `steps` runs on each record that a field declared with `to` points to.
 * `selectionSets` has one entry for each distinct selection set that readers
 * wrote under the field, and each entry reads the values of `steps`.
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
  readonly data: { readonly [alias: SelectionName]: unknown } | null;
  readonly parameters: ReadonlyArray<unknown>;
  readonly self: unknown;
};

/**
 * What the function of a field declared with `to` returns. `R` is the type of
 * the records that the field points to.
 *
 * `noSelectionSet` returns the value for a reader that wrote no selection set
 * under the field. It is called at most once.
 *
 * `mergedSelectionSet` is called at most once, when a reader wrote a selection
 * set under the field. It calls `constructRecord` once on each record that the
 * field points to. `constructRecord` constructs the fields selected on that
 * record and returns them in a pair with their cleanup, which the caller of
 * `constructRecord` owns. `mergedSelectionSet` returns the results in the
 * field's own structure, in a pair with a cleanup for them.
 *
 * `readerSelectionSet` is called once for each reader that wrote a selection
 * set under the field, with the result of `mergedSelectionSet` as
 * `constructed`. `read` returns the reader's object for the fields constructed
 * on one record, and that object is never null. `readerSelectionSet` returns
 * `constructed` with the constructed fields of each record replaced by the
 * result of `read`.
 *
 * `TConstructed` is the return type of `mergedSelectionSet`. When a field's
 * function is checked against this type, `TConstructed` is `never`, so a
 * `readerSelectionSet` with any type of first parameter is accepted.
 */
export type ConstructedField<R, TConstructed = never> = {
  readonly noSelectionSet: () => unknown;
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<unknown>;
  readonly readerSelectionSet: <C, T extends object>(
    constructed: TConstructed,
    read: (constructedRecord: C) => T,
  ) => unknown;
};

/**
 * The `ConstructedField` of a field whose record exists when the field is
 * constructed. A reader without a selection set receives `value`, and a reader
 * with a selection set receives its object for `record`.
 */
export const applyDirectly = <V, R>(
  value: V,
  record: R,
): {
  readonly noSelectionSet: () => V;
  readonly mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<C>;
  readonly readerSelectionSet: <C, T extends object>(
    constructed: C,
    read: (constructedRecord: C) => T,
  ) => T;
} => ({
  noSelectionSet: () => value,
  mergedSelectionSet: (constructRecord) => constructRecord(record),
  readerSelectionSet: (constructed, read) => read(constructed),
});

const noRecords: ItemCleanupPair<null> = [null, () => {}];

const inactiveVariant: ConstructedField<never> = {
  noSelectionSet: () => null,
  mergedSelectionSet: () => noRecords,
  readerSelectionSet: () => null,
};

/** An active unit variant has a null payload and an empty reader object. */
export function selectVariant(kind: `${string}.${string}`) {
  return ({
    self,
  }: {
    readonly self: { readonly kind: string; readonly value: unknown };
  }): ConstructedField<unknown> =>
    self.kind === kind ? applyDirectly(null, self.value) : inactiveVariant;
}

/** The function of the step whose value is the object of a selection set. */
export const returnData = <D>({ data }: { readonly data: D }): D => data;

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

/**
 * The caller must run the returned cleanup exactly once. A field or reader
 * that throws during construction prevents the caller from receiving the
 * cleanup for earlier steps. A cleanup that throws stops the reverse walk.
 */
export function executeLoadable(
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
    if (step.kind === 'Loadable') {
      values.push(loadableFunction(step, variables, record));
      continue;
    }
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables),
      self: record,
    };
    switch (step.kind) {
      case 'ConstructField': {
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          input,
        );
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(input);
        cleanups.push(cleanup);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructOpaqueField': {
        values.push((step.field as OpaqueFieldFn<FieldInput>)(input));
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(input);
        cleanups.push(cleanup);
        values.push(value);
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

function loadableFunction(
  step: LoadableStep,
  variables: Variables,
  record: unknown,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const captured = step.captured.map((index) => variables[index]);
  return (...parameters) =>
    executeLoadable(step.plan().steps, [...captured, ...parameters], record);
}

/**
 * Calls `mergedSelectionSet`, which constructs the selected fields on each
 * record that the field points to, and appends one result per selection set to
 * `mutableValues`. Returns the cleanup of the constructed fields.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  nested: () => NestedPlan,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = nested();
  const [constructed, disposeConstructed] = constructedField.mergedSelectionSet(
    (record) => runPlan(steps, variables, record),
  );
  for (const read of selectionSets) {
    mutableValues.push(constructedField.readerSelectionSet(constructed, read));
  }
  return disposeConstructed;
}

export function readFields(selectionSet: SelectionSet): Reader {
  return (values) => selectionData(selectionSet, values);
}

function selectionData(
  selectionSet: SelectionSet,
  values: ReadonlyArray<unknown>,
): { readonly [alias: SelectionName]: unknown } {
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
