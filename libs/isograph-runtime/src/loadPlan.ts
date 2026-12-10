import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/** The steps that run, in order, on one record. */
export type LoadPlan = ReadonlyArray<LoadPlanStep>;

export type LoadPlanStep = ConstructFieldStep | BuildDataStep;

/**
 * Calls a field's function once, then calls the function it returns with the field's readers. Each reader's result is
 * appended to the plan's values. `dataIndex` is the position, among those values, of the object for the field's own
 * braces.
 *
 * `nested` is null when every reader wrote no braces under the field. The field then has one result. Otherwise `steps`
 * is the plan for each record the field leads to, and `readers` lists the distinct readers: one entry per distinct
 * braces written under the field, and a `NoSelectionSet` entry when some reader wrote none.
 */
export type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nested: {
    readonly steps: LoadPlan;
    readonly readers: ReadonlyArray<
      | { readonly kind: 'NoSelectionSet' }
      | { readonly kind: 'SelectionSet'; readonly selectionSet: SelectionSet }
    >;
  } | null;
};

/**
 * Builds the object for a field's own braces and appends it to the plan's values. A later `ConstructField` step
 * receives it as `data`.
 */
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

/** What one alias of a selection-set object gets: the value at `valueIndex` among the values of the plan it reads. */
type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: number;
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

/** What one reader of a field asked for. `NoSelectionSet` is a selection of the field without braces. */
export type Reader<R> =
  | { readonly kind: 'NoSelectionSet' }
  | { readonly kind: 'SelectionSet'; readonly read: (record: R) => unknown };

/**
 * What a field constructs: a function that returns one result per reader, in order. `R` is the type of the records the
 * field leads to.
 *
 * For a `SelectionSet` reader, the result has each record replaced by `reader.read(record)`. For a `NoSelectionSet`
 * reader, the result is whatever the field gives a reader that wrote no braces.
 */
export type FieldMap<R> = (
  readers: ReadonlyArray<Reader<R>>,
) => ReadonlyArray<unknown>;

export type FieldFn = (
  input: never,
) => ItemCleanupPair<(readers: never) => ReadonlyArray<unknown>>;

type RunnableField = (input: FieldInput) => ItemCleanupPair<FieldMap<unknown>>;

const noSelectionSetReaders: ReadonlyArray<Reader<unknown>> = [
  { kind: 'NoSelectionSet' },
];

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<CleanupFn> = [];
  const values = runPlan(plan, variables, record, cleanups);
  return [values[values.length - 1], () => disposeInReverse(cleanups)];
}

/**
 * Runs each step of `plan` on `record` and returns the plan's values: one per reader of each field, and one per
 * `BuildData` step, in step order. Appends each field's cleanup to `cleanups`.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<CleanupFn>,
): ReadonlyArray<unknown> {
  const values: Array<unknown> = [];
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const [map, cleanup] = (step.field as RunnableField)({
          data: step.dataIndex == null ? null : values[step.dataIndex],
          parameters: substitute(step.args, variables),
          self: record,
        });
        if (step.nested == null) {
          cleanups.push(cleanup);
          values.push(map(noSelectionSetReaders)[0]);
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
            ...map(
              nestedReaders.map((reader): Reader<unknown> => {
                switch (reader.kind) {
                  case 'NoSelectionSet':
                    return reader;
                  case 'SelectionSet': {
                    const { selectionSet } = reader;
                    return {
                      kind: 'SelectionSet',
                      read: (target) =>
                        selectionData(selectionSet, nestedValuesOf(target)),
                    };
                  }
                }
              }),
            ),
          );
        }
        break;
      }
      case 'BuildData': {
        values.push(selectionData(step.selectionSet, values));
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
