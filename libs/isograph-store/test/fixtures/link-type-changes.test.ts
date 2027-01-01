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

test('a link can change its concrete type while keeping its ID', () => {
  const root: StoreLink = {
    __typename: 'View' as TypeName,
    __link: 'active' as DataId,
  };
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const folder: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const child = 'child' as LinkedParentRecordKey;
  const pages = 'pages' as ScalarParentRecordKey;
  const count = 'count' as ScalarParentRecordKey;
  const documentRecord: StoreRecord = {};
  documentRecord[pages] = 2;
  const folderRecord: StoreRecord = {};
  folderRecord[count] = 3;
  const layer = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: { [child]: document },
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
      key: child,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.InlineFragment',
          type: document.__typename,
          selections: [
            {
              kind: 'StoreSelection.Scalar',
              key: pages,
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
              key: count,
              listDepth: 0 as ListDepth,
            },
          ],
        },
      ],
    },
  ];
  const before = readFromStore(layer, root, selections);
  getMutableStoreRecordProxy(layer, root)[child] = folder;
  expect(before.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { child: { pages: 2 } },
  });
  expect(readFromStore(layer, root, selections, before).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { child: { count: 3 } },
  });
  expect(layer.data).toEqual({
    View: { active: { child: { __typename: 'Folder', __link: '1' } } },
    Document: { '1': { pages: 2 } },
    Folder: { '1': { count: 3 } },
  });
});
