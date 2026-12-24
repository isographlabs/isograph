import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import {
  type ConstructedField,
  type DisposableOpaqueFieldFn,
  disposeInReverse,
  type EnumValue,
  type ExecutionPlan,
  type FieldInput,
  fieldInput,
  type FieldStep,
  type NestedPlan,
  noCleanup,
  type OpaqueFieldFn,
  selectionData,
  type Store,
  type Variables,
} from './executionPlan';

/** Decides whether to call `construct`, and when its cleanup runs. */
export type Construct = <T>(
  key: ConstructionKey,
  construct: () => ItemCleanupPair<T>,
) => ItemCleanupPair<T>;

export type ConstructionKey = FieldKey | SelectedKey;

/**
 * One call of the resolver `field`. Two fields can share one resolver, and then
 * their `name`s, such as `Root.A` and `Root.B`, are different.
 */
export type FieldKey = {
  readonly kind: 'Field';
  readonly record: RecordKey;
  readonly name: string;
  readonly field: Function;
  readonly parameters: ReadonlyArray<unknown>;
};

/** What `plan` constructs on the records that `field` points to. */
export type SelectedKey = {
  readonly kind: 'Selected';
  readonly field: FieldKey;
  readonly plan: (() => NestedPlan) | null;
  readonly variables: ReadonlyArray<unknown>;
};

export type RecordKey =
  | { readonly kind: 'Root' }
  /** A record, found from the field that returned it. */
  | {
      readonly kind: 'FromField';
      readonly field: FieldKey;
      readonly record: unknown;
    }
  /** The payload of an enum value. */
  | {
      readonly kind: 'Payload';
      readonly of: RecordKey;
      readonly variant: string;
    };

/**
 * The returned store runs a plan as the no-op store does, except that it asks
 * `construct` before each call of a resolver and before each call of a
 * `mergedSelectionSet`.
 */
export function createStore(construct: Construct): Store {
  return {
    execute: (plan, variables, record) =>
      execute(construct, plan, variables, record, { kind: 'Root' }),
  };
}

function execute(
  construct: Construct,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  recordKey: RecordKey,
): ItemCleanupPair<unknown> {
  const [values, dispose] = runPlan(
    construct,
    plan,
    variables,
    record,
    recordKey,
  );
  return [values[values.length - 1], dispose];
}

/**
 * What `constructRecord` returns. It holds the record and the values, because
 * a reader without a selection set and a reader with one can have equal keys.
 */
type SelectedRecord = {
  readonly record: unknown;
  readonly values: ReadonlyArray<unknown>;
};

const emptyPlan: NestedPlan = { steps: [], selectionSets: [] };

function runPlan(
  construct: Construct,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
  recordKey: RecordKey,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  const own = <T>([item, cleanup]: ItemCleanupPair<T>): T => {
    cleanups.push(cleanup);
    return item;
  };
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructOpaqueField':
      case 'ConstructDisposableOpaqueField': {
        const input = fieldInput(step, values, variables, record);
        const key = fieldKey(step, input, recordKey);
        values.push(own(construct(key, () => callField(step, input))));
        break;
      }
      case 'ConstructField':
      case 'ConstructDisposableField': {
        const input = fieldInput(step, values, variables, record);
        const key = fieldKey(step, input, recordKey);
        const constructedField = own(
          construct(key, () => callField(step, input)),
        ) as ConstructedField<unknown, unknown>;
        const { steps, selectionSets } = step.nested?.() ?? emptyPlan;
        const constructed = own(
          construct(
            { kind: 'Selected', field: key, plan: step.nested, variables },
            () =>
              constructedField.mergedSelectionSet(
                (selected): ItemCleanupPair<SelectedRecord> => {
                  const [selectedValues, dispose] = runPlan(
                    construct,
                    steps,
                    variables,
                    selected,
                    { kind: 'FromField', field: key, record: selected },
                  );
                  return [
                    { record: selected, values: selectedValues },
                    dispose,
                  ];
                },
              ),
          ),
        );
        if (step.selectedWithoutSelectionSet) {
          values.push(
            constructedField.readerSelectionSet(
              constructed,
              (selected: SelectedRecord) => selected.record,
            ),
          );
        }
        for (const read of selectionSets) {
          values.push(
            constructedField.readerSelectionSet(
              constructed,
              (selected: SelectedRecord) => read(selected.values),
            ),
          );
        }
        break;
      }
      case 'SelectionSet': {
        values.push(selectionData(step.data, values));
        break;
      }
      case 'SelectVariant': {
        const { kind, value } = record as EnumValue;
        const { steps, selectionSets } = step.nested();
        if (kind !== step.variant) {
          values.push(...selectionSets.map(() => null));
          break;
        }
        const payloadValues = own(
          runPlan(construct, steps, variables, value, {
            kind: 'Payload',
            of: recordKey,
            variant: kind,
          }),
        );
        values.push(...selectionSets.map((read) => read(payloadValues)));
        break;
      }
      case 'Loadable': {
        const captured = step.captured.map((index) => variables[index]);
        values.push((...parameters: ReadonlyArray<unknown>) =>
          execute(
            construct,
            step.plan().steps,
            [...captured, ...parameters],
            record,
            recordKey,
          ),
        );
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

const fieldKey = (
  { name, field }: FieldStep,
  { parameters }: FieldInput,
  record: RecordKey,
): FieldKey => ({ kind: 'Field', record, name, field, parameters });

function callField(
  step: FieldStep,
  input: FieldInput,
): ItemCleanupPair<unknown> {
  switch (step.kind) {
    case 'ConstructField':
    case 'ConstructOpaqueField':
      return [(step.field as OpaqueFieldFn<FieldInput>)(input), noCleanup];
    case 'ConstructDisposableField':
    case 'ConstructDisposableOpaqueField':
      return (step.field as DisposableOpaqueFieldFn<FieldInput>)(input);
  }
}
