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
 * Calls the function of a field declared with `to` and without `@disposable`. The function returns three functions.
 *
 * `data` is the field's own braces, which read the plan's values, or null when the field has none.
 *
 * When `selectedWithoutSelectionSet` is true, some reader wrote no braces under the field, and the step appends what
 * the field's `noSelectionSet` function returns.
 *
 * `nested` is null when no reader wrote braces under the field. Otherwise the step calls the field's
 * `mergedSelectionSet` function once, which runs `nested.steps` on each record the field leads to. It then calls the
 * field's `readerSelectionSet` function once for each entry of `nested.selectionSets` and appends each result, in
 * order.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};

/**
 * A `ConstructField` step for a field declared `@disposable`. The function returns the three functions in a pair with
 * a cleanup.
 */
type ConstructDisposableFieldStep = {
  readonly kind: 'ConstructDisposableField';
  readonly field: DisposableFieldFn<never, never>;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly selectedWithoutSelectionSet: boolean;
  readonly nested: NestedPlan | null;
};

/**
 * Calls the function of a field declared without `to` and without `@disposable`, and appends the value the function
 * returns. No reader writes braces under such a field. `data` is the field's own braces, which read the plan's values,
 * or null when the field has none.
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
 * `mergedSelectionSet` is called at most once, when some reader wrote braces under the field. It calls
 * `constructRecord` once on each record the field leads to. `constructRecord` constructs the fields selected on that
 * record and returns them in a pair with their cleanup. `mergedSelectionSet` returns the results in the field's own
 * structure, in a pair with a cleanup for them. Whoever calls `constructRecord` owns the cleanup it returns.
 *
 * `readerSelectionSet` is called once for each reader that wrote braces under the field, with what `mergedSelectionSet`
 * returned as `constructed`. `read` returns that reader's object for the fields constructed on one record, which is
 * never null. The result has each record's constructed fields replaced by `read` of them.
 *
 * `TConstructed` is the type of what `mergedSelectionSet` returns. It is `never` where a field's function is checked
 * against this type, so that a `readerSelectionSet` with any first parameter is accepted.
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
 * What a field declared with `to` constructs when its record is there at construction: a reader that wrote no braces
 * gets `value`, and a reader that wrote braces gets its object for `record`.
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

// The type of a step's field is each of these with `never` as its input, which every field's function is assignable to.
// The executor calls a field through the same type with `FieldInput` as its input. For a field declared with `to`,
// `TConstructed` is `never` on a step and `unknown` at the call, where the executor hands what `mergedSelectionSet`
// returned back to `readerSelectionSet`.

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

export function executeEntrypoint(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [values, dispose] = runPlan(plan, variables, record);
  return [values[values.length - 1], dispose];
}

/**
 * Runs each step of `plan` on `record`. Returns the plan's values in a pair with a cleanup that disposes, in reverse
 * order, everything the steps constructed.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  for (const step of plan) {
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

/**
 * Has a field declared with `to` construct the fields that readers selected under it, once on each record it leads to,
 * and appends to `mutableValues` one result per selection set. Returns the cleanup for the constructed fields. The
 * caller runs it before the field's own cleanup.
 */
function pushSelectionSetResults(
  mutableValues: Array<unknown>,
  constructedField: ConstructedField<unknown, unknown>,
  nested: NestedPlan,
  variables: Variables,
): CleanupFn {
  const { steps, selectionSets } = nested;
  const [constructed, disposeConstructed] = constructedField.mergedSelectionSet(
    (record) => runPlan(steps, variables, record),
  );
  for (const selectionSet of selectionSets) {
    mutableValues.push(
      constructedField.readerSelectionSet(
        constructed,
        function read(nestedValues: ReadonlyArray<unknown>) {
          return selectionData(selectionSet, nestedValues);
        },
      ),
    );
  }
  return disposeConstructed;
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
