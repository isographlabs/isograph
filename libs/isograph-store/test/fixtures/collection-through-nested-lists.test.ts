import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  createQueryRetention,
  garbageCollect,
  getMutableStoreRecordProxy,
  readFromStore,
  retainQuery,
  type DataId,
  type GcBufferSize,
  type LinkedParentRecordKey,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';

test('collection retains only records reachable through nested lists', () => {
  const root: StoreLink = {
    __typename: 'Page' as TypeName,
    __link: '1' as DataId,
  };
  const first: StoreLink = {
    __typename: 'Item' as TypeName,
    __link: 'a' as DataId,
  };
  const second: StoreLink = { ...first, __link: 'b' as DataId };
  const third: StoreLink = { ...first, __link: 'c' as DataId };
  const rows = 'rows' as LinkedParentRecordKey;
  const value = 'value' as ScalarParentRecordKey;
  const firstRecord: StoreRecord = {};
  firstRecord[value] = 1;
  const secondRecord: StoreRecord = {};
  secondRecord[value] = 2;
  const thirdRecord: StoreRecord = {};
  thirdRecord[value] = 3;
  const mutableLayer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: { [rows]: [[first, null], null, [], [second]] },
    },
    [first.__typename]: {
      [first.__link]: firstRecord,
      [second.__link]: secondRecord,
      [third.__link]: thirdRecord,
    },
  });

  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: rows,
      listDepth: 2 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.Scalar',
          key: value,
          listDepth: 0 as ListDepth,
        },
      ],
    },
  ];
  const retention = createQueryRetention(0 as GcBufferSize);
  retainQuery(retention, {
    root,
    selections,
  });
  garbageCollect(retention, mutableLayer);
  expect(readFromStore(mutableLayer, root, selections).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { rows: [[{ value: 1 }, null], null, [], [{ value: 2 }]] },
  });
  expect(mutableLayer.data).toEqual({
    Page: {
      '1': {
        rows: [
          [{ __typename: 'Item', __link: 'a' }, null],
          null,
          [],
          [{ __typename: 'Item', __link: 'b' }],
        ],
      },
    },
    Item: { a: { value: 1 }, b: { value: 2 } },
  });

  getMutableStoreRecordProxy(mutableLayer, root)[rows] = [[], [second, second]];
  garbageCollect(retention, mutableLayer);
  expect(readFromStore(mutableLayer, root, selections).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { rows: [[], [{ value: 2 }, { value: 2 }]] },
  });
  expect(mutableLayer.data).toEqual({
    Page: {
      '1': {
        rows: [
          [],
          [
            { __typename: 'Item', __link: 'b' },
            { __typename: 'Item', __link: 'b' },
          ],
        ],
      },
    },
    Item: { b: { value: 2 } },
  });
});
