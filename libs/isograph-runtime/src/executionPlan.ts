import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** The steps that run, in order, on one record. */
export type ExecutionPlan = ReadonlyArray<ExecutionPlanStep>;

type ExecutionPlanStep = ConstructFieldStep | ConstructOpaqueFieldStep;

/**
 * Calls the function of a field declared with `to`, then calls the two functions it returns: `noSelectionSet` for a
 * reader that wrote no braces under the field, and `selectionSet` once for each reader that wrote braces.
 *
 * `data` is the field's own braces, which read the plan's values, or null when the field has none.
 *
 * `nested` is null when every reader wrote no braces under the field. The step's value is then what `noSelectionSet`
 * returns. Otherwise `steps` is the plan for each record the field leads to, and `readers` lists the distinct readers:
 * one entry per distinct braces written under the field, and a `NoSelectionSet` entry when some reader wrote none. The
 * step's value is then an array with one result per entry of `readers`.
 */
type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: {
    readonly steps: ExecutionPlan;
    readonly readers: ReadonlyArray<
      | { readonly kind: 'NoSelectionSet' }
      | { readonly kind: 'SelectionSet'; readonly selectionSet: SelectionSet }
    >;
  } | null;
};

/**
 * Calls the function of a field declared without `to`. The step's value is the value the function returns. No reader
 * writes braces under such a field. `data` is the field's own braces, which read the plan's values, or null when the
 * field has none.
 */
type ConstructOpaqueFieldStep = {
  readonly kind: 'ConstructOpaqueField';
  readonly field: OpaqueFieldFn;
  readonly args: Args;
  readonly data: SelectionSet | null;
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
 * step in that plan. `readerIndex` is null when that step has no `readers`, and the alias gets the step's value.
 * Otherwise it is a position in the step's `nested.readers`, and the alias gets the result for that reader.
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
 * gets the record itself, and a reader that wrote braces gets its object for the record.
 */
export const applyDirectly = <R>(record: R): FieldMap<R> => ({
  noSelectionSet: () => record,
  selectionSet: (read) => read(record),
});

type OpaqueFieldFn = (input: never) => ItemCleanupPair<unknown>;

type FieldFn = (input: never) => ItemCleanupPair<{
  readonly noSelectionSet: () => unknown;
  readonly selectionSet: (read: never) => unknown;
}>;

type RunnableOpaqueField = (input: FieldInput) => ItemCleanupPair<unknown>;

type RunnableField = (input: FieldInput) => ItemCleanupPair<FieldMap<unknown>>;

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
 * Runs each step of `plan` on `record` and returns the plan's values, one per step. Appends each field's cleanup to
 * `cleanups`.
 */
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<CleanupFn>,
): ReadonlyArray<unknown> {
  const values: Array<unknown> = [];
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructOpaqueField': {
        const [value, cleanup] = (step.field as RunnableOpaqueField)({
          data: step.data == null ? null : selectionData(step.data, values),
          parameters: substitute(step.args, variables),
          self: record,
        });
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
      case 'ConstructField': {
        const [fieldMap, cleanup] = (step.field as RunnableField)({
          data: step.data == null ? null : selectionData(step.data, values),
          parameters: substitute(step.args, variables),
          self: record,
        });
        if (step.nested == null) {
          cleanups.push(cleanup);
          values.push(fieldMap.noSelectionSet());
        } else {
          const { steps: nestedSteps, readers: nestedReaders } = step.nested;
          // The nested runs' cleanups stay at this field's position: they run before `cleanup`, and after the
          // cleanups of the steps that run after this field.
          const nestedCleanups: Array<CleanupFn> = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });
          // The nested steps run on a record the first time a reader reads it. Every reader's object for that record
          // is built from that one run.
          const nestedValuesByRecord = new Map<
            unknown,
            ReadonlyArray<unknown>
          >();
          const nestedValuesOf = (target: unknown): ReadonlyArray<unknown> => {
            let nestedValues = nestedValuesByRecord.get(target);
            if (nestedValues === undefined) {
              nestedValues = runPlan(
                nestedSteps,
                variables,
                target,
                nestedCleanups,
              );
              nestedValuesByRecord.set(target, nestedValues);
            }
            return nestedValues;
          };
          values.push(
            nestedReaders.map((reader) => {
              switch (reader.kind) {
                case 'NoSelectionSet':
                  return fieldMap.noSelectionSet();
                case 'SelectionSet': {
                  const { selectionSet } = reader;
                  return fieldMap.selectionSet((target) =>
                    selectionData(selectionSet, nestedValuesOf(target)),
                  );
                }
              }
            }),
          );
        }
        break;
      }
    }
  }
  return values;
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
