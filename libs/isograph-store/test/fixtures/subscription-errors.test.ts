import { expect, test } from 'vitest';
import {
  callSubscriptions,
  createBaseStoreLayer,
  getOrInsertRecord,
  readFromStore,
  subscribe,
  subscribeToAnyChange,
  type DataId,
  type ListDepth,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreRecord,
  type StoreSelections,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('subscriptions report read and callback errors and continue delivery', () => {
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

  const events: Array<string> = [];
  const state: StoreSubscriptionState = {
    store,
    subscriptions: new Set(),
    onError: (error) => {
      events.push(String(error));
      throw new Error('Reporting failed.');
    },
  };
  const selections: StoreSelections = [
    { kind: 'StoreSelection.Scalar', key: count, listDepth: 0 as ListDepth },
  ];
  const record = getOrInsertRecord(store.data, root);
  const before = readFromStore(store, root, selections);
  record[count] = 2;
  subscribe(
    state,
    before,
    root,
    () => {
      throw new Error('Selected callback failed.');
    },
    selections,
  );
  expect(events.splice(0)).toEqual(['Error: Selected callback failed.']);
  subscribeToAnyChange(state, () => events.push('delivered'));
  Object.defineProperty(record, count, {
    get() {
      throw new Error('Read failed.');
    },
  });
  const changed = new Map([[root.__typename, new Set([root.__link])]]);
  callSubscriptions(state, changed);
  expect(events.splice(0)).toEqual(['Error: Read failed.', 'delivered']);
  try {
    subscribe(state, before, root, () => events.push('unexpected'), selections);
  } catch (error) {
    events.push(String(error));
  }
  expect(events.splice(0)).toEqual(['Error: Read failed.']);
  const withoutHandler: StoreSubscriptionState = {
    store,
    subscriptions: new Set(),
  };
  subscribeToAnyChange(withoutHandler, () => {
    throw new Error('Listener failed.');
  });
  subscribeToAnyChange(withoutHandler, () => events.push('delivered'));
  callSubscriptions(withoutHandler, changed);
  expect(state.subscriptions.size).toBe(2);
  expect(events).toEqual(['delivered']);
});
