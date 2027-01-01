import type { StoreReadData, StoreReadResult } from './readFromStore';
import type { ParentRecordKey, TypeName } from './recordStore';
import {
  activeStoreFields,
  type ListDepth,
  type StoreField,
  type StoreSelections,
} from './storeSelection';

declare const listIndexBrand: unique symbol;
export type ListIndex = number & { readonly [listIndexBrand]: true };

export type ConcreteTypes = {
  readonly type: TypeName | undefined;
  readonly children:
    | ReadonlyMap<ParentRecordKey | ListIndex, ConcreteTypes>
    | undefined;
};

export type ReadSelections = {
  readonly selections: StoreSelections;
  readonly types: ConcreteTypes | undefined;
};

export function mergeStoreReadResults(
  previous: StoreReadResult,
  before: ReadSelections | undefined,
  next: StoreReadResult,
  after: ReadSelections,
): StoreReadResult {
  if (next.kind === 'StoreReadResult.MissingData') {
    return previous.kind === 'StoreReadResult.MissingData' &&
      previous.reason === next.reason &&
      previous.recordLink.__link === next.recordLink.__link &&
      previous.recordLink.__typename === next.recordLink.__typename
      ? previous
      : next;
  }
  if (previous.kind !== 'StoreReadResult.Success') return next;
  if (next.data === previous.data) return previous;
  if (next.data == null || previous.data == null || before === undefined)
    return next;
  const merged = mergeRecord(previous.data, before, next.data, after);
  return merged === previous.data ? previous : next;
}

function mergeRecord(
  previous: StoreReadData,
  before: ReadSelections,
  mutableNext: Record<ParentRecordKey, unknown>,
  after: ReadSelections,
): StoreReadData {
  const fields = activeStoreFields(after.selections, after.types?.type);
  const oldFields =
    before.selections === after.selections &&
    before.types?.type === after.types?.type
      ? fields
      : activeStoreFields(before.selections, before.types?.type);
  let unchanged = fields.size === oldFields.size;
  for (const field of fields.values()) {
    const oldField = oldFields.get(field.key);
    if (oldField === undefined) {
      unchanged = false;
      continue;
    }
    const old = previous[field.key];
    if (
      oldField.kind === field.kind &&
      oldField.listDepth === field.listDepth
    ) {
      mutableNext[field.key] = mergeFieldValue(
        old,
        oldField,
        before.types?.children?.get(field.key),
        mutableNext[field.key],
        field,
        after.types?.children?.get(field.key),
        field.listDepth,
      );
    }
    if (old !== mutableNext[field.key]) unchanged = false;
  }
  return unchanged ? previous : mutableNext;
}

function mergeFieldValue(
  previous: unknown,
  oldField: StoreField,
  oldTypes: ConcreteTypes | undefined,
  mutableNext: unknown,
  field: StoreField,
  types: ConcreteTypes | undefined,
  depth: ListDepth,
): unknown {
  if (previous === mutableNext || previous == null || mutableNext == null)
    return mutableNext;
  if (depth > 0) {
    const old = previous as ReadonlyArray<unknown>;
    const list = mutableNext as Array<unknown>;
    if (old.length !== list.length) return list;
    let unchanged = true;
    for (let i = 0; i < list.length; i++) {
      const index = i as ListIndex;
      list[i] = mergeFieldValue(
        old[i],
        oldField,
        oldTypes?.children?.get(index),
        list[i],
        field,
        types?.children?.get(index),
        (depth - 1) as ListDepth,
      );
      if (old[i] !== list[i]) unchanged = false;
    }
    return unchanged ? old : list;
  }
  if (
    oldField.kind === 'StoreSelection.Scalar' ||
    field.kind === 'StoreSelection.Scalar'
  )
    return mutableNext;
  return mergeRecord(
    previous as StoreReadData,
    { selections: oldField.selections, types: oldTypes },
    mutableNext as Record<ParentRecordKey, unknown>,
    { selections: field.selections, types },
  );
}
