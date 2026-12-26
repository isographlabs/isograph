import {
  type CleanupFn,
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import { createConstantCell, type ReadonlyCell } from './cell';

/**
 * Steps that run in order on one record. Each step appends its results to one
 * array of values, which `Selection.valueIndex` indexes. In the plan of a `fn`,
 * the array starts with the values that the `fn` captured.
 */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep = FieldStep | LoadableStep;

type FieldStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep;

/**
 * What a store needs, next to the record and the arguments, to find the value
 * of a field again. `name` is the parent and the name of the field, such as
 * `Page<Number>.sum`. A step whose value belongs to one page has none.
 */
type FieldIdentity = { readonly name: string };

/**
 * Calls the function of a field declared with `to` and without `@disposable`.
 * The function returns a `ConstructedField`.
 *
 * `nested` returns the plan of the records that the field points to. The step
 * calls `mergedSelectionSet` once, with a `constructRecord` that runs that
 * plan's `steps` on one record. The step then calls `readerSelectionSet` once
 * for each entry of that plan's `selectionSets` and appends each result in
 * order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly identity: FieldIdentity | null;
  /**
   * The key of the record whose value `field` receives as `self`. `field`
   * receives the record itself when it is null.
   */
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: () => NestedPlan;
};

/**
 * A `ConstructField` step for a field declared with `@disposable`. The field's
 * function returns the `ConstructedField` in a pair with a cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly identity: FieldIdentity | null;
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: () => NestedPlan;
};

/**
 * Calls the function of a field declared without `to` and without
 * `@disposable`, and appends the value that the function returns.
 */
type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn<never>;
  readonly identity: FieldIdentity | null;
  readonly selfKey: string | null;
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
  readonly identity: FieldIdentity | null;
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * The step of a `fn` in a selection set. Its value is a function that runs the
 * steps of `plan` on the record of this step. `capturedVariables` holds indices
 * into the variables with which this step runs. The variables of `plan` are the
 * variables at these indices, then the arguments of the call. `capturedValues`
 * holds indices into the values of the steps before this step. The values at
 * these indices are the first values of `plan`. The function throws after the
 * cleanup of the plan of this step has started. That cleanup also runs the
 * cleanup of each call that the caller has not run yet. Running such a cleanup
 * again does nothing.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  readonly plan: () => NestedPlan;
  readonly capturedVariables: ReadonlyArray<VariableIndex>;
  readonly capturedValues: ReadonlyArray<ValueIndex>;
};

/**
 * `steps` runs on each record that a field declared with `to` points to.
 * `selectionSets` has one entry for each distinct reader of the field. The
 * entry of a reader with a selection set reads the values of `steps`. The entry
 * of a reader without one is `readRecord`, which comes first.
 *
 * A `fn` runs only `steps`. Its value is the last value of `steps`.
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

declare const valueIndexBrand: unique symbol;
/** The position of a value in the values of a plan. */
export type ValueIndex = number & { readonly [valueIndexBrand]: true };

declare const variableIndexBrand: unique symbol;
/** The position of a variable in the variables with which a plan runs. */
export type VariableIndex = number & { readonly [variableIndexBrand]: true };

/** One value for each argument definition of the step's field, in order. */
type Args = ReadonlyArray<ArgumentValue>;

type SelectionSet = ReadonlyArray<Selection>;

type Reader = (constructedRecord: ConstructedRecord) => unknown;

/**
 * What the steps of a plan constructed on `record`. The object is never null,
 * although `record` can be.
 */
type ConstructedRecord = {
  readonly values: Values;
  readonly record: unknown;
};

/** An array of values. Only a `ValueIndex` can read from it. */
type Values = { readonly [index: ValueIndex]: unknown };

/**
 * The property `alias` of a selection set's object holds the value at
 * `valueIndex` in the plan's values.
 */
type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: ValueIndex;
};

/** The object of a selection set. */
type SelectionData = { readonly [alias: SelectionName]: unknown };

type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: VariableIndex }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

/** An array of variables. Only a `VariableIndex` can read from it. */
type Variables = { readonly [index: VariableIndex]: unknown };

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

const noRecords: ItemCleanupPair<null> = [null, noCleanup];

