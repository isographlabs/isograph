import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  readFromStore,
  type DataId,
  type LinkedParentRecordKey,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';

test('nested list reads preserve nulls, empty lists and unchanged results', () => {
  const root: StoreLink = {
    __typename: 'Index' as TypeName,
    __link: 'catalog' as DataId,
  };
  const row: StoreLink = {
    __typename: 'Row' as TypeName,
    __link: '1' as DataId,
  };
  const rows = 'rows' as LinkedParentRecordKey;
  const scores = 'scores' as ScalarParentRecordKey;
  const value = 'value' as ScalarParentRecordKey;
  const rootRecord: StoreRecord = {};
  rootRecord[rows] = [[row, null], null, [], [row]];
  rootRecord[scores] = [[1, null], [], null];
  const rowRecord: StoreRecord = {};
  rowRecord[value] = 9;
  const layer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: rootRecord,
    },
    [row.__typename]: {
      [row.__link]: rowRecord,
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
    { kind: 'StoreSelection.Scalar', key: scores, listDepth: 2 as ListDepth },
  ];
  const first = readFromStore(layer, root, selections);
  const second = readFromStore(layer, root, selections, first);
  expect(first.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: {
      rows: [[{ value: 9 }, null], null, [], [{ value: 9 }]],
      scores: [[1, null], [], null],
    },
  });
  expect(second.item).toBe(first.item);
});
