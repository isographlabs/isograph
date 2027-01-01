import {
  mergeStoreReadResults,
  type ConcreteTypes,
  type ListIndex,
  type ReadSelections,
} from './mergeStoreReadResults';
import type {
  DataId,
  ParentRecordKey,
  StoreLink,
  TypeName,
} from './recordStore';
import { getStoreRecordProxy, type StoreLayer } from './storeLayer';
import {
  activeStoreFields,
  type ListDepth,
  type StoreField,
  type StoreSelections,
} from './storeSelection';

export type EncounteredIds = Map<TypeName, Set<DataId>>;

const readSelections = Symbol();

export type WithEncounteredRecords<T> = {
  readonly encounteredRecords: EncounteredIds;
  readonly item: T;
  readonly [readSelections]?: ReadSelections;
};

type MissingData = {
  readonly kind: 'StoreReadResult.MissingData';
  readonly recordLink: StoreLink;
  readonly reason: string;
};

export type StoreReadData = { readonly [key: ParentRecordKey]: unknown };
export type StoreReadResult =
  | {
      readonly kind: 'StoreReadResult.Success';
      readonly data: StoreReadData | null;
    }
  | MissingData;

export type StoreRead = WithEncounteredRecords<StoreReadResult>;

type ReadDataResult<T> =
  | {
      readonly kind: 'StoreReadResult.Success';
      readonly data: T;
      readonly types?: ConcreteTypes | undefined;
    }
  | MissingData;

export function readFromStore(
  layer: StoreLayer,
  root: StoreLink,
  selections: StoreSelections,
  previous?: StoreRead,
): StoreRead {
  const encounteredRecords: EncounteredIds = new Map();
  const result = readRecord(layer, root, selections, encounteredRecords);
  const next = {
    selections,
    types: result.kind === 'StoreReadResult.Success' ? result.types : undefined,
  };
  const item =
    result.kind === 'StoreReadResult.Success'
      ? { kind: result.kind, data: result.data }
      : result;
  const read = {
    encounteredRecords,
    item:
      previous === undefined
        ? item
        : mergeStoreReadResults(
            previous.item,
            previous[readSelections],
            item,
            next,
          ),
  };
  return Object.defineProperty(read, readSelections, { value: next });
}

function readRecord(
  layer: StoreLayer,
  root: StoreLink,
  selections: StoreSelections,
  mutableEncounteredRecords: EncounteredIds,
): ReadDataResult<StoreReadData | null> {
  let records = mutableEncounteredRecords.get(root.__typename);
  if (records === undefined) {
    records = new Set();
    mutableEncounteredRecords.set(root.__typename, records);
  }
  records.add(root.__link);
  const record = getStoreRecordProxy(layer, root);
  if (record === undefined) {
    return {
      kind: 'StoreReadResult.MissingData',
      reason: 'No record for root ' + root.__link,
      recordLink: root,
    };
  }
  if (record == null) return { kind: 'StoreReadResult.Success', data: null };
  const data: Record<ParentRecordKey, unknown> = Object.create(null);
  let children: Map<ParentRecordKey, ConcreteTypes> | undefined;
  for (const field of activeStoreFields(selections, root.__typename).values()) {
    const result = readFieldValue(
      layer,
      root,
      field,
      record[field.key],
      field.listDepth,
      mutableEncounteredRecords,
    );
    if (result.kind === 'StoreReadResult.MissingData') return result;
    data[field.key] = result.data;
    if (result.types !== undefined)
      (children ??= new Map()).set(field.key, result.types);
  }
  const type = selections.some(
    (field) => field.kind === 'StoreSelection.InlineFragment',
  )
    ? root.__typename
    : undefined;
  const types =
    type === undefined && children === undefined
      ? undefined
      : { type, children };
  return { kind: 'StoreReadResult.Success', data, types };
}

function readFieldValue(
  layer: StoreLayer,
  root: StoreLink,
  field: StoreField,
  value: unknown,
  depth: ListDepth,
  mutableEncounteredRecords: EncounteredIds,
): ReadDataResult<unknown> {
  if (value === undefined) {
    const reason =
      field.kind === 'StoreSelection.Scalar' ? 'No value for ' : 'No link for ';
    return {
      kind: 'StoreReadResult.MissingData',
      reason: reason + field.key + ' on root ' + root.__link,
      recordLink: root,
    };
  }
  if (value == null) return { kind: 'StoreReadResult.Success', data: null };
  if (depth > 0) {
    const data: Array<unknown> = [];
    let children: Map<ListIndex, ConcreteTypes> | undefined;
    for (const element of value as ReadonlyArray<unknown>) {
      const result = readFieldValue(
        layer,
        root,
        field,
        element,
        (depth - 1) as ListDepth,
        mutableEncounteredRecords,
      );
      if (result.kind === 'StoreReadResult.MissingData') return result;
      if (result.types !== undefined)
        (children ??= new Map()).set(data.length as ListIndex, result.types);
      data.push(result.data);
    }
    return {
      kind: 'StoreReadResult.Success',
      data,
      types: children === undefined ? undefined : { type: undefined, children },
    };
  }
  if (field.kind === 'StoreSelection.Scalar')
    return { kind: 'StoreReadResult.Success', data: value };
  return readRecord(
    layer,
    value as StoreLink,
    field.selections,
    mutableEncounteredRecords,
  );
}
