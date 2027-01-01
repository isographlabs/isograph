import type { CleanupFn } from '@isograph/disposable-types';
import {
  readFromStore,
  type EncounteredIds,
  type StoreRead,
} from './readFromStore';
import type { StoreLink } from './recordStore';
import type { StoreLayer } from './storeLayer';
import type { StoreSelections } from './storeSelection';

export type StoreSubscriptionState = {
  readonly store: StoreLayer;
  readonly subscriptions: Set<(changed: EncounteredIds) => void>;
  readonly onError?: (error: unknown) => void;
};

export function subscribe(
  mutableState: StoreSubscriptionState,
  previous: StoreRead,
  root: StoreLink,
  callback: (next: StoreRead) => void,
  selections: StoreSelections,
): CleanupFn {
  let current = previous;
  const reread = () => {
    const next = readFromStore(mutableState.store, root, selections, current);
    const changed = next.item !== current.item;
    current = next;
    if (changed) notify(mutableState, () => callback(next));
  };
  const subscription = (changed: EncounteredIds) => {
    if (hasOverlappingIds(changed, current.encounteredRecords)) reread();
  };
  reread();
  mutableState.subscriptions.add(subscription);
  return () => mutableState.subscriptions.delete(subscription);
}

export function subscribeToAnyChange(
  mutableState: StoreSubscriptionState,
  callback: () => void,
): CleanupFn {
  const subscription = () => callback();
  mutableState.subscriptions.add(subscription);
  return () => mutableState.subscriptions.delete(subscription);
}

export function subscribeToAnyChangesToRecord(
  mutableState: StoreSubscriptionState,
  link: StoreLink,
  callback: () => void,
): CleanupFn {
  const subscription = (changed: EncounteredIds) => {
    if (changed.get(link.__typename)?.has(link.__link) === true) callback();
  };
  mutableState.subscriptions.add(subscription);
  return () => mutableState.subscriptions.delete(subscription);
}

export function callSubscriptions(
  state: StoreSubscriptionState,
  changed: EncounteredIds,
): void {
  for (const subscription of state.subscriptions) {
    notify(state, () => subscription(changed));
  }
}

export function onNextChangeToRecord(
  mutableState: StoreSubscriptionState,
  link: StoreLink,
): Promise<void> {
  return new Promise((resolve) => {
    const unsubscribe = subscribeToAnyChangesToRecord(
      mutableState,
      link,
      () => {
        unsubscribe();
        resolve();
      },
    );
  });
}

function notify(state: StoreSubscriptionState, callback: () => void): void {
  try {
    callback();
  } catch (error) {
    try {
      state.onError?.(error);
    } catch {}
  }
}

function hasOverlappingIds(
  first: EncounteredIds,
  second: EncounteredIds,
): boolean {
  for (const [typeName, ids] of first) {
    const candidates = second.get(typeName);
    if (candidates === undefined) continue;
    for (const id of ids) {
      if (candidates.has(id)) return true;
    }
  }
  return false;
}
