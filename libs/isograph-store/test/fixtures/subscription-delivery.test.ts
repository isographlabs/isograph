import { expect, test } from 'vitest';
import {
  callSubscriptions,
  createBaseStoreLayer,
  onNextChangeToRecord,
  subscribeToAnyChange,
  subscribeToAnyChangesToRecord,
  type DataId,
  type StoreLink,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

test('subscriptions follow registration order and match each changed record', async () => {
  const store = createBaseStoreLayer({});

  const state: StoreSubscriptionState = { store, subscriptions: new Set() };
  const item: StoreLink = {
    __typename: 'Item' as TypeName,
    __link: '1' as DataId,
  };
  const events: Array<
    | 'store'
    | 'remove and add listeners'
    | 'added'
    | 'record'
    | 'removed'
    | 'once'
  > = [];
  const publish = (link: StoreLink) =>
    callSubscriptions(
      state,
      new Map([[link.__typename, new Set([link.__link])]]),
    );
  const wholeStore = () => events.push('store');
  const removeFirst = subscribeToAnyChange(state, wholeStore);
  subscribeToAnyChange(state, wholeStore);
  const removeOnce = subscribeToAnyChange(state, () => {
    events.push('remove and add listeners');
    removeOnce();
    removeFirst();
    removeSkipped();
    subscribeToAnyChange(state, () => events.push('added'));
  });
  subscribeToAnyChangesToRecord(state, item, () => events.push('record'));
  const removeSkipped = subscribeToAnyChange(state, () =>
    events.push('removed'),
  );
  const next = onNextChangeToRecord(state, item).then(() =>
    events.push('once'),
  );
  callSubscriptions(state, new Map());
  expect(events.splice(0)).toEqual([
    'store',
    'store',
    'remove and add listeners',
    'added',
  ]);
  publish({ ...item, __link: '2' as DataId });
  expect(events.splice(0)).toEqual(['store', 'added']);
  publish({ ...item, __typename: 'Other' as TypeName });
  expect(events.splice(0)).toEqual(['store', 'added']);
  publish(item);
  await next;
  expect(events.splice(0)).toEqual(['store', 'record', 'added', 'once']);
  publish(item);
  expect(events).toEqual(['store', 'record', 'added']);
  expect(state.subscriptions.size).toBe(3);
});