const inactiveVariant: ConstructedField<never> = {
  mergedSelectionSet: () => noRecords,
  readerSelectionSet: () => null,
};

/**
 * An active variant gives the object of its selection set, also when its
 * payload is `null`. An inactive variant gives `null`.
 */
export function selectVariant(kind: `${string}.${string}`) {
  return ({
    self,
  }: {
    readonly self: { readonly kind: string; readonly value: unknown };
  }): ConstructedField<unknown> =>
    self.kind === kind ? applyDirectly(self.value) : inactiveVariant;
}

/** The function of the step of the member `name` of a struct. */
export const selectMember =
  <Name extends string>(name: Name) =>
  ({ self }: { readonly self: { readonly [member in Name]: unknown } }) =>
    applyDirectly(self[name]);

/**
 * The function of the step of the member `name` of a struct when the member is
 * a list. Each item is a record. A reader without a selection set receives the
 * list itself.
 */
export const selectListMember =
  <Name extends string>(name: Name) =>
  ({
    self,
  }: {
    readonly self: { readonly [member in Name]: ReadonlyArray<unknown> };
  }) => ({
    mergedSelectionSet: <C>(
      constructRecord: (record: unknown) => ItemCleanupPair<C>,
    ): ItemCleanupPair<ReadonlyArray<C>> =>
      joinCleanupsOfArray(self[name].map(constructRecord)),
    readerSelectionSet: <C>(
      constructed: ReadonlyArray<C>,
      read: (constructedRecord: C) => unknown,
    ): ReadonlyArray<unknown> =>
      read === readRecord ? self[name] : constructed.map(read),
  });

/** The function of the step whose value is the object of a selection set. */
export const returnData = <D>({
  data,
}: {
  readonly data: ReadonlyCell<D>;
}): D => data.getUnsafe();

type MatchArm = {
  readonly kind: `${string}.${string}`;
  readonly valueIndex: ValueIndex;
};

