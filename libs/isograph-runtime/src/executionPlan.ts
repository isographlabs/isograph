import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** The steps that run, in order, on one record. */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep;

/**
 * Calls the function of a field declared with `to` and without `@disposable`. The function returns two functions.
 *
 * `data` is the field's own braces, which read the plan's values, or null when the field has none.
 *
 * `noSelectionSet` says whether some reader wrote no braces under the field. When one did, the step calls the field's
 * `noSelectionSet` function once.
 *
 * `nested` is null when no reader wrote braces under the field. The step's value is then what the field's
 * `noSelectionSet` function returns. Otherwise the step calls the field's `selectionSet` function once for each entry
 * of `nested.selectionSets`, and the step's value is an array of those results in order, followed by the result of
 * the `noSelectionSet` function when a reader wrote no braces.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly noSelectionSet: 'Selected' | 'NotSelected';
  readonly nested: NestedPlan | null;
};

/**
 * A `ConstructField` step for a field declared `@disposable`. The function returns the two functions in a pair with a
 * cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly noSelectionSet: 'Selected' | 'NotSelected';
  readonly nested: NestedPlan | null;
};

/**
 * Calls the function of a field declared without `to` and without `@disposable`. The step's value is the value the
 * function returns. No reader writes braces under such a field. `data` is the field's own braces, which read the
 * plan's values, or null when the field has none.
 */
type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * A `ConstructOpaqueField` step for a field declared `@disposable`. The function returns the value in a pair with a
 * cleanup.
 */
type ConstructDisposableOpaqueFieldStep = {
  readonly kind: 'ConstructDisposableOpaqueField';
  readonly field: DisposableOpaqueFieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * What readers wrote in braces under a field declared with `to`. `steps` is the plan for each record the field leads
 * to. `selectionSets` has one entry per distinct braces written under the field, and each reads the values of that
 * plan.
 */
type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<SelectionSet>;
};

declare const selectionNameBrand: unique symbol;
export type SelectionName = string & { readonly [selectionNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

type Args = ReadonlyArray<{
  readonly name: ArgumentName;
  readonly value: ArgumentValue;
}>;

type SelectionSet = ReadonlyArray<Selection>;

/**
 * What one alias of a selection-set object gets from the values of the plan it reads. `stepIndex` is the position of a
 * step in that plan. `readerIndex` is null when that step has no `nested`, and the alias gets the step's value.
 * Otherwise the alias gets the element at `readerIndex` of the step's value: a position in the step's
 * `nested.selectionSets`, or the length of that array for a selection without braces.
 */
type Selection = {
  readonly alias: SelectionName;
  readonly stepIndex: number;
  readonly readerIndex: number | null;
};

type FieldParameters = { readonly [name: ArgumentName]: JsonValue };

type ArgumentValue =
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

type Variables = { readonly [name: VariableName]: JsonValue };

type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue };

type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};

/**
 * What a field declared with `to` constructs. `R` is the type of the records the field leads to.
 *
 * `noSelectionSet` returns what the field gives a reader that wrote no braces under it. It is called at most once.
 *
 * `selectionSet` is called once for each reader that wrote braces under the field. `read` returns that reader's
 * object for a record. The result has each record replaced by `read(record)`.
 */
export type FieldMap<R> = {
  readonly noSelectionSet: () => unknown;
  readonly selectionSet: (read: (record: R) => unknown) => unknown;
};

/**
 * What a field declared with `to` constructs when its record is there at construction: a reader that wrote no braces
 * gets `value`, and a reader that wrote braces gets its object for `record`.
 */
export const applyDirectly = <R>(value: unknown, record: R): FieldMap<R> => ({
  noSelectionSet: () => value,
  selectionSet: (read) => read(record),
});

type UncheckedFieldMap = {
  readonly noSelectionSet: () => unknown;
  readonly selectionSet: (read: never) => unknown;
};

type FieldFn = (input: never) => UncheckedFieldMap;

type DisposableFieldFn = (input: never) => ItemCleanupPair<UncheckedFieldMap>;

type OpaqueFieldFn = (input: never) => unknown;

type DisposableOpaqueFieldFn = (input: never) => ItemCleanupPair<unknown>;

type RunnableField = (input: FieldInput) => FieldMap<unknown>;

type RunnableDisposableField = (
  input: FieldInput,
) => ItemCleanupPair<FieldMap<unknown>>;

type RunnableOpaqueField = (input: FieldInput) => unknown;

