import { expect, test } from 'vitest';
import {
  type DataId,
  type ScalarParentRecordKey,
  type TypeName,
} from '../src/recordStore';
import {
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  type StoreLayer,
} from '../src/storeLayer';
import { addOptimisticNetworkResponseStoreLayer } from '../src/optimisticStoreLayer';

const item = 'Item' as TypeName;
const first = { __typename: item, __link: '1' as DataId };
const second = { __typename: item, __link: '2' as DataId };
const count = 'count' as ScalarParentRecordKey;
const label = 'label' as ScalarParentRecordKey;

function layer(parentStoreLayer: StoreLayer | null = null): StoreLayer {
  return parentStoreLayer == null
    ? createBaseStoreLayer()
    : addOptimisticNetworkResponseStoreLayer(parentStoreLayer);
}

test('a record reads each field from the nearest layer with a defined value', () => {
  const base = layer();
  const record = getMutableStoreRecordProxy(base, first);
  record[count] = 1;
  record[label] = 'first';
  const child = layer(base);
  const update = getMutableStoreRecordProxy(child, first);
  update[label] = null;
  update[count] = undefined;

  const visible = getStoreRecordProxy(layer(child), first)!;
  expect(visible[count]).toBe(1);
  expect(visible[label]).toBe(null);
  expect(record[label]).toBe('first');
});

test('a present field can have an undefined value', () => {
  const base = layer();
  const record = getMutableStoreRecordProxy(base, first);
  expect(getStoreRecordProxy(base, first)).toBeUndefined();
  expect(count in record).toBe(false);
  record[count] = undefined;
  expect(count in record).toBe(true);
  expect(record[count]).toBeUndefined();
});

test('a plain record exposes only its own fields', () => {
  const base = layer();
  base.data[item] = { [first.__link]: {} };
  const key = '__proto__' as ScalarParentRecordKey;
  const record = getStoreRecordProxy(base, first)!;
  expect(record[key]).toBeUndefined();
  expect(key in record).toBe(false);
  getMutableStoreRecordProxy(base, first)[key] = 1;
  expect(record[key]).toBe(1);
});

test('an ID inherited by a plain dictionary cannot supply a record', () => {
  const link = { __typename: item, __link: 'constructor' as DataId };
  const base = createBaseStoreLayer({ [item]: {} });
  expect(getStoreRecordProxy(base, link)).toBeUndefined();
});

test('a record above a tombstone cannot inherit fields below it', () => {
  const base = layer();
  getMutableStoreRecordProxy(base, first)[count] = 1;
  const tombstone = layer(base);
  tombstone.data[item] = { [first.__link]: null };
  const child = layer(tombstone);
  expect(getStoreRecordProxy(child, first)).toBeNull();
  getMutableStoreRecordProxy(child, first)[label] = 'new';
  const record = getStoreRecordProxy(child, first)!;
  expect(record[count]).toBeUndefined();
  expect(count in record).toBe(false);
  expect(record[label]).toBe('new');
});

test('dropping an overlay removes only the record that it adds', () => {
  const base = layer();
  getMutableStoreRecordProxy(base, first)[count] = 1;
  const overlay = layer(base);
  getMutableStoreRecordProxy(overlay, second)[count] = 2;

  expect(getStoreRecordProxy(overlay, first)?.[count]).toBe(1);
  expect(getStoreRecordProxy(overlay, second)?.[count]).toBe(2);
  expect(getStoreRecordProxy(base, second)).toBeUndefined();
  expect(getStoreRecordProxy(base, first)?.[count]).toBe(1);
});