export function readMatch(arms: ReadonlyArray<MatchArm>): Reader {
  return ({ values }) => {
    for (const { kind, valueIndex } of arms) {
      const value = values[valueIndex];
      if (value != null) {
        return { kind, value };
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
 * Decides whether two uses of a field share its value. `findOrConstruct` starts
 * a use of the value of the field `name` with the arguments `args` on the
 * record with the ID `self`, or on the record `self` when it has no ID. The
 * cleanup in the returned pair ends this use. `construct` returns a new value
 * in a pair with the cleanup of the value itself.
 */
export type Store = {
  readonly findOrConstruct: (
    self: unknown,
    name: string,
    args: ReadonlyArray<unknown>,
    construct: () => ItemCleanupPair<unknown>,
  ) => ItemCleanupPair<unknown>;
};

/** The returned store keeps nothing, so each use has its own value. */
export function createNoopStore(): Store {
  return {
    findOrConstruct: (_self, _name, _args, construct) => construct(),
  };
}

/**
 * Runs `plan` on `record` and returns the last value of the plan. The caller
 * must run the returned cleanup exactly once. A field or reader that throws
 * during construction prevents the caller from receiving the cleanup for
 * earlier steps. A cleanup that throws stops the reverse walk.
 */
export function execute(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  return executeWithCapturedValues(store, plan, variables, record, []);
}

function executeWithCapturedValues(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<unknown> {
  const [{ values }, dispose] = runPlan(
    store,
    plan,
    variables,
    record,
    capturedValues,
  );
  if (values.length === 0) {
    throw new Error('The plan of a `fn` has no value to return.');
  }
  return [values[values.length - 1], dispose];
}

/**
 * Runs each step of `plan` on `record`. The cleanup in the returned pair
 * disposes, in reverse order of construction, everything that the steps and the
 * calls of the plan's `fn`s constructed.
 */
function runPlan(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<
  ConstructedRecord & { readonly values: ReadonlyArray<unknown> }
> {
  const values = [...capturedValues];
  const cleanups = new Set<CleanupFn>();
  // Two steps can return the same function, and the set must hold both.
  const addCleanup = (cleanup: CleanupFn) => cleanups.add(() => cleanup());
  let isCleanedUp = false;
  for (const step of plan) {
    if (step.kind === 'Loadable') {
      values.push(
        constructLoadable(
          store,
          step,
          variables,
          values,
          record,
          cleanups,
          () => isCleanedUp,
        ),
      );
      continue;
    }
    const input: FieldInput = {
      data:
        step.data == null
          ? null
          : createConstantCell(selectionData(step.data, values)),
      parameters: substitute(step.args, variables),
      self:
        step.selfKey == null
          ? record
          : (record as { readonly [key: string]: unknown })[step.selfKey],
    };
    const [value, cleanup] = findOrConstruct(store, step, input);
    addCleanup(cleanup);
    switch (step.kind) {
      case 'ConstructField':
      case 'ConstructDisposableField':
        addCleanup(
          pushSelectionSetResults(
            store,
            values,
            value as ConstructedField<unknown, unknown>,
            step,
            variables,
          ),
        );
        break;
      case 'ConstructOpaqueField':
      case 'ConstructDisposableOpaqueField':
        values.push(value);
        break;
    }
  }
  return [
    { values, record },
    function dispose() {
      isCleanedUp = true;
      disposeInReverse([...cleanups]);
    },
  ];
}

/** Asks `store` for the value of a field that has an identity. */
function findOrConstruct(
  store: Store,
  step: FieldStep,
  input: FieldInput,
): ItemCleanupPair<unknown> {
  const construct = () => callField(step, input);
  return step.identity == null
    ? construct()
    : store.findOrConstruct(
        input.self,
        step.identity.name,
        input.parameters,
        construct,
      );
}

/**
 * Calls the function of the field. The cleanup of a field without
 * `@disposable` does nothing.
 */
function callField(
  step: FieldStep,
  input: FieldInput,
): ItemCleanupPair<unknown> {
  switch (step.kind) {
    case 'ConstructField':
      return [(step.field as FieldFn<FieldInput, unknown>)(input), noCleanup];
    case 'ConstructOpaqueField':
      return [(step.field as OpaqueFieldFn<FieldInput>)(input), noCleanup];
    case 'ConstructDisposableField':
      return (step.field as DisposableFieldFn<FieldInput, unknown>)(input);
    case 'ConstructDisposableOpaqueField':
      return (step.field as DisposableOpaqueFieldFn<FieldInput>)(input);
  }
}

/**
 * Appends the value of each distinct reader of the field to `mutableValues`.
 * `mergedSelectionSet` constructs the selected fields on each record that the
 * field points to. Returns the cleanup of what it constructed.
 */
function pushSelectionSetResults(
  store: Store,
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = step.nested();
  const [constructed, dispose] = constructedField.mergedSelectionSet((record) =>
    runPlan(store, steps, variables, record, []),
  );
  for (const read of selectionSets) {
    mutableValues.push(constructedField.readerSelectionSet(constructed, read));
  }
  return dispose;
}

/** The returned function adds the cleanup of each call to `mutableCleanups`. */
function constructLoadable(
  store: Store,
  step: LoadableStep,
  variables: Variables,
  values: Values,
  record: unknown,
  mutableCleanups: Set<CleanupFn>,
  isCleanedUp: () => boolean,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const capturedVariables = step.capturedVariables.map(
    (index) => variables[index],
  );
  const capturedValues = step.capturedValues.map((index) => values[index]);
  return (...parameters) => {
    if (isCleanedUp()) {
      throw new Error(
        'A `fn` in a selection set was called after the values of that selection set were cleaned up.',
      );
    }
    const [value, dispose] = executeWithCapturedValues(
      store,
      step.plan().steps,
      [...capturedVariables, ...parameters],
      record,
      capturedValues,
    );
    const disposeOnce: CleanupFn = () => {
      if (mutableCleanups.delete(disposeOnce)) {
        dispose();
      }
    };
    mutableCleanups.add(disposeOnce);
    return [value, disposeOnce];
  };
}

/** The reader of a selection without a selection set. */
export const readRecord: Reader = ({ record }) => record;

const wholeRecordPlan: NestedPlan = { steps: [], selectionSets: [readRecord] };

/** The plan of a record that is read only without a selection set. */
export const wholeRecord = (): NestedPlan => wholeRecordPlan;

export function readFields(selectionSet: SelectionSet): Reader {
  return ({ values }) => selectionData(selectionSet, values);
}

function selectionData(
  selectionSet: SelectionSet,
  values: Values,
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
