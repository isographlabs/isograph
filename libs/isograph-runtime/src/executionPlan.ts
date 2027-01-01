import {
  type CleanupFn,
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import { constructLatest, mapCell, type ReadonlyCell } from './cell';

/**
 * Steps that run in order on one record. Each step appends its results to one
 * array of values, which `Selection.valueIndex` indexes. In the plan of a `fn`,
 * the array starts with the values that the `fn` captured.
 */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | LoadableStep;

/**
 * `nested` returns the plan of the records that the field points to. The step
 * calls `mergedSelectionSet` once, with a `constructRecord` that runs that
 * plan's `steps` on one record. The step then calls `readerSelectionSet` once
 * for each entry of that plan's `selectionSets` and appends each result in
 * order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  /**
   * The key of the record whose value `field` receives as `self`. `field`
   * receives the record itself when it is null.
   */
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: () => NestedPlan;
};

type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: () => NestedPlan;
};

type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn<never>;
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

type ConstructDisposableOpaqueFieldStep = {
  readonly kind: 'ConstructDisposableOpaqueField';
  readonly field: DisposableOpaqueFieldFn<never>;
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
 * The plan of a `fn` has one reader, which returns an object with the value of
 * the `fn` under the key `value`.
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
export type ValueIndex = number & { readonly [valueIndexBrand]: true };

declare const variableIndexBrand: unique symbol;
export type VariableIndex = number & { readonly [variableIndexBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

type Argument = { readonly name: ArgumentName; readonly value: ArgumentValue };

type Args = ReadonlyArray<Argument>;

type SelectionSet = ReadonlyArray<Selection>;

export type Reader = (constructedRecord: ConstructedRecord) => unknown;

/** The object is never null, although `record` can be. */
type ConstructedRecord = {
  readonly values: Values;
  readonly record: unknown;
};

type Values = { readonly [index: ValueIndex]: unknown };

type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: ValueIndex;
};

export type SelectionData = { readonly [alias: SelectionName]: unknown };

type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: VariableIndex }
  | { readonly kind: 'Global'; readonly name: string }
  | {
      readonly kind: 'Literal';
      readonly value: string | number | boolean | null;
    }
  | { readonly kind: 'Object'; readonly value: Args }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

type Variables = { readonly [index: VariableIndex]: unknown };

type Globals = { readonly [name: string]: unknown };

type FieldInput = {
  readonly data: SelectionData | null;
  readonly parameters: { readonly [name: string]: unknown };
  readonly self: unknown;
};

/**
 * What the function of a field declared with `to`, except for `to _`, returns.
 * `R` is the type of the records that the field points to.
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
 * `field` returns a `ConstructedField` whose record is a cell. The selections
 * below the field are constructed on each value that the cell holds, and each
 * reader gets a cell.
 */
export function constructOnCellValue<TInput, R>(
  field: (input: TInput) => ConstructedField<ReadonlyCell<R>>,
): (input: TInput) => ConstructedField<R> {
  return (input) => onCellValue(field(input));
}

/** The same for a field with `@disposable`. */
export function constructOnCellValueDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<ConstructedField<ReadonlyCell<R>>>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>> {
  return (input) => {
    const [constructedField, cleanup] = field(input);
    return [onCellValue(constructedField), cleanup];
  };
}

function onCellValue<R>(
  inner: ConstructedField<ReadonlyCell<R>>,
): ConstructedField<R> {
  return {
    mergedSelectionSet: (constructRecord) =>
      inner.mergedSelectionSet((cell) =>
        constructLatest(cell, constructRecord),
      ),
    readerSelectionSet: <C, T>(
      constructed: never,
      read: (constructedRecord: C) => T,
    ) =>
      inner.readerSelectionSet(constructed, (cell: ReadonlyCell<C>) =>
        mapCell(cell, read),
      ),
  };
}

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

export const selectMember =
  <Name extends string>(name: Name) =>
  ({ self }: { readonly self: { readonly [member in Name]: unknown } }) =>
    applyDirectly(self[name]);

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

export const returnData = <D>({ data }: { readonly data: D }): D => data;

type MatchArm = {
  readonly kind: `${string}.${string}`;
  readonly valueIndex: ValueIndex;
};

export function readMatch(arms: ReadonlyArray<MatchArm>): Reader {
  return ({ values, record }) => {
    const { kind } = record as { readonly kind: string };
    const active = arms.find((arm) => arm.kind === kind);
    if (active === undefined) {
      throw new Error('The record did not match any declared variant.');
    }
    return { kind, value: values[active.valueIndex] };
  };
}

// A step stores its field as one of these types with `never` as the input type,
// because every field's function is assignable to that type. The executor calls
// the field through the same type with `FieldInput` as the input type. For a
// field declared with `to`, except for `to _`, `TConstructed` is `never` on the
// step and `unknown` at the call, where the executor passes the result of
// `mergedSelectionSet` to `readerSelectionSet`.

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
 * Runs the plan of a `fn` on `record`. The caller must run the returned cleanup
 * exactly once. A field or reader that throws during construction prevents the
 * caller from receiving the cleanup for earlier steps. A cleanup that throws
 * stops the reverse walk.
 */
export function execute(
  plan: NestedPlan,
  variables: Variables,
  globals: Globals,
  record: unknown,
  capturedValues: ReadonlyArray<unknown> = [],
): ItemCleanupPair<unknown> {
  const [constructedRecord, dispose] = runPlan(
    plan.steps,
    variables,
    globals,
    record,
    capturedValues,
  );
  const [read] = plan.selectionSets;
  if (read == null) {
    throw new Error('The plan of a `fn` has no value to return.');
  }
  const { value } = read(constructedRecord) as { readonly value: unknown };
  return [value, dispose];
}

function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  globals: Globals,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<ConstructedRecord> {
  const values = [...capturedValues];
  const cleanups = new Set<CleanupFn>();
  // Two steps can return the same function, and the set must hold both.
  const addCleanup = (cleanup: CleanupFn) => cleanups.add(() => cleanup());
  let isCleanedUp = false;
  for (const step of plan) {
    if (step.kind === 'Loadable') {
      values.push(
        constructLoadable(
          step,
          variables,
          globals,
          values,
          record,
          cleanups,
          () => isCleanedUp,
        ),
      );
      continue;
    }
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables, globals),
      self:
        step.selfKey == null
          ? record
          : (record as { readonly [key: string]: unknown })[step.selfKey],
    };
    switch (step.kind) {
      case 'ConstructField':
      case 'ConstructDisposableField':
        addCleanup(
          pushSelectionSetResults(
            values,
            callField(step, input, addCleanup),
            step,
            variables,
            globals,
          ),
        );
        break;
      case 'ConstructOpaqueField':
      case 'ConstructDisposableOpaqueField':
        values.push(callOpaqueField(step, input, addCleanup));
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

function callField(
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  input: FieldInput,
  addCleanup: (cleanup: CleanupFn) => void,
): ConstructedField<unknown, unknown> {
  switch (step.kind) {
    case 'ConstructField':
      return (step.field as FieldFn<FieldInput, unknown>)(input);
    case 'ConstructDisposableField': {
      const [constructedField, cleanup] = (
        step.field as DisposableFieldFn<FieldInput, unknown>
      )(input);
      addCleanup(cleanup);
      return constructedField;
    }
  }
}

function callOpaqueField(
  step: ConstructOpaqueFieldStep | ConstructDisposableOpaqueFieldStep,
  input: FieldInput,
  addCleanup: (cleanup: CleanupFn) => void,
): unknown {
  switch (step.kind) {
    case 'ConstructOpaqueField':
      return (step.field as OpaqueFieldFn<FieldInput>)(input);
    case 'ConstructDisposableOpaqueField': {
      const [value, cleanup] = (
        step.field as DisposableOpaqueFieldFn<FieldInput>
      )(input);
      addCleanup(cleanup);
      return value;
    }
  }
}

function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
  globals: Globals,
): CleanupFn {
  const { steps, selectionSets } = step.nested();
  const [constructed, dispose] = constructedField.mergedSelectionSet((record) =>
    runPlan(steps, variables, globals, record, []),
  );
  for (const read of selectionSets) {
    mutableValues.push(constructedField.readerSelectionSet(constructed, read));
  }
  return dispose;
}

function constructLoadable(
  step: LoadableStep,
  variables: Variables,
  globals: Globals,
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
    const [value, dispose] = execute(
      step.plan(),
      [...capturedVariables, ...parameters],
      globals,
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

export const readRecord: Reader = ({ record }) => record;

const wholeRecordPlan: NestedPlan = { steps: [], selectionSets: [readRecord] };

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

function substitute(
  args: Args,
  variables: Variables,
  globals: Globals,
): { readonly [name: string]: unknown } {
  return Object.fromEntries(
    args.map(({ name, value }) => [
      name,
      argumentValue(value, variables, globals),
    ]),
  );
}

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
  globals: Globals,
): unknown {
  switch (value.kind) {
    case 'Variable':
      return variables[value.index];
    case 'Global':
      return globals[value.name];
    case 'Literal':
      return value.value;
    case 'Object':
      return substitute(value.value, variables, globals);
    case 'List':
      return value.value.map((item) => argumentValue(item, variables, globals));
  }
}

function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  for (let index = cleanups.length - 1; index >= 0; index--) {
    cleanups[index]!();
  }
}
