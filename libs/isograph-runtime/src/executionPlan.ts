import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import { createConstantCell, type ReadonlyCell } from './cell';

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
  readonly name: StepName;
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
  readonly name: StepName;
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
  readonly name: StepName;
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
  readonly name: StepName;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * The step of a `fn` in a selection set. Its value is a function that runs the
 * steps of `plan` on the record of this step. `capturedVariables` holds indices
 * into the variables with which this step runs. The variables of `plan` are the
 * variables at these indices, then the first `parameterCount` arguments of the
 * call. `capturedValues` holds indices into the values of the steps before this
 * step. The values at these indices are the first values of `plan`. The
 * function throws after the cleanup of the plan of this step has started. That
 * cleanup also runs the cleanup of each call that the caller has not run yet.
 * Running such a cleanup again does nothing.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  readonly plan: () => NestedPlan;
  readonly parameterCount: number;
  readonly capturedVariables: ReadonlyArray<number>;
  readonly capturedValues: ReadonlyArray<number>;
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

/**
 * The parent and the name of the field that the step constructs, such as
 * `'President.portrait'`. The parent of `field<T> T.zoom` is `every_type`.
 * `null` when the step calls a function of the runtime.
 */
type StepName = string | null;

/** One value for each argument definition of the step's field, in order. */
type Args = ReadonlyArray<ArgumentValue>;

type SelectionSet = ReadonlyArray<Selection>;

type Reader = (constructedRecord: ConstructedRecord) => unknown;

/**
 * What the steps of a plan constructed on `record`. The object is never null,
 * although `record` can be.
 */
type ConstructedRecord = {
  readonly values: ReadonlyArray<unknown>;
  readonly record: unknown;
};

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
 * `mergedSelectionSet` is called once for each plan that selects the field. A
 * store can keep the field, so the calls can be far apart. Each call is
 * independent and returns a cleanup of its own. It calls `constructRecord` once
 * on each record that the field points to. `constructRecord` constructs the
 * fields selected on that record and returns an object that holds them, which
 * is never null, in a pair with their cleanup, which the caller of
 * `constructRecord` owns. `mergedSelectionSet` returns the results in the
 * field's own structure, in a pair with a cleanup for them.
 *
 * `readerSelectionSet` is called once for each distinct reader in a plan,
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

/** The function of the step whose value is the object of a selection set. */
export const returnData = <D>({
  data,
}: {
  readonly data: ReadonlyCell<D>;
}): D => data.getUnsafe();

