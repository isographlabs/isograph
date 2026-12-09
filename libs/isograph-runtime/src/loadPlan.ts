import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** The steps that run, in order, on one record. */
export type LoadPlan = ReadonlyArray<LoadPlanStep>;

export type LoadPlanStep = ConstructFieldStep | BuildDataStep;

/**
 * Calls a field's function once. `dataIndex` names the `BuildData` step for the field's own braces. `nested`
 * is not null when braces are written under the field: `steps` is the plan for each record the field's value leads
 * to, and `readerSelectionSets` has one entry per distinct braces written under it.
 */
export type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nested: {
    readonly steps: LoadPlan;
    readonly readerSelectionSets: ReadonlyArray<SelectionSet>;
  } | null;
};

/** Builds the object for a field's own braces, which a later `ConstructField` step receives as `data`. */
export type BuildDataStep = {
  readonly kind: 'BuildData';
  readonly selectionSet: SelectionSet;
};

declare const selectionNameBrand: unique symbol;
export type SelectionName = string & { readonly [selectionNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

export type Args = ReadonlyArray<{
  readonly name: ArgumentName;
  readonly value: ArgumentValue;
}>;

export type SelectionSet = ReadonlyArray<Selection>;

/**
 * What one alias of a selection-set object gets, read from the run of the plan the selection set is built from.
 *
 * A selection without braces under it is a `FieldValue`. `fieldIndex` names a `ConstructField` step, and the alias gets
 * that field's value.
 *
 * A selection with braces under it is an `AppliedSelectionSet`. The alias gets the field's value with each record
 * replaced by the object for those braces. `appliedSelectionSetIndex` is its position among the run's applied
 * selection sets: the number of `readerSelectionSets` entries of the earlier steps of the same plan, plus the entry's
 * index within its own field.
 */
type Selection =
  | {
      readonly kind: 'FieldValue';
      readonly alias: SelectionName;
      readonly fieldIndex: number;
    }
  | {
      readonly kind: 'AppliedSelectionSet';
      readonly alias: SelectionName;
      readonly appliedSelectionSetIndex: number;
    };

export type FieldParameters = { readonly [name: ArgumentName]: JsonValue };

export type ArgumentValue =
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

export type Variables = { readonly [name: VariableName]: JsonValue };

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue };

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};

export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

type ValueAndMap = {
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
};

type RunnableField = (input: FieldInput) => ItemCleanupPair<ValueAndMap>;

/** One execution of one plan on one record. */
type Run = {
  /** By step index. */
  readonly values: ReadonlyArray<unknown>;
  /**
   * One element per entry of the `readerSelectionSets` of each field with braces under it, in step order: the field's
   * value with each record replaced by that entry's object.
   */
  readonly appliedSelectionSets: ReadonlyArray<unknown>;
};

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<CleanupFn> = [];
  const { values } = runPlan(plan, variables, record, cleanups);
  return [values[values.length - 1], () => disposeInReverse(cleanups)];
}

/** Runs each step of `plan` on `record`. Appends each field's cleanup to `cleanups`. */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<CleanupFn>,
): Run {
  const values: Array<unknown> = [];
  const appliedSelectionSets: Array<unknown> = [];
  const run: Run = { values, appliedSelectionSets };
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const [item, cleanup] = (step.field as RunnableField)({
          data: step.dataIndex == null ? null : values[step.dataIndex],
          parameters: substitute(step.args, variables),
          self: record,
        });
        if (step.nested == null) {
          cleanups.push(cleanup);
        } else {
          const {
            steps: nestedSteps,
            readerSelectionSets: nestedReaderSelectionSets,
          } = step.nested;
          // The nested runs' cleanups stay at this field's position: they run before `cleanup`, and after the
          // cleanups of the steps that run after this field.
          const nestedCleanups: Array<CleanupFn> = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });
          // On each record the field's value leads to, run the nested steps, which construct every field of the
          // merged selection set once. Then build each reader's object from that one run.
          const objects = item.map(item.value, (target) => {
            const nestedRun = runPlan(
              nestedSteps,
              variables,
              target,
              nestedCleanups,
            );
            return nestedReaderSelectionSets.map((selectionSet) =>
              selectionData(selectionSet, nestedRun),
            );
          });
          for (
            let index = 0;
            index < nestedReaderSelectionSets.length;
            index++
          ) {
            appliedSelectionSets.push(
              // This relies on `map` composing: `objectsOfRecord` is what the function above returned for one record.
              item.map(
                objects,
                (objectsOfRecord) =>
                  (objectsOfRecord as ReadonlyArray<unknown>)[index],
              ),
            );
          }
        }
        values.push(item.value);
        break;
      }
      case 'BuildData': {
        values.push(selectionData(step.selectionSet, run));
        break;
      }
    }
  }
  return run;
}

function selectionData(
  selectionSet: SelectionSet,
  run: Run,
): { readonly [alias: SelectionName]: unknown } {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const selection of selectionSet) {
    switch (selection.kind) {
      case 'FieldValue':
        data[selection.alias] = run.values[selection.fieldIndex];
        break;
      case 'AppliedSelectionSet':
        data[selection.alias] =
          run.appliedSelectionSets[selection.appliedSelectionSetIndex];
        break;
    }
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
