import {
  type CleanupFn,
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import {
  createReferenceCountedPointer,
  type ReferenceCountedPointer,
} from '@isograph/reference-counted-pointer';
import { createConstantCell, type DataCell, type ReadonlyCell } from './cell';
import type { Equal } from './isoTypes';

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
 * `Page<Number>.sum`. `equal` has the comparison of each argument, in the order
 * of `args`. A step whose value belongs to one page has none.
 */
type FieldIdentity = {
  readonly name: string;
  readonly equal: ReadonlyArray<Equal<never>>;
};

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
 * these indices are the first values of `plan`.
 *
 * The function can be called while the plan of this step or a field that
 * selected the function uses it. When the last use ends, the calls that are
 * still open are cleaned up. Running the cleanup of such a call again does
 * nothing. A later call throws.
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
 * A `fn` runs only `steps`. A call returns the last value of `steps` in a cell.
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
type Values = { readonly [index: ValueIndex]: PlanValue };

/** `null` when the value needs nothing that has a cleanup. */
type Pointer = ReferenceCountedPointer<unknown> | null;

/**
 * The values of one step have one `pointer`, whose cleanup is the one of the
 * step. The plan has one reference to it, and each field or `fn` that reads the
 * value has its own. The value of a step without a cleanup needs only the field
 * that its record came from, so `pointer` is the one of this field.
 */
type PlanValue = { readonly value: unknown; readonly pointer: Pointer };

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
  readonly data: DataCell<SelectionData> | null;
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

/**
 * The `ConstructedField` of a field whose record is computed from `data`.
 * `recordOf` returns the record for an object of `data`. It must be pure,
 * because a store can call it again for a later object.
 */
export const applyCell = <T, R>(
  data: DataCell<T>,
  recordOf: (value: T) => R,
): ReturnType<typeof applyDirectly<R>> =>
  applyDirectly(recordOf(data.getUnsafe()));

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
      const { value } = values[valueIndex]!;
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
 * record with the ID `self`, or on the record `self` when it has no ID. `equal`
 * has a function for each argument, which says whether two values of this
 * argument are equal. The cleanup in the returned pair ends this use.
 * `construct` returns a new value in a pair with the cleanup of the value
 * itself.
 */
export type Store = {
  readonly findOrConstruct: (
    self: unknown,
    name: string,
    args: ReadonlyArray<unknown>,
    equal: ReadonlyArray<Equal<unknown>>,
    construct: () => ItemCleanupPair<unknown>,
  ) => ItemCleanupPair<unknown>;
};

/** The returned store keeps nothing, so each use has its own value. */
export function createNoopStore(): Store {
  return {
    findOrConstruct: (_self, _name, _args, _equal, construct) => construct(),
  };
}

/**
 * Runs `plan` on `record` and returns the last value of the plan in a cell,
 * because a store can change it. For now, no store does. The caller
 * must run the returned cleanup exactly once. A cleanup that throws stops the
 * reverse walk.
 *
 * A field or reader must not throw during construction. If it does, the caller
 * does not receive the cleanup of the earlier steps. They are never cleaned up,
 * and neither is what they use, such as the request that returned the record or
 * the values that a `fn` captured. `readMatch` throws for a variant that the
 * project does not declare.
 */
export function execute(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyCell<unknown>> {
  return executeWithCapturedValues(store, plan, variables, record, null, []);
}

function executeWithCapturedValues(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  source: Pointer,
  capturedValues: ReadonlyArray<PlanValue>,
): ItemCleanupPair<ReadonlyCell<unknown>> {
  const [{ values }, dispose] = runPlan(
    store,
    plan,
    variables,
    record,
    source,
    capturedValues,
  );
  const last = values.at(-1);
  if (last == null) {
    throw new Error('The plan of a `fn` has no value to return.');
  }
  return [createConstantCell(last.value), dispose];
}

/**
 * Runs each step of `plan` on `record`. `source` is the field that `record`
 * came from, or `null` for the record of a top-level `fn`. The cleanup in the
 * returned pair ends the use of each step by the plan, in reverse order. A step
 * is cleaned up when its last use has ended.
 */
function runPlan(
  store: Store,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  source: Pointer,
  capturedValues: ReadonlyArray<PlanValue>,
): ItemCleanupPair<
  ConstructedRecord & { readonly values: ReadonlyArray<PlanValue> }
> {
  const values = [...capturedValues];
  const cleanups: Array<CleanupFn> = [];
  for (const step of plan) {
    const [stepValues, cleanup] = runStep(
      store,
      step,
      variables,
      values,
      record,
      source,
    );
    let pointer = source;
    if (cleanup !== noCleanup) {
      const [own, endUse] = createReferenceCountedPointer([null, cleanup]);
      pointer = own;
      cleanups.push(endUse);
    }
    for (const value of stepValues) {
      values.push({ value, pointer });
    }
  }
  return [
    { values, record },
    cleanups.length === 0 ? noCleanup : () => disposeInReverse(cleanups),
  ];
}

/**
 * Returns the values of the step, in order. The cleanup is `noCleanup` only if
 * the values need nothing but `source`.
 */
function runStep(
  store: Store,
  step: ExecutionPlanStep,
  variables: Variables,
  values: Values,
  record: unknown,
  source: Pointer,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  if (step.kind === 'Loadable') {
    const [load, cleanup] = constructLoadable(
      store,
      step,
      variables,
      values,
      record,
      source,
    );
    return [[load], cleanup];
  }
  const field = findOrConstruct(store, step, variables, values, record, source);
  switch (step.kind) {
    case 'ConstructField':
    case 'ConstructDisposableField':
      return selectionSetResults(
        store,
        field as ItemCleanupPair<ConstructedField<unknown, unknown>>,
        step,
        variables,
        source,
      );
    case 'ConstructOpaqueField':
    case 'ConstructDisposableOpaqueField':
      return [[field[0]], field[1]];
  }
}

/**
 * Starts a use of the value of the field. Asks `store` for the value if the
 * field has an identity.
 */
function findOrConstruct(
  store: Store,
  step: FieldStep,
  variables: Variables,
  values: Values,
  record: unknown,
  source: Pointer,
): ItemCleanupPair<unknown> {
  const parameters = substitute(step.args, variables);
  const self =
    step.selfKey == null
      ? record
      : (record as { readonly [key: string]: unknown })[step.selfKey];
  return step.identity == null
    ? constructField(step, self, parameters, values, source)
    : store.findOrConstruct(
        self,
        step.identity.name,
        parameters,
        // The compiler writes the comparison of the type of each parameter.
        step.identity.equal as ReadonlyArray<Equal<unknown>>,
        () => constructField(step, self, parameters, values, source),
      );
}

/**
 * Calls the function of the field. The value uses what the field selected, and
 * also `source` if the function receives the record itself. The cleanup of the
 * field runs first, and then these uses end.
 *
 * A value without an identity belongs to one plan. If it has no cleanup and
 * selected nothing, the cleanup is `noCleanup`, and the plan uses `source`.
 */
function constructField(
  step: FieldStep,
  self: unknown,
  parameters: ReadonlyArray<unknown>,
  values: Values,
  source: Pointer,
): ItemCleanupPair<unknown> {
  const [value, cleanup] = callField(step, {
    data:
      step.data == null
        ? null
        : (createConstantCell(
            selectionData(step.data, values),
          ) as DataCell<SelectionData>),
    parameters,
    self,
  });
  if (step.identity == null && step.data == null && cleanup === noCleanup) {
    return [value, noCleanup];
  }
  const received = (step.data ?? []).map(
    ({ valueIndex }) => values[valueIndex]!.pointer,
  );
  if (step.selfKey == null) {
    received.unshift(source);
  }
  const endUses = received.map((pointer) => use(pointer)[1]);
  return [
    value,
    () => {
      cleanup();
      disposeInReverse(endUses);
    },
  ];
}

function use(pointer: Pointer): ItemCleanupPair<Pointer> {
  if (pointer == null) {
    return [null, noCleanup];
  }
  const reference = pointer.cloneIfNotDisposed();
  if (reference == null) {
    throw new Error(
      'A field was constructed on a record after the cleanup of the field that the record came from.',
    );
  }
  return reference;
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
 * Returns the value of each distinct reader of the field. `mergedSelectionSet`
 * constructs the selected fields on each record that the field points to. The
 * cleanup ends them, and then the use of the field. Each record has its own use
 * of the field, because the cleanup can run while a record is constructed.
 */
function selectionSetResults(
  store: Store,
  field: ItemCleanupPair<ConstructedField<unknown, unknown>>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
  source: Pointer,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const [constructedField, cleanupField] = field;
  const { steps, selectionSets } = step.nested();
  const [pointer, endUse] =
    cleanupField === noCleanup && source != null
      ? use(source)
      : createReferenceCountedPointer(field);
  const [constructed, dispose] = constructedField.mergedSelectionSet(
    (record) => {
      const [own, endOwnUse] = use(pointer);
      const [constructedRecord, disposeRecord] = runPlan(
        store,
        steps,
        variables,
        record,
        own,
        [],
      );
      return [constructedRecord, joinCleanups(disposeRecord, endOwnUse)];
    },
  );
  const values = selectionSets.map((read) =>
    constructedField.readerSelectionSet(constructed, read),
  );
  return [
    values,
    cleanupField === noCleanup
      ? joinCleanups(dispose, endUse)
      : () => {
          dispose();
          endUse();
        },
  ];
}

/**
 * Returns a cleanup that runs `cleanup` and then ends the use of what it needs.
 * Without a cleanup, the use ends now.
 */
function joinCleanups(cleanup: CleanupFn, endUse: CleanupFn): CleanupFn {
  if (cleanup === noCleanup) {
    endUse();
    return noCleanup;
  }
  return () => {
    cleanup();
    endUse();
  };
}

/**
 * The cleanup in the returned pair is the end of the last use of the function.
 * It ends the open calls, and then the use of what the function captured. Each
 * call has its own uses too, because this cleanup can run during a call. Such a
 * call ends as soon as it has constructed its value.
 */
function constructLoadable(
  store: Store,
  step: LoadableStep,
  variables: Variables,
  values: Values,
  record: unknown,
  source: Pointer,
): ItemCleanupPair<
  (
    ...parameters: ReadonlyArray<unknown>
  ) => ItemCleanupPair<ReadonlyCell<unknown>>
> {
  const capturedVariables = step.capturedVariables.map(
    (index) => variables[index],
  );
  const [captured, endUse] = useCaptured({
    source,
    values: step.capturedValues.map((index) => values[index]!),
  });
  const openCalls = new Set<CleanupFn>();
  let isCleanedUp = false;
  return [
    (...parameters) => {
      if (isCleanedUp) {
        throw new Error(
          'A `fn` in a selection set was called after everything that used it was cleaned up.',
        );
      }
      const [own, endOwnUse] = useCaptured(captured);
      const [value, dispose] = executeWithCapturedValues(
        store,
        step.plan().steps,
        [...capturedVariables, ...parameters],
        record,
        own.source,
        own.values,
      );
      const disposeOnce: CleanupFn = () => {
        if (openCalls.delete(disposeOnce)) {
          dispose();
          endOwnUse();
        }
      };
      openCalls.add(disposeOnce);
      if (isCleanedUp) {
        disposeOnce();
      }
      return [value, disposeOnce];
    },
    () => {
      isCleanedUp = true;
      disposeInReverse([...openCalls]);
      endUse();
    },
  ];
}

type Captured = {
  readonly source: Pointer;
  readonly values: ReadonlyArray<PlanValue>;
};

/** The returned object has its own uses, which the cleanup ends. */
function useCaptured({ source, values }: Captured): ItemCleanupPair<Captured> {
  const [ownSource, endUse] = use(source);
  const endUses = [endUse];
  const ownValues = values.map(({ value, pointer }) => {
    const [ownPointer, endUse] = use(pointer);
    endUses.push(endUse);
    return { value, pointer: ownPointer };
  });
  return [
    { source: ownSource, values: ownValues },
    () => disposeInReverse(endUses),
  ];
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
    data[alias] = values[valueIndex]!.value;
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
