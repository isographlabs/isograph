import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  getOrInsertRecord,
  readFromStore,
  type DataId,
  type LinkedParentRecordKey,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type TypeName,
} from '@isograph/store';

test('reads distinguish missing and null fields and records', () => {
  const root: StoreLink = {
    __typename: 'Index' as TypeName,
    __link: 'catalog' as DataId,
  };
  const firstDocument: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: 'a' as DataId,
  };
  const secondDocument: StoreLink = { ...firstDocument, __link: 'b' as DataId };
  const rankAtZero = 'rank(start:0)' as ScalarParentRecordKey;
  const rankAtOne = 'rank(start:1)' as ScalarParentRecordKey;
  const rankAtTwo = 'rank(start:2)' as ScalarParentRecordKey;
  const first = 'first' as LinkedParentRecordKey;
  const second = 'second' as LinkedParentRecordKey;
  const third = 'third' as LinkedParentRecordKey;
  const rootRecord: StoreRecord = {};
  rootRecord[rankAtZero] = null;
  rootRecord[rankAtOne] = 7;
  rootRecord[first] = firstDocument;
  rootRecord[second] = secondDocument;
  const layer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: rootRecord,
    },
    [firstDocument.__typename]: {
      [firstDocument.__link]: null,
    },
  });

  const scalar = (key: ScalarParentRecordKey) =>
    readFromStore(layer, root, [
      { kind: 'StoreSelection.Scalar', key, listDepth: 0 as ListDepth },
    ]).item;
  const linked = (key: LinkedParentRecordKey) =>
    readFromStore(layer, root, [
      {
        kind: 'StoreSelection.Linked',
        key,
        listDepth: 0 as ListDepth,
        selections: [],
      },
    ]).item;
  expect(scalar(rankAtTwo)).toEqual({
    kind: 'StoreReadResult.MissingData',
    reason: 'No value for rank(start:2) on root catalog',
    recordLink: root,
  });
  getOrInsertRecord(layer.data, root)[rankAtTwo] = 0;
  expect(scalar(rankAtZero)).toEqual({
    kind: 'StoreReadResult.Success',
    data: { 'rank(start:0)': null },
  });
  expect(scalar(rankAtOne)).toEqual({
    kind: 'StoreReadResult.Success',
    data: { 'rank(start:1)': 7 },
  });
  expect(scalar(rankAtTwo)).toEqual({
    kind: 'StoreReadResult.Success',
    data: { 'rank(start:2)': 0 },
  });
  expect(linked(third)).toEqual({
    kind: 'StoreReadResult.MissingData',
    reason: 'No link for third on root catalog',
    recordLink: root,
  });
  expect(linked(first)).toEqual({
    kind: 'StoreReadResult.Success',
    data: { first: null },
  });
  expect(linked(second)).toEqual({
    kind: 'StoreReadResult.MissingData',
    reason: 'No record for root b',
    recordLink: secondDocument,
  });
  expect(layer.data).toEqual({
    Index: {
      catalog: {
        'rank(start:0)': null,
        'rank(start:1)': 7,
        first: { __typename: 'Document', __link: 'a' },
        second: { __typename: 'Document', __link: 'b' },
        'rank(start:2)': 0,
      },
    },
    Document: { a: null },
  });
});
