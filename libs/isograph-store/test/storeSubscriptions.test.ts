import { describe, expect, it, vi } from 'vitest';
import { readFromStore, type EncounteredIds } from '../src/readFromStore';
import {
  type DataId,
  type LinkedParentRecordKey,
  type ScalarParentRecordKey,
  type StoreLink,
  type TypeName,
} from '../src/recordStore';
import { addOptimisticNetworkResponseStoreLayer } from '../src/optimisticStoreLayer';
import {
  createBaseStoreLayer,
  getMutableStoreRecordProxy,
  type StoreLayer,
} from '../src/storeLayer';
import type { ListDepth, StoreSelections } from '../src/storeSelection';
import {
  callSubscriptions,
  subscribe,
  subscribeToAnyChangesToRecord,
  type StoreSubscriptionState,
} from '../src/storeSubscriptions';

const user = 'User' as TypeName;
const viewer: StoreLink = { __typename: user, __link: '1' as DataId };
const first: StoreLink = { __typename: user, __link: '2' as DataId };
const second: StoreLink = { __typename: user, __link: '3' as DataId };
const name = 'name' as ScalarParentRecordKey;
const friend = 'friend' as LinkedParentRecordKey;
const names: StoreSelections = [
  { kind: 'StoreSelection.Scalar', key: name, listDepth: 0 as ListDepth },
];
const friendsName: StoreSelections = [
  {
    kind: 'StoreSelection.Linked',
    key: friend,
    listDepth: 0 as ListDepth,
    selections: names,
  },
];

function createState() {
  const subscriptions: StoreSubscriptionState['subscriptions'] = new Set();
  return { store: createBaseStoreLayer() as StoreLayer, subscriptions };
}

function change(link: StoreLink): EncounteredIds {
  return new Map([[link.__typename, new Set([link.__link])]]);
}

describe('record subscriptions', () => {
  it('calls the subscriber for its own ID and type', () => {
    const state = createState();
    const callback = vi.fn();
    subscribeToAnyChangesToRecord(state, viewer, callback);
    callSubscriptions(state, change(viewer));
    expect(callback).toHaveBeenCalledOnce();
  });

  it('ignores a sibling ID of the same type', () => {
    const state = createState();
    const callback = vi.fn();
    subscribeToAnyChangesToRecord(state, viewer, callback);
    callSubscriptions(state, change(first));
    expect(callback).not.toHaveBeenCalled();
  });

  it('ignores the same ID under another type', () => {
    const state = createState();
    const callback = vi.fn();
    subscribeToAnyChangesToRecord(state, viewer, callback);
    callSubscriptions(
      state,
      change({ ...viewer, __typename: 'Account' as TypeName }),
    );
    expect(callback).not.toHaveBeenCalled();
  });

  it('can unsubscribe another listener during delivery', () => {
    const state = createState();
    const callback = vi.fn();
    subscribeToAnyChangesToRecord(state, viewer, () => release());
    const release = subscribeToAnyChangesToRecord(state, viewer, callback);
    callSubscriptions(state, change(viewer));
    expect(callback).not.toHaveBeenCalled();
  });
});

describe('selection subscriptions', () => {
  it('rereads on subscribe to deliver a change since the first read', () => {
    const state = createState();
    const person = getMutableStoreRecordProxy(state.store, viewer);
    person[name] = 'Mary';
    const initial = readFromStore(state.store, viewer, names);
    person[name] = 'Maria';
    const callback = vi.fn();
    const release = subscribe(state, initial, viewer, callback, names);
    expect(callback).toHaveBeenCalledWith({
      encounteredRecords: change(viewer),
      item: { kind: 'StoreReadResult.Success', data: { name: 'Maria' } },
    });
    release();
    person[name] = 'Miriam';
    callSubscriptions(state, change(viewer));
    expect(callback).toHaveBeenCalledOnce();
  });

  it('follows the new record when a redirect preserves the selected data', () => {
    const state = createState();
    const person = getMutableStoreRecordProxy(state.store, viewer);
    person[friend] = first;
    getMutableStoreRecordProxy(state.store, first)[name] = 'Jo';
    const newFriend = getMutableStoreRecordProxy(state.store, second);
    newFriend[name] = 'Jo';
    const callback = vi.fn();
    subscribe(
      state,
      readFromStore(state.store, viewer, friendsName),
      viewer,
      callback,
      friendsName,
    );
    person[friend] = second;
    callSubscriptions(state, change(viewer));
    expect(callback).not.toHaveBeenCalled();
    newFriend[name] = 'Joanna';
    callSubscriptions(state, change(second));
    expect(callback).toHaveBeenCalledOnce();
    expect(callback.mock.calls[0]?.[0].item.data).toEqual({
      friend: { name: 'Joanna' },
    });
  });

  it('rereads missing records when they arrive', () => {
    const state = createState();
    getMutableStoreRecordProxy(state.store, viewer)[friend] = first;
    const initial = readFromStore(state.store, viewer, friendsName);
    expect(initial.item).toMatchObject({
      kind: 'StoreReadResult.MissingData',
      recordLink: first,
    });
    const callback = vi.fn();
    subscribe(state, initial, viewer, callback, friendsName);
    getMutableStoreRecordProxy(state.store, first)[name] = 'Yuki';
    callSubscriptions(state, change(first));
    expect(callback.mock.calls[0]?.[0].item.data).toEqual({
      friend: { name: 'Yuki' },
    });
  });

  it('reads the active layer again when an optimistic layer is removed', () => {
    const state = createState();
    const base = state.store;
    getMutableStoreRecordProxy(base, viewer)[name] = 'Morgan';
    state.store = addOptimisticNetworkResponseStoreLayer(base);
    getMutableStoreRecordProxy(state.store, viewer)[name] = 'Mo';
    const callback = vi.fn();
    subscribe(
      state,
      readFromStore(state.store, viewer, names),
      viewer,
      callback,
      names,
    );
    state.store = base;
    callSubscriptions(state, change(viewer));
    expect(callback.mock.calls[0]?.[0].item.data).toEqual({ name: 'Morgan' });
  });
});
