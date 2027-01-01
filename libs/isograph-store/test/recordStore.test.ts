import { expect, expectTypeOf, test } from 'vitest';
import {
  createIsographStore,
  getOrInsertRecord,
  getStoreRecord,
  type DataId,
  type DataTypeValueLinked,
  type LinkedParentRecordKey,
  type ScalarParentRecordKey,
  type StoreRecord,
  type StoreLayerData,
  type TypeName,
} from '../src/recordStore';

test('an ID can be constructor', () => {
  const link = {
    __typename: 'Pet' as TypeName,
    __link: 'constructor' as DataId,
  };
  const store: StoreLayerData = { [link.__typename]: {} };
  expect(getStoreRecord(store, link)).toBeUndefined();
  const record = getOrInsertRecord(store, link);
  expect(record).toEqual({});
  expect(getStoreRecord(store, link)).toBe(record);
});

test('a constructor field reads only its stored value', () => {
  const record = getOrInsertRecord(createIsographStore(), {
    __typename: 'Pet' as TypeName,
    __link: '1' as DataId,
  });
  const key = 'constructor' as ScalarParentRecordKey;
  expect(record[key]).toBeUndefined();
  record[key] = 'registered';
  expect(record[key]).toBe('registered');
});

test('a type can be __proto__', () => {
  const store: StoreLayerData = {};
  const link = {
    __typename: '__proto__' as TypeName,
    __link: 'toString' as DataId,
  };
  expect(getStoreRecord(store, link)).toBeUndefined();
  const record = getOrInsertRecord(store, link);
  expect(Object.keys(store)).toEqual(['__proto__']);
  expect(getStoreRecord(store, link)).toBe(record);
});

test('a record is shared by type and ID', () => {
  const store = createIsographStore();
  expect(Object.keys(store)).toEqual([]);
  const pet = { __typename: 'Pet' as TypeName, __link: '1' as DataId };
  const record = getOrInsertRecord(store, pet);
  expect(getOrInsertRecord(store, pet)).toBe(record);
  expect(
    getOrInsertRecord(store, { ...pet, __typename: 'Owner' as TypeName }),
  ).not.toBe(record);
});

test('an explicitly null record is returned as null', () => {
  const link = { __typename: 'Pet' as TypeName, __link: '1' as DataId };
  const store = { [link.__typename]: { [link.__link]: null } };
  expect(getStoreRecord(store, link)).toBeNull();
});

test('a type name and an ID have distinct brands', () => {
  expectTypeOf<TypeName>().not.toMatchTypeOf<DataId>();
  expectTypeOf<DataId>().not.toMatchTypeOf<TypeName>();
  expectTypeOf<string>().not.toMatchTypeOf<TypeName>();
  expectTypeOf<string>().not.toMatchTypeOf<DataId>();
});

test('linked fields and scalar fields have distinct record keys', () => {
  expectTypeOf<
    StoreRecord[LinkedParentRecordKey]
  >().toEqualTypeOf<DataTypeValueLinked>();
  expectTypeOf<ScalarParentRecordKey>().not.toMatchTypeOf<LinkedParentRecordKey>();
  expectTypeOf<string>().not.toMatchTypeOf<keyof StoreRecord>();
});
