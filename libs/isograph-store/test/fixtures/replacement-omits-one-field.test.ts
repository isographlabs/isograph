import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  revertOptimisticStoreLayerAndMaybeReplace,
  subscribeToAnyChangesToRecord,
  type DataId,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('replacing an optimistic layer restores the omitted field', () => {
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const title = 'title' as ScalarParentRecordKey;
  const size = 'size' as ScalarParentRecordKey;
  const documentRecord: StoreRecord = {};
  documentRecord[title] = 'Draft';
  documentRecord[size] = 4;
  const mutableBase = createBaseStoreLayer({
    [document.__typename]: {
      [document.__link]: documentRecord,
    },
  });

  const optimistic = addOptimisticNetworkResponseStoreLayer(mutableBase);
  const record = getMutableStoreRecordProxy(optimistic, document);
  record[title] = 'Edited';
  record[size] = 5;
  const state: StoreSubscriptionState = {
    store: optimistic,
    subscriptions: new Set(),
  };
  const notifications: Array<{
    readonly title: unknown;
    readonly size: unknown;
  }> = [];
  subscribeToAnyChangesToRecord(state, document, () => {
    const next = getStoreRecordProxy(state.store, document);
    notifications.push({ title: next?.[title], size: next?.[size] });
  });
  revertOptimisticStoreLayerAndMaybeReplace(
    state,
    optimistic,
    (mutableNetwork) => {
      getMutableStoreRecordProxy(mutableNetwork, document)[size] = 5;
    },
  );
  expect(notifications).toEqual([{ title: 'Draft', size: 5 }]);
});
