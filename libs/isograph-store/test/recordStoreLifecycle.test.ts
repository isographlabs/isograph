import { expect, test } from 'vitest';
import { createBaseStoreLayer } from '../src/storeLayer';
import {
  type GcBufferSize,
  createQueryRetention,
  garbageCollect,
  retainQuery,
  unretainQuery,
} from '../src/garbageCollect';
import { readFromStore } from '../src/readFromStore';
import {
  createIsographStore,
  type DataId,
  getOrInsertRecord,
  type LinkedParentRecordKey,
  type ScalarParentRecordKey,
  type StoreLink,
  type TypeName,
} from '../src/recordStore';
import type {
  ListDepth,
  StoreSelection,
  StoreSelections,
} from '../src/storeSelection';
import {
  callSubscriptions,
  type StoreSubscriptionState,
  subscribe,
} from '../src/storeSubscriptions';

function link(type: TypeName, id: DataId): StoreLink {
  return { __typename: type, __link: id };
}

function linked(
  key: LinkedParentRecordKey,
  selections: StoreSelections,
): StoreSelection {
  return {
    kind: 'StoreSelection.Linked',
    key,
    listDepth: 0 as ListDepth,
    selections,
  };
}

test('a subscription can retain a second panel and release the first while their shared record remains readable', () => {
  const data = createIsographStore();
  const store = createBaseStoreLayer(data);
  const state: StoreSubscriptionState = { store, subscriptions: new Set() };
  const first = link('Panel' as TypeName, 'first' as DataId);
  const second = link('Panel' as TypeName, 'second' as DataId);
  const pet = link('Pet' as TypeName, 'pet-1' as DataId);
  const subject = 'subject' as LinkedParentRecordKey;
  const expanded = 'expanded' as ScalarParentRecordKey;
  const name = 'name' as ScalarParentRecordKey;
  const firstPanel = getOrInsertRecord(data, first);
  firstPanel[subject] = pet;
  firstPanel[expanded] = false;
  const secondPanel = getOrInsertRecord(data, second);
  secondPanel[subject] = pet;
  secondPanel[expanded] = true;
  getOrInsertRecord(data, pet)[name] = 'Makayla';

  const selections: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key: expanded, listDepth: 0 as ListDepth },
    linked(subject, [
      { kind: 'StoreSelection.Scalar', key: name, listDepth: 0 as ListDepth },
    ]),
  ];
  const firstQuery = {
    root: first,
    selections,
  };
  const secondQuery = { ...firstQuery, root: second };
  const retention = createQueryRetention(0 as GcBufferSize);
  retainQuery(retention, firstQuery);
  const previous = readFromStore(store, first, selections);
  expect(previous.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { expanded: false, subject: { name: 'Makayla' } },
  });
  const unsubscribe = subscribe(
    state,
    previous,
    first,
    () => {
      retainQuery(retention, secondQuery);
      if (unretainQuery(retention, firstQuery))
        garbageCollect(retention, store);
    },
    selections,
  );
  firstPanel[expanded] = true;
  callSubscriptions(
    state,
    new Map([[first.__typename, new Set([first.__link])]]),
  );
  unsubscribe();
  expect(data[first.__typename]?.[first.__link]).toBeUndefined();
  const remaining = readFromStore(store, second, selections);
  expect(remaining.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { expanded: true, subject: { name: 'Makayla' } },
  });

  expect(unretainQuery(retention, secondQuery)).toBe(true);
  retainQuery(retention, secondQuery);
  garbageCollect(retention, store);
  expect(readFromStore(store, second, selections).item).toEqual(remaining.item);
  expect(unretainQuery(retention, secondQuery)).toBe(true);
  garbageCollect(retention, store);
  expect(data[second.__typename]).toBeUndefined();
  expect(data[pet.__typename]).toBeUndefined();
  retainQuery(retention, secondQuery);
  expect(readFromStore(store, second, selections).item).toMatchObject({
    kind: 'StoreReadResult.MissingData',
    recordLink: second,
  });
});

test('finite selections on a cyclic graph read and retain both paths through a shared child', () => {
  const data = createIsographStore();
  const store = createBaseStoreLayer(data);
  const root = link('Folder' as TypeName, 'root' as DataId);
  const child = link('Folder' as TypeName, 'child' as DataId);
  const first = link('File' as TypeName, 'first' as DataId);
  const second = link('File' as TypeName, 'second' as DataId);
  const unused = link('File' as TypeName, 'unused' as DataId);
  const left = 'left' as LinkedParentRecordKey;
  const right = 'right' as LinkedParentRecordKey;
  const parent = 'parent' as LinkedParentRecordKey;
  const title = 'title' as ScalarParentRecordKey;
  const rootRecord = getOrInsertRecord(data, root);
  rootRecord[left] = child;
  rootRecord[right] = child;
  const childRecord = getOrInsertRecord(data, child);
  childRecord[parent] = root;
  childRecord[left] = first;
  childRecord[right] = second;
  getOrInsertRecord(data, first)[title] = 'First';
  getOrInsertRecord(data, second)[title] = 'Second';
  getOrInsertRecord(data, unused);
  const titles: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key: title, listDepth: 0 as ListDepth },
  ];
  const selections = [
    linked(left, [linked(left, titles)]),
    linked(right, [linked(parent, [linked(left, [linked(right, titles)])])]),
  ];
  const retention = createQueryRetention();
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, store);
  expect(data[unused.__typename]?.[unused.__link]).toBeUndefined();
  expect(readFromStore(store, root, selections).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: {
      left: { left: { title: 'First' } },
      right: { parent: { left: { right: { title: 'Second' } } } },
    },
  });
});
