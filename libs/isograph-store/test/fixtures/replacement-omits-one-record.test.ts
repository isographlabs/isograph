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

test('replacing an optimistic layer restores the omitted record', () => {
  const first: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const second: StoreLink = { ...first, __link: '2' as DataId };
  const size = 'size' as ScalarParentRecordKey;
  const firstRecord: StoreRecord = {};
  firstRecord[size] = 4;
  const secondRecord: StoreRecord = {};
  secondRecord[size] = 8;
  const mutableBase = createBaseStoreLayer({
    [first.__typename]: {
      [first.__link]: firstRecord,
      [second.__link]: secondRecord,
    },
  });

  const optimistic = addOptimisticNetworkResponseStoreLayer(mutableBase);
  getMutableStoreRecordProxy(optimistic, first)[size] = 5;
  getMutableStoreRecordProxy(optimistic, second)[size] = 9;
  const state: StoreSubscriptionState = {
    store: optimistic,
    subscriptions: new Set(),
  };
  const notifications: Array<DataId> = [];
  for (const document of [first, second]) {
    subscribeToAnyChangesToRecord(state, document, () =>
      notifications.push(document.__link),
    );
  }
  revertOptimisticStoreLayerAndMaybeReplace(
    state,
    optimistic,
    (mutableNetwork) => {
      getMutableStoreRecordProxy(mutableNetwork, second)[size] = 9;
    },
  );
  expect(notifications).toEqual(['1']);
  expect(getStoreRecordProxy(state.store, first)?.[size]).toBe(4);
  expect(getStoreRecordProxy(state.store, second)?.[size]).toBe(9);
});
