import { expect, test } from 'vitest';
import {
  addNetworkResponseStoreLayer,
  addOptimisticNetworkResponseStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  revertOptimisticStoreLayerAndMaybeReplace,
  type DataId,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('rolling back optimistic layers preserves a later network write', () => {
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

  const first = addOptimisticNetworkResponseStoreLayer(mutableBase);
  getMutableStoreRecordProxy(first, document)[size] = 5;
  const network = addNetworkResponseStoreLayer(first);
  getMutableStoreRecordProxy(network, document)[size] = 6;
  const second = addOptimisticNetworkResponseStoreLayer(network);
  getMutableStoreRecordProxy(second, document)[size] = 7;
  const state: StoreSubscriptionState = {
    store: second,
    subscriptions: new Set(),
  };
  const read = () => getStoreRecordProxy(state.store, document)?.[size];
  expect(read()).toBe(7);
  revertOptimisticStoreLayerAndMaybeReplace(state, first, null);
  expect(read()).toBe(7);
  revertOptimisticStoreLayerAndMaybeReplace(state, second, null);
  expect(read()).toBe(6);
});
