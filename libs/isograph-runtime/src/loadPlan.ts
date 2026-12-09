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

/**
 * `fieldIndex` names a `ConstructField` step of the plan the selection set is built from. For a selection with braces
 * under it, `readerSelectionSetIndex` names one of that field's `readerSelectionSets`. For a selection without braces
 * it is `null`.
 */
export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly fieldIndex: number;
  readonly readerSelectionSetIndex: number | null;
}>;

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
   * By step index, then by index in the field's `readerSelectionSets`: the field's value with each record replaced by
   * that selection set's object. It has an element only for a field with braces under it.
   */
  readonly appliedSelectionSets: ReadonlyArray<ReadonlyArray<unknown>>;
};

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: CleanupFn[] = [];
  const { values } = runPlan(plan, variables, record, cleanups);
  return [values[values.length - 1], () => disposeInReverse(cleanups)];
}

/**
 * Runs each step of `plan`, in order, on one record, and returns what the steps produced.
 *
 * `record` is passed to every field as `self`. The caller owns `cleanups`: this function appends one cleanup per
 * `ConstructField` step, in step order, and the caller disposes them in reverse.
 *
 * The examples in the comments below are from the plan of `Query.HomePage` in `demos/construction`.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: CleanupFn[],
): Run {
  // `values[i]` is what step `i` produced: the field's value for a `ConstructField` step, the built object for a
  // `BuildData` step. Every step pushes exactly one element, so `values.length` is the index of the running step.
  const values: unknown[] = [];
  // `appliedSelectionSets[i]` is set only when step `i` is a field with braces under it. Its element `k` is that
  // field's value with each record replaced by the object for `readerSelectionSets[k]`.
  const appliedSelectionSets: ReadonlyArray<unknown>[] = [];
  // `selectionData` reads both arrays through `run` while the loop below is still appending to them. A selection set
  // only names steps that come before the point where it is built.
  const run: Run = { values, appliedSelectionSets };
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        // 1. The executor calls the field's function once for this record.
        //    `data` is the object that an earlier `BuildData` step built for the field's own braces. It is null for
        //    a field without braces of its own (`user`, `name`).
        //    `parameters` are the step's arguments with each variable replaced by its value.
        //    The function returns `item`, which is `{ value, map }`, and the field's cleanup.
        const field = step.field as unknown as RunnableField;
        const [item, cleanup] = field({
          data: step.dataIndex == null ? null : values[step.dataIndex],
          parameters: substitute(step.args, variables),
          self: record,
        });
        const nested = step.nested;
        if (nested == null) {
          // 2a. No reader wrote braces under this field (`name`, `Header`). Nothing is built on the records its
          //     value leads to, so `map` is not called, and the field's cleanup goes on the list unchanged.
          cleanups.push(cleanup);
        } else {
          // 2b. At least one reader wrote braces under this field (`user`, `bestFriend`).
          //     `steps` is the plan that runs on each record the field's value leads to.
          //     `readerSelectionSets` has one entry per distinct braces written under the field.
          const { steps, readerSelectionSets } = nested;

          // Every nested run appends its fields' cleanups to `nestedCleanups`. The one closure pushed here keeps
          // them at this field's position in `cleanups`. On disposal, the cleanups of later steps run first, then
          // the nested cleanups in reverse, then this field's own cleanup.
          // `map` may call the function below after this step has finished (`user` calls it when /user answers), so
          // `nestedCleanups` can still grow then. The closure reads the array when it is disposed.
          const nestedCleanups: CleanupFn[] = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });

          // The first call of `map`. The field decides which records the function runs on and when: now for a
          // plain record, once per element for a list, after the response for a promise, never for null.
          // For each such record, the function runs `steps` on it once. That constructs every field that any reader
          // selects there exactly once. The function then builds one object per entry of `readerSelectionSets` from
          // that single run, and returns them as an array.
          // `objects` is therefore the field's value with each record replaced by that array. For `user` it is a
          // promise wrapper of `[{ email }, { name, bestFriend }]`.
          const objects = item.map(item.value, (target) => {
            const nestedRun = runPlan(steps, variables, target, nestedCleanups);
            return readerSelectionSets.map((selectionSet) =>
              selectionData(selectionSet, nestedRun),
            );
          });

          // One more call of `map` per entry of `readerSelectionSets`, on `objects` and not on the field's value.
          // Call `k` replaces each record's array with its element `k`. For `user`, element 0 becomes a promise
          // wrapper of `{ email }`, which Header reads, and element 1 becomes a promise wrapper of
          // `{ name, bestFriend }`, which HomePage reads. Neither reader receives the other's object.
          // These calls pass `map` its own earlier result, so `map` has to compose:
          // `map(map(v, f), g)` gives what `map(v, (r) => g(f(r)))` gives.
          // A selection of this field with `readerSelectionSetIndex: k` reads element `k`, in `selectionData`.
          appliedSelectionSets[values.length] = readerSelectionSets.map(
            (_, index) =>
              item.map(
                objects,
                (objectsOfRecord) =>
                  (objectsOfRecord as ReadonlyArray<unknown>)[index],
              ),
          );
        }
        // 3. The step's value is the field's own value, with or without braces under the field. A selection of this
        //    field with `readerSelectionSetIndex: null` reads it.
        values.push(item.value);
        break;
      }
      case 'BuildData': {
        // The executor builds the object for one field's own braces from the steps that already ran on this record.
        // A later `ConstructField` step receives the object as `data`, through its `dataIndex`.
        values.push(selectionData(step.selectionSet, run));
        break;
      }
    }
  }
  return run;
}

/**
 * Builds the object for one selection set from a run. A selection without braces under it reads the field's value.
 * A selection with braces under it reads the field's value with each record replaced by that selection set's object.
 */
function selectionData(
  selectionSet: SelectionSet,
  run: Run,
): { readonly [alias: SelectionName]: unknown } {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const { alias, fieldIndex, readerSelectionSetIndex } of selectionSet) {
    data[alias] =
      readerSelectionSetIndex == null
        ? run.values[fieldIndex]
        : run.appliedSelectionSets[fieldIndex]![readerSelectionSetIndex];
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
