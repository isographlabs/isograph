import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/**
 * The steps that run, in order, on one record. Running them produces the plan's values, an array that each step
 * appends to.
 */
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
 * When `selectedWithoutSelectionSet` is true, some reader wrote no braces under the field, and the step appends what
 * the field's `noSelectionSet` function returns.
 *
 * `nested` is null when no reader wrote braces under the field. Otherwise the step calls the field's
 * `selectionSet` function once for each entry of `nested.selectionSets` and appends each result, in order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};

/**
 * A `ConstructField` step for a field declared `@disposable`. The function returns the two functions in a pair with a
 * cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};

/**
 * Calls the function of a field declared without `to` and without `@disposable`, and appends the value the function
 * returns. No reader writes braces under such a field. `data` is the field's own braces, which read the
 * plan's values, or null when the field has none.
 */
type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn<never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
};

/**
 * A `ConstructOpaqueField` step for a field declared `@disposable`. The function returns the value in a pair with a
 * cleanup.
 */
type ConstructDisposableOpaqueFieldStep = {
  readonly kind: 'ConstructDisposableOpaqueField';
  readonly field: DisposableOpaqueFieldFn<never>;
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

/** One alias of a selection-set object. It gets the value at `valueIndex` of the values of the plan it reads. */
type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: number;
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
  readonly data: { readonly [alias: SelectionName]: unknown } | null;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};

/**
 * What a field declared with `to` constructs. `R` is the type of the records the field leads to.
 *
 * `noSelectionSet` returns what the field gives a reader that wrote no braces under it. It is called at most once.
 *
 * `selectionSet` is called once for each reader that wrote braces under the field. `read` returns that reader's
 * object for a record, which is never null. The result has each record replaced by `read(record)`.
 */
export type ConstructedField<R> = {
  readonly noSelectionSet: () => unknown;
  readonly selectionSet: (read: (record: R) => object) => unknown;
};

/**
 * What a field declared with `to` constructs when its record is there at construction: a reader that wrote no braces
 * gets `value`, and a reader that wrote braces gets its object for `record`.
 */
export const applyDirectly = <V, R>(
  value: V,
  record: R,
): {
  readonly noSelectionSet: () => V;
  readonly selectionSet: <T extends object>(read: (record: R) => T) => T;
} => ({
  noSelectionSet: () => value,
  selectionSet: (read) => read(record),
});

// The type of a step's field is each of these with `never` as its input, which every field's function is assignable
// to. The executor calls a field through the same type with `FieldInput` as its input.

type FieldFn<TInput> = (input: TInput) => ConstructedField<unknown>;

type DisposableFieldFn<TInput> = (
  input: TInput,
) => ItemCleanupPair<ConstructedField<unknown>>;

type OpaqueFieldFn<TInput> = (input: TInput) => unknown;

type DisposableOpaqueFieldFn<TInput> = (
  input: TInput,
) => ItemCleanupPair<unknown>;

export function executeEntrypoint(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<CleanupFn> = [];
  const values = runPlan(plan, variables, record, cleanups);
  return [
    values[values.length - 1],
    function dispose() {
      disposeInReverse(cleanups);
    },
  ];
}

/**
 * Runs each step of `plan` on `record` and returns the plan's values. Appends the cleanup of each field declared
 * `@disposable` to `mutableCleanups`.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  mutableCleanups: Array<CleanupFn>,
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
        const constructedField = (step.field as FieldFn<FieldInput>)(input);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          pushSelectionSetResults(
            values,
            constructedField,
            step.nested,
            variables,
            mutableCleanups,
          );
        }
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput>
        )(input);
        mutableCleanups.push(cleanup);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          pushSelectionSetResults(
            values,
            constructedField,
            step.nested,
            variables,
            mutableCleanups,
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
        mutableCleanups.push(cleanup);
        values.push(value);
        break;
      }
    }
  }
  return values;
}

/**
 * Appends to `mutableValues` one result per selection set that readers wrote under a field declared with `to`. It
 * appends to `mutableCleanups` one cleanup that disposes the fields constructed under this field.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown>,
  nested: NestedPlan,
  variables: Variables,
  mutableCleanups: Array<CleanupFn>,
): void {
  const { steps, selectionSets } = nested;
  // The nested runs' cleanups stay at this field's position: they run before the field's own cleanup, and after the
  // cleanups of the steps that run after this field.
  const nestedCleanups: Array<CleanupFn> = [];
  mutableCleanups.push(function disposeNested() {
    disposeInReverse(nestedCleanups);
  });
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
  for (const selectionSet of selectionSets) {
    mutableValues.push(
      constructedField.selectionSet(function read(target) {
        return selectionData(selectionSet, nestedValuesOf(target));
      }),
    );
  }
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