type RunnableDisposableOpaqueField = (
  input: FieldInput,
) => ItemCleanupPair<unknown>;

export function loadEntrypoint(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<CleanupFn> = [];
  const values = runPlan(plan, variables, record, cleanups);
  return [values[values.length - 1], () => disposeInReverse(cleanups)];
}

/**
 * Runs each step of `plan` on `record` and returns the plan's values, one per step. Appends the cleanup of each
 * field declared `@disposable` to `cleanups`.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<CleanupFn>,
): ReadonlyArray<unknown> {
  const values: Array<unknown> = [];
  for (const step of plan) {
    const input: FieldInput = {
      data: step.data == null ? null : selectionData(step.data, values),
      parameters: substitute(step.args, variables),
      self: record,
    };
    switch (step.kind) {
      case 'ConstructField': {
        const fieldMap = (step.field as RunnableField)(input);
        values.push(
          step.nested == null
            ? noSelectionSetValue(fieldMap, step.noSelectionSet)
            : fieldValue(
                fieldMap,
                step.noSelectionSet,
                step.nested,
                variables,
                cleanups,
              ),
        );
        break;
      }
      case 'ConstructDisposableField': {
        const [fieldMap, cleanup] = (step.field as RunnableDisposableField)(
          input,
        );
        cleanups.push(cleanup);
        values.push(
          step.nested == null
            ? noSelectionSetValue(fieldMap, step.noSelectionSet)
            : fieldValue(
                fieldMap,
                step.noSelectionSet,
                step.nested,
                variables,
                cleanups,
              ),
        );
        break;
      }
      case 'ConstructOpaqueField': {
        values.push((step.field as RunnableOpaqueField)(input));
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (step.field as RunnableDisposableOpaqueField)(
          input,
        );
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
    }
  }
  return values;
}

/** The value of the step of a field declared with `to` under which no reader wrote braces. */
function noSelectionSetValue(
  fieldMap: FieldMap<unknown>,
  noSelectionSet: 'Selected' | 'NotSelected',
): unknown {
  switch (noSelectionSet) {
    case 'Selected':
      return fieldMap.noSelectionSet();
    case 'NotSelected':
      return undefined;
  }
}

/**
 * The value of the step of a field declared with `to` under which readers wrote braces: one result per selection
 * set, followed by the result for a reader without braces when there is one. It appends to `cleanups` one cleanup
 * that disposes the fields constructed under this field.
 */
function fieldValue(
  fieldMap: FieldMap<unknown>,
  noSelectionSet: 'Selected' | 'NotSelected',
  nested: NestedPlan,
  variables: Variables,
  cleanups: Array<CleanupFn>,
): ReadonlyArray<unknown> {
  const { steps, selectionSets } = nested;
  // The nested runs' cleanups stay at this field's position: they run before the field's own cleanup, and after the
  // cleanups of the steps that run after this field.
  const nestedCleanups: Array<CleanupFn> = [];
  cleanups.push(() => disposeInReverse(nestedCleanups));
  // The nested steps run on a record the first time a reader reads it. Every reader's object for that record is built
  // from that one run.
  const nestedValuesByRecord = new Map<unknown, ReadonlyArray<unknown>>();
  const nestedValuesOf = (target: unknown): ReadonlyArray<unknown> => {
    let nestedValues = nestedValuesByRecord.get(target);
    if (nestedValues === undefined) {
      nestedValues = runPlan(steps, variables, target, nestedCleanups);
      nestedValuesByRecord.set(target, nestedValues);
    }
    return nestedValues;
  };
  const results = selectionSets.map((selectionSet) =>
    fieldMap.selectionSet((target) =>
      selectionData(selectionSet, nestedValuesOf(target)),
    ),
  );
  switch (noSelectionSet) {
    case 'Selected':
      results.push(fieldMap.noSelectionSet());
      break;
    case 'NotSelected':
      break;
  }
  return results;
}

function selectionData(
  selectionSet: SelectionSet,
  values: ReadonlyArray<unknown>,
): { readonly [alias: SelectionName]: unknown } {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const { alias, stepIndex, readerIndex } of selectionSet) {
    data[alias] =
      readerIndex == null
        ? values[stepIndex]
        : (values[stepIndex] as ReadonlyArray<unknown>)[readerIndex];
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
  for (let index = cleanups.length - 1; index >= 0; index--) {
    cleanups[index]!();
  }
}
