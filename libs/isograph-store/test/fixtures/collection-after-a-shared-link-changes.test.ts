import { expect, test } from 'vitest';
import {
  createBaseStoreLayer,
  createQueryRetention,
  garbageCollect,
  getMutableStoreRecordProxy,
  retainQuery,
  unretainQuery,
  type DataId,
  type GcBufferSize,
  type LinkedParentRecordKey,
  type ListDepth,
  type StoreLink,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';

test('collection follows a shared link after its target changes', () => {
  const first: StoreLink = {
    __typename: 'Folder' as TypeName,
    __link: '1' as DataId,
  };
  const second: StoreLink = { ...first, __link: '2' as DataId };
  const original: StoreLink = {
    __typename: 'File' as TypeName,
    __link: 'a' as DataId,
  };
  const replacement: StoreLink = { ...original, __link: 'b' as DataId };
  const file = 'file' as LinkedParentRecordKey;
  const parent = 'parent' as LinkedParentRecordKey;
  const mutableLayer = createBaseStoreLayer({
    [first.__typename]: {
      [first.__link]: { [file]: original },
      [second.__link]: { [file]: original },
    },
    [original.__typename]: {
      [original.__link]: { [parent]: first },
    },
  });

  const selections: StoreSelections = [
    {
      kind: 'StoreSelection.Linked',
      key: file,
      listDepth: 0 as ListDepth,
      selections: [
        {
          kind: 'StoreSelection.Linked',
          key: parent,
          listDepth: 0 as ListDepth,
          selections: [],
        },
      ],
    },
  ];
  const firstQuery = {
    root: first,
    selections,
  };
  const secondQuery = { ...firstQuery, root: second };
  const retention = createQueryRetention(0 as GcBufferSize);
  retainQuery(retention, firstQuery);
  retainQuery(retention, secondQuery);
  unretainQuery(retention, firstQuery);
  garbageCollect(retention, mutableLayer);
  expect(mutableLayer.data).toEqual({
    Folder: {
      '1': { file: { __typename: 'File', __link: 'a' } },
      '2': { file: { __typename: 'File', __link: 'a' } },
    },
    File: { a: { parent: { __typename: 'Folder', __link: '1' } } },
  });

  getMutableStoreRecordProxy(mutableLayer, replacement)[parent] = second;
  getMutableStoreRecordProxy(mutableLayer, second)[file] = replacement;
  garbageCollect(retention, mutableLayer);
  expect(mutableLayer.data).toEqual({
    Folder: { '2': { file: { __typename: 'File', __link: 'b' } } },
    File: { b: { parent: { __typename: 'Folder', __link: '2' } } },
  });

  unretainQuery(retention, secondQuery);
  garbageCollect(retention, mutableLayer);
  expect(mutableLayer.data).toEqual({});
});
