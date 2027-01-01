import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  readFromStore,
  type DataId,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';

test('reads follow optimistic layers and stop at a deleted record', () => {
  const root: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const title = 'title' as ScalarParentRecordKey;
  const size = 'size' as ScalarParentRecordKey;
  const rootRecord: StoreRecord = {};
  rootRecord[title] = 'Draft';
  rootRecord[size] = 4;
  const base = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: rootRecord,
    },
  });

  const selections: StoreSelections = [title, size].map((key) => ({
    kind: 'StoreSelection.Scalar',
    key,
    listDepth: 0 as ListDepth,
  }));
  const layer = addOptimisticNetworkResponseStoreLayer(base);
  getMutableStoreRecordProxy(layer, root)[title] = null;
  expect(readFromStore(layer, root, selections).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { title: null, size: 4 },
  });
  layer.data[root.__typename] = { [root.__link]: null };
  expect(readFromStore(layer, root, selections).item).toEqual({
    kind: 'StoreReadResult.Success',
    data: null,
  });
  const top = addOptimisticNetworkResponseStoreLayer(layer);
  getMutableStoreRecordProxy(top, root)[title] = 'Restored';
  expect(readFromStore(top, root, selections).item).toEqual({
    kind: 'StoreReadResult.MissingData',
    reason: 'No value for size on root 1',
    recordLink: root,
  });
  expect(base.data).toEqual({ Document: { '1': { title: 'Draft', size: 4 } } });
  expect(layer.data).toEqual({ Document: { '1': null } });
  expect(top.data).toEqual({ Document: { '1': { title: 'Restored' } } });
});
