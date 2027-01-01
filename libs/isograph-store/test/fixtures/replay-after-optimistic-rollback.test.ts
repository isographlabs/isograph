import { expect, test } from 'vitest';
import {
  addOptimisticNetworkResponseStoreLayer,
  addOptimisticUpdaterStoreLayer,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  getStoreRecordProxy,
  readFromStore,
  revertOptimisticStoreLayerAndMaybeReplace,
  startUpdate,
  subscribe,
  subscribeToAnyChangesToRecord,
  type DataId,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreReadResult,
  type StoreRecord,
  type StoreSelections,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('rolling back optimistic layers replays updates and notifies subscribers in order', () => {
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
  getMutableStoreRecordProxy(first, document)[size] = 6;
  const second = addOptimisticUpdaterStoreLayer(first, (mutableLayer) => {
    const record = getMutableStoreRecordProxy(mutableLayer, document);
    record[size] = Number(record[size]) + 1;
  });
  const state: StoreSubscriptionState = {
    store: second,
    subscriptions: new Set(),
  };
  const selections: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key: size, listDepth: 0 as ListDepth },
  ];
  const initial = readFromStore(state.store, document, selections);
  const notifications: Array<
    { readonly record: unknown } | { readonly selection: StoreReadResult }
  > = [];
  subscribe(
    state,
    initial,
    document,
    (next) => notifications.push({ selection: next.item }),
    selections,
  );
  subscribeToAnyChangesToRecord(state, document, () => {
    notifications.push({
      record: getStoreRecordProxy(state.store, document)?.[size],
    });
  });

  startUpdate(state, (mutableLayer, mutableIds) => {
    const record = getMutableStoreRecordProxy(mutableLayer, document);
    record[size] = Number(record[size]) * 2;
    mutableIds.set(document.__typename, new Set([document.__link]));
  });
  startUpdate(state, (mutableLayer, mutableIds) => {
    const record = getMutableStoreRecordProxy(mutableLayer, document);
    record[size] = Number(record[size]) - 3;
    mutableIds.set(document.__typename, new Set([document.__link]));
  });
  expect(notifications.splice(0)).toEqual([
    { selection: { kind: 'StoreReadResult.Success', data: { size: 14 } } },
    { record: 14 },
    { selection: { kind: 'StoreReadResult.Success', data: { size: 11 } } },
    { record: 11 },
  ]);
  revertOptimisticStoreLayerAndMaybeReplace(state, first, null);
  expect(notifications.splice(0)).toEqual([
    { selection: { kind: 'StoreReadResult.Success', data: { size: 7 } } },
    { record: 7 },
  ]);
  revertOptimisticStoreLayerAndMaybeReplace(state, second, null);
  expect(initial.item).toEqual({
    kind: 'StoreReadResult.Success',
    data: { size: 7 },
  });
  expect(notifications).toEqual([
    { selection: { kind: 'StoreReadResult.Success', data: { size: 5 } } },
    { record: 5 },
  ]);
});
