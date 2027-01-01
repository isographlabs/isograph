import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  revertOptimisticStoreLayerAndMaybeReplace,
  type DataId,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('replacing an optimistic layer preserves the stored function', () => {
  const document: StoreLink = {
    __typename: 'Document' as TypeName,
    __link: '1' as DataId,
  };
  const format = 'format' as ScalarParentRecordKey;
  const mutableBase = createBaseStoreLayer({
    [document.__typename]: {
      [document.__link]: {},
    },
  });

  const optimistic = addOptimisticNetworkResponseStoreLayer(mutableBase);
  const state: StoreSubscriptionState = {
    store: optimistic,
    subscriptions: new Set(),
  };
  const formatter = (size: number) => String(size);
  revertOptimisticStoreLayerAndMaybeReplace(
    state,
    optimistic,
    (mutableNetwork) => {
      getMutableStoreRecordProxy(mutableNetwork, document)[format] = formatter;
    },
  );
  expect(getStoreRecordProxy(state.store, document)?.[format]).toBe(formatter);
});
