import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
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

test('each occurrence of a linked record uses its own concrete type', () => {
  const root: StoreLink = {
    __typename: 'View' as TypeName,
    __link: 'root' as DataId,
  };
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const folder: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const items = 'items' as LinkedParentRecordKey;
  const value = 'value' as ScalarParentRecordKey;
  const documentRecord: StoreRecord = {};
  documentRecord[value] = [1];
  const folderRecord: StoreRecord = {};
  folderRecord[value] = [1];
  const mutableLayer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: { [items]: [document, folder, document] },
    },
    [document.__typename]: {
      [document.__link]: documentRecord,
    },
    [folder.__typename]: {
      [folder.__link]: folderRecord,
    },
  });

  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: items,
      listDepth: 1 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.InlineFragment',
          type: document.__typename,
          selections: [
            {
              kind: 'StoreSelection.Scalar',
              key: value,
              listDepth: 0 as ListDepth,
            },
          ],
        },
        {
          kind: 'StoreSelection.InlineFragment',
          type: folder.__typename,
          selections: [
            {
              kind: 'StoreSelection.Scalar',
              key: value,
              listDepth: 1 as ListDepth,
            },
          ],
        },
      ],
    },
  ];
  const before = readFromStore(mutableLayer, root, selections);
  getMutableStoreRecordProxy(mutableLayer, root)[items] = [
    folder,
    folder,
    document,
  ];
  const after = readFromStore(mutableLayer, root, selections, before);
  const previous =
    before.item.kind === 'StoreReadResult.Success' && before.item.data?.[items];
  const next =
    after.item.kind === 'StoreReadResult.Success' && after.item.data?.[items];
  if (!Array.isArray(previous) || !Array.isArray(next))
    throw new Error('Expected lists of items');
  expect(after.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { items: [{ value: [1] }, { value: [1] }, { value: [1] }] },
  });
  expect(next[0]).not.toBe(previous[0]);
  expect(next[1]).toBe(previous[1]);
  expect(next[2]).toBe(previous[2]);
});