type MatchArm = {
  readonly kind: `${string}.${string}`;
  readonly valueIndex: number;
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
 * Returns the result of `create`, or a result that the store kept for an equal
 * `record`, `key` and `args`. `key` is the name of a field and `args` are its
 * parameters, or `key` is a plan and `args` are its variables. `create` adds
 * the cleanups of its result to the value that it receives. The caller runs
 * only those in `mutableCleanups`.
 */
export type Construct = <T>(
  record: unknown,
  key: string | ExecutionPlan,
  args: ReadonlyArray<unknown>,
  mutableCleanups: PlanCleanups,
  create: (mutableCleanups: PlanCleanups) => T,
) => T;

export function createStore(construct: Construct): Store {
  return {
    execute: (plan, variables, record) =>
      execute(construct, plan, variables, record, []),
  };
}

/**
 * The returned store keeps nothing, so each call constructs everything. A field
 * or reader that throws during construction prevents the caller from receiving
 * the cleanup for earlier steps. A cleanup that throws stops the reverse walk.
 */
export function createNoopStore(): Store {
  return createStore((_record, _key, _args, mutableCleanups, create) =>
    create(mutableCleanups),
  );
}

function execute(
  construct: Construct,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<unknown> {
  const [{ values }, dispose] = runPlan(
    construct,
    plan,
    variables,
    record,
    capturedValues,
  );
  return [values[values.length - 1], dispose];
}

/** The cleanups of one run of a plan. */
export type PlanCleanups = {
  /** In the order of construction. A call of a `fn` adds its own. */
  readonly cleanups: Set<CleanupFn>;
  state: 'Open' | 'CleanedUp';
};

export const createPlanCleanups = (): PlanCleanups => ({
  cleanups: new Set(),
  state: 'Open',
});

function addCleanup(mutableCleanups: PlanCleanups, cleanup: CleanupFn): void {
  // Two steps can return the same function, and the set must hold both.
  mutableCleanups.cleanups.add(() => cleanup());
}

function cleanUp(mutableCleanups: PlanCleanups): void {
  mutableCleanups.state = 'CleanedUp';
  disposeInReverse([...mutableCleanups.cleanups]);
}

/**
 * Returns what the steps of `plan` constructed on `record`. The cleanup in the
 * returned pair disposes, in reverse order of construction, everything that the
 * steps and the calls of the plan's `fn`s constructed.
 */
function runPlan(
  construct: Construct,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
): ItemCleanupPair<ConstructedRecord> {
  const cleanups = createPlanCleanups();
  // `construct` does not receive `capturedValues`. They are values of fields on
  // `record`, and `plan` and `variables` decide which fields and arguments.
  const constructed = construct(
    record,
    plan,
    variables,
    cleanups,
    (mutableCleanups) =>
      runSteps(
        construct,
        plan,
        variables,
        record,
        capturedValues,
        mutableCleanups,
      ),
  );
  return [
    constructed,
    function dispose() {
      cleanUp(cleanups);
    },
  ];
}

function runSteps(
  construct: Construct,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  capturedValues: ReadonlyArray<unknown>,
  mutableCleanups: PlanCleanups,
): ConstructedRecord {
  const values = [...capturedValues];
  for (const step of plan) {
    if (step.kind === 'Loadable') {
      values.push(
        constructLoadable(
          construct,
          step,
          variables,
          values,
          record,
          mutableCleanups,
        ),
      );
      continue;
    }
    const parameters = substitute(step.args, variables);
    const create = (mutableCleanups: PlanCleanups) =>
      callField(
        step,
        {
          data:
            step.data == null
              ? null
              : createConstantCell(selectionData(step.data, values)),
          parameters,
          self: record,
        },
        mutableCleanups,
      );
    const constructed =
      step.name == null
        ? create(mutableCleanups)
        : construct(record, step.name, parameters, mutableCleanups, create);
    switch (step.kind) {
      case 'ConstructField':
      case 'ConstructDisposableField':
        addCleanup(
          mutableCleanups,
          pushSelectionSetResults(
            construct,
            values,
            constructed as ConstructedField<unknown, unknown>,
            step,
            variables,
          ),
        );
        break;
      case 'ConstructOpaqueField':
      case 'ConstructDisposableOpaqueField':
        values.push(constructed);
        break;
    }
  }
  return { values, record };
}

/**
 * Returns the value of the field, without the cleanup of a `@disposable` one,
 * which it adds to `mutableCleanups`.
 */
function callField(
  step: Exclude<ExecutionPlanStep, LoadableStep>,
  input: FieldInput,
  mutableCleanups: PlanCleanups,
): unknown {
  switch (step.kind) {
    case 'ConstructField':
      return (step.field as FieldFn<FieldInput, unknown>)(input);
    case 'ConstructOpaqueField':
      return (step.field as OpaqueFieldFn<FieldInput>)(input);
    case 'ConstructDisposableField': {
      const [constructedField, cleanup] = (
        step.field as DisposableFieldFn<FieldInput, unknown>
      )(input);
      addCleanup(mutableCleanups, cleanup);
      return constructedField;
    }
    case 'ConstructDisposableOpaqueField': {
      const [value, cleanup] = (
        step.field as DisposableOpaqueFieldFn<FieldInput>
      )(input);
      addCleanup(mutableCleanups, cleanup);
      return value;
    }
  }
}

/**
 * Appends the value of each distinct reader of the field to `mutableValues`.
 * `mergedSelectionSet` constructs the selected fields on each record that the
 * field points to. Returns the cleanup of what it constructed.
 */
function pushSelectionSetResults(
  construct: Construct,
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  step: ConstructFieldStep | ConstructDisposableFieldStep,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = step.nested();
  const [constructed, dispose] = constructedField.mergedSelectionSet((record) =>
    runPlan(construct, steps, variables, record, []),
  );
  for (const read of selectionSets) {
    mutableValues.push(constructedField.readerSelectionSet(constructed, read));
  }
  return dispose;
}

/** The returned function adds the cleanup of each call to `mutableCleanups`. */
function constructLoadable(
  construct: Construct,
  step: LoadableStep,
  variables: Variables,
  values: ReadonlyArray<unknown>,
  record: unknown,
  mutableCleanups: PlanCleanups,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const capturedVariables = step.capturedVariables.map(
    (index) => variables[index],
  );
  const capturedValues = step.capturedValues.map((index) => values[index]);
  return (...parameters) => {
    if (mutableCleanups.state === 'CleanedUp') {
      throw new Error(
        'A `fn` in a selection set was called after the values of that selection set were cleaned up.',
      );
    }
    const [value, dispose] = execute(
      construct,
      step.plan().steps,
      [...capturedVariables, ...parameters.slice(0, step.parameterCount)],
      record,
      capturedValues,
    );
    const disposeOnce: CleanupFn = () => {
      if (mutableCleanups.cleanups.delete(disposeOnce)) {
        dispose();
      }
    };
    mutableCleanups.cleanups.add(disposeOnce);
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
