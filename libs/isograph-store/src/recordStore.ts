declare const typeNameBrand: unique symbol;
export type TypeName = string & { readonly [typeNameBrand]: true };

declare const dataIdBrand: unique symbol;
export type DataId = string & { readonly [dataIdBrand]: true };

declare const scalarParentRecordKeyBrand: unique symbol;
export type ScalarParentRecordKey = string & {
  readonly [scalarParentRecordKeyBrand]: true;
};

declare const linkedParentRecordKeyBrand: unique symbol;
export type LinkedParentRecordKey = string & {
  readonly [linkedParentRecordKeyBrand]: true;
};

export type ParentRecordKey = ScalarParentRecordKey | LinkedParentRecordKey;

export type StoreLink = {
  readonly __link: DataId;
  readonly __typename: TypeName;
};

export type LinkedStoreValues = ReadonlyArray<DataTypeValueLinked>;

export type DataTypeValueLinked =
  | undefined
  | null
  | StoreLink
  | LinkedStoreValues;

export type StoreRecord = {
  [key: ScalarParentRecordKey]: unknown;
  [key: LinkedParentRecordKey]: DataTypeValueLinked;
};

export type StoreLayerData = {
  [typeName: TypeName]: { [id: DataId]: StoreRecord | null } | null;
};

export function createIsographStore(): StoreLayerData {
  return Object.create(null);
}

export function storeKeys<K extends string>(
  records: Readonly<Record<K, unknown>>,
): ReadonlyArray<K> {
  return Object.keys(records) as Array<K>;
}

function getOwn<K extends string, T extends object>(
  records: Record<K, T | null>,
  key: K,
): T | null | undefined {
  return Object.hasOwn(records, key) ? records[key] : undefined;
}

export function getStoreRecord(
  data: StoreLayerData,
  link: StoreLink,
): StoreRecord | null | undefined {
  const recordsById = getOwn(data, link.__typename);
  return recordsById == null ? undefined : getOwn(recordsById, link.__link);
}

export function getOrInsertObject<K extends string, T extends object>(
  mutableRecords: Record<K, T | null>,
  key: K,
): T {
  const existing = getOwn(mutableRecords, key);
  if (existing != null) {
    return existing;
  }
  const value: T = Object.create(null);
  setOwn(mutableRecords, key, value);
  return value;
}

export function setOwn<T extends object, K extends keyof T>(
  mutableRecord: T,
  key: K,
  value: T[K],
): void {
  Object.defineProperty(mutableRecord, key, {
    value,
    configurable: true,
    enumerable: true,
    writable: true,
  });
}

export function getOrInsertRecord(
  mutableDataLayer: StoreLayerData,
  link: StoreLink,
): StoreRecord {
  const recordsById = getOrInsertObject(mutableDataLayer, link.__typename);
  return getOrInsertObject(recordsById, link.__link);
}
