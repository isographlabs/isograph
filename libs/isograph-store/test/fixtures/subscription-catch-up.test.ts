import { expect, test } from 'vitest';
import {
  callSubscriptions,
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  readFromStore,
  subscribe,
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

test('a subscription catches up and handles a nested change', () => {
  const root: StoreLink = {
    __typename: 'Item' as TypeName,
    __link: '1' as DataId,
  };
  const count = 'count' as ScalarParentRecordKey;
  const rootRecord: StoreRecord = {};
  rootRecord[count] = 1;
  const store = createBaseStoreLayer({
    [root.__typename]: {
      [root.__link]: rootRecord,
    },
  });

  const state: StoreSubscriptionState = { store, subscriptions: new Set() };
  const selections: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key: count, listDepth: 0 as ListDepth },
  ];
  const before = readFromStore(store, root, selections);
  const record = getMutableStoreRecordProxy(store, root);
  const changed = new Map([[root.__typename, new Set([root.__link])]]);
  const events: Array<StoreReadResult> = [];
  record[count] = 2;
  const cleanup = subscribe(
    state,
    before,
    root,
    (next) => {
      events.push(next.item);
      if (record[count] === 2 || record[count] === 3) {
        record[count] = record[count] + 1;
        callSubscriptions(state, changed);
      }
    },
    selections,
  );
  expect(events.splice(0)).toEqual([
    { kind: 'StoreReadResult.Success', data: { count: 2 } },
  ]);
  callSubscriptions(state, changed);
  expect(events.splice(0)).toEqual([
    { kind: 'StoreReadResult.Success', data: { count: 3 } },
    { kind: 'StoreReadResult.Success', data: { count: 4 } },
  ]);
  callSubscriptions(state, changed);
  cleanup();
  expect(events).toEqual([]);
  expect(state.subscriptions.size).toBe(0);
});
