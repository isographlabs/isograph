import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  readFromStore,
  revertOptimisticStoreLayerAndMaybeReplace,
  subscribeToAnyChangesToRecord,
  type DataId,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreReadResult,
  type StoreRecord,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('replacing an optimistic layer with a deleted record notifies the selection', () => {
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const size = 'size' as ScalarParentRecordKey;
  const documentRecord: StoreRecord = {};
  documentRecord[size] = 4;
  const mutableBase = createBaseStoreLayer({
    [document.__typename]: {
      [document.__link]: documentRecord,
    },
  });

  const optimistic = addOptimisticNetworkResponseStoreLayer(mutableBase);
  getMutableStoreRecordProxy(optimistic, document)[size] = 5;
  const state: StoreSubscriptionState = {
    store: optimistic,
    subscriptions: new Set(),
  };
  const notifications: Array<StoreReadResult> = [];
  subscribeToAnyChangesToRecord(state, document, () => {
    notifications.push(readFromStore(state.store, document, []).item);
  });
  revertOptimisticStoreLayerAndMaybeReplace(
    state,
    optimistic,
    (mutableNetwork) => {
      mutableNetwork.data[document.__typename] = { [document.__link]: null };
    },
  );
  expect(notifications).toEqual([
    { kind: 'StoreReadResult.Success', data: null },
  ]);
});
