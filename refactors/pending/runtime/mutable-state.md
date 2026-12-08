# Mutable state in the construction model

Status: under discussion. Not approved for implementation.

This doc builds on `refactors/pending/runtime/construction.md` (REST) as implemented by `libs/isograph-runtime/src/loadPlan.ts` and `demos/construction/src`. `loadEntrypoint` constructs every node of a load plan once, synchronously, and knows nothing about time. Fields decide what to do with time. Render reads and does no side effects. A list is handled inside one field. This doc keeps all of that and adds change: event handlers, mutation responses, refetches, pagination and subscriptions write values after construction.

Upstream paths are under `../isograph/libs/isograph-react/src` unless they name another directory.

## Decisions

1. What a mutable value is. Upstream: a field of a record in the runtime-owned normalized store, written through the proxy setter of `startUpdate` (`core/startUpdate.ts:57-98`, setter `:209-219`). Options: a cell library outside the runtime, at the tier of PromiseWrapper; mutable records the runtime knows about. Held: a cell outside the runtime. This deviates from upstream because the i2 runtime has no store and passes values it does not inspect (`loadPlan.ts:84-94`); knowing about cells would make it own record identity and change notification.
2. The cell implementation, now or later. Upstream: isograph-react uses no cells; `libs/pico-js` and `libs/puchi/src/index.ts:67-251` exist upstream and nothing in isograph-react imports them. Options: Pico now through Puchi (`source`, `derived`, `batch`, `subscribe`); a hand-rolled `Cell` now and Pico later. Held: Puchi now, plus one new Puchi export, `retain`. Glitch-free batched derivation with a `===` cutoff is what Pico implements and proves (`libs/pico-js/docs/correctness.md`); a hand-rolled cell would reimplement it, and AGENTS.md says to use the existing library.
3. Whether the runtime ever re-runs a field. Upstream: on each change `callSubscriptions` re-reads every overlapping fragment (`core/subscribe.ts:63-109`, `:111-162`), and the read calls every eager resolver again (`core/read.ts:530-600`). Options: the runtime reconstructs the dependents of a changed node, which needs per-node dependency tracking and knowledge of the cell type; fields are constructed once and return cells, and derivation runs in derived cells. Held: construct once, derive in cells. Reconstructing a field reruns its side effects (fetches) and replaces component values, so React remounts their subtrees and drops their state. Derived cells keep every component value's identity, and `loadPlan.ts` does not change.
4. How a UI re-renders. Cells do not depend on React: `subscribe` is the contract, and each framework gets a thin adapter (React: `useCell` below; plain DOM code: `subscribe` and re-render the element). How React re-renders: Upstream: a `useState` read plus a `useEffect` subscription that re-reads on subscribe (`react/useReadAndSubscribe.ts:33-42`, `react/useRerenderOnChange.ts:21-37`, `core/subscribe.ts:32-36`). Options: that; `useCell`, a `useSyncExternalStore` over one cell. Held: `useCell`, for the reasons `refactors/pending/runtime/react.md` gives (no second copy in React state, no tearing, no write lost between render and subscribe). `useCell` is the "special rerender function": the component that reads a cell calls it, and React re-renders exactly that component. The runtime has no rerender function.
5. Where PromiseWrapper sits relative to a cell. Upstream: the store holds plain values and the network request is a PromiseWrapper beside them (`core/FragmentReference.ts:70`). Options: `Source<PromiseWrapper<T>>`; `PromiseWrapper<Source<T>>`. Held: `PromiseWrapper<Source<T>>`. A pending wrapper written into a cell makes every reader suspend in a synchronous update (a `useSyncExternalStore` update cannot be a transition), which replaces shown content with a fallback; with the held type a refetch or mutation can only write a resolved value. A derived computation never reads a PromiseWrapper, because settling is not a write and the derived cell would not recompute. Where a derivation must see settling, `promiseStateCell` turns settling into a write.
6. Record identity, and how a response writes into records. Upstream: normalized records keyed by typename and id; every network response and every `startUpdate` writes there and then calls subscriptions (`core/writeData.ts:39-55`, `core/makeNetworkRequest.ts:242-271`). Options: identity per construction path (each `to User` field's value is its own record, so two paths to `u2` hold two copies); a library table of live records keyed by id, which every response writes into. Held: the table (`users.ts`), refcounted by the fields that hold a record. It is module-scoped because `FieldInput` has no environment (`loadPlan.ts:40-46`). In a store build, the table is what `refactors/pending/runtime/store-integration.md` replaces with the normalized store; nothing else in this doc depends on it.
7. App-declared state keyed by id, and what owns its lifetime. Upstream: client-only state is an `@updatable` field on a store record, written by `startUpdate` (`core/startUpdate.ts:209-219`) and dropped when garbage collection finds no retained query reaching the record (`core/garbageCollection.ts:65-120`). Options for the owner: the record (the state lives in the record table entry and resets when the last holder releases); the entrypoint (fields cannot reach it, because `FieldInput` has no environment); a registry the declaring module owns, keyed by any string, living for the page session. Held: the session registry (`keyedCells`). `hasBeenFriendedInSession` means "during this session"; owned by the record it would reset to `false` after navigating away and back. The registry holds one source per key seen, which is O(users seen). The key is any string, so state keyed by something other than an id uses a string the declaring module builds (`${userId}:${postId}`). The registry does not depend on the record table or on a store, so it works unchanged in a store build.
8. How a derived field such as `friendedCount` stays current. Upstream: an eager resolver is called again on every read (`core/read.ts:600`). Held: the field returns a retained derived cell; Pico reruns it only when a cell it read changed, and its dependency set follows the list as the list grows.
9. How a list field reconciles item plans when its input changes. Upstream: pagination keeps loaded pages per hook instance in React state (`loadable-hooks/useSkipLimitPagination.ts:96-98`, `:236`) and reads each page as its own fragment (`:284-293`). Options: rebuild every item on change; reconcile by key (`keyedItems`): keep the item whose key stays, construct an item plan for each new key, clean up the item plan of each removed key. Held: by key. Rebuilding refetches every friend and remounts every row. The reconcile runs in a microtask after the flush, because Puchi throws on a write inside a subscriber (`libs/puchi/README.md`, Sources, derived values and subscriptions).
10. How many list nodes a load plan has for one list field. Upstream: two hooks paginating the same field hold two page lists (`loadable-hooks/useSkipLimitPagination.ts:96`). Options: one list node per selector, each with its own pages; one list node per (field, args, parentRecord) whose item plan is the union of every selector's selection set under it. Held: one node. `friendedCount` and HomePage's rows must count and show the same pages; with two nodes, "Load more" grows one of them. This is a compiler change; the runtime is unchanged.
11. A link whose target changes (`bestFriend` after a write to `bestFriendId`). Upstream: the reader follows the link currently in the store (`core/read.ts:193`). Options: the runtime reconstructs the subtree; every record backing becomes a cell of its target and every side-effecting field restarts itself; the link field runs the selection set under it as an item plan keyed by the target id, a list of at most one item through `keyedItems`. Held: the item plan per target. It reuses decision 9 and needs no runtime change. The demo's `bestFriend` stays a fixed link, because nothing in the demo writes `bestFriendId`.
12. How a field keeps a derived cell's cache alive. Options: a new Puchi `retain` (a Pico retain with no `onChange`); `subscribe` with a no-op listener. Held: `retain`. A listener makes the cell recompute in every flush that reaches it, rendered or not. An unretained cell can be disposed between render and commit, and its recompute returns a new snapshot that is not `===`, which costs `useSyncExternalStore` an extra render.

## The cell library

```ts
// from libs/puchi/src/index.ts: the new export. createDerivedReader adds `[keepAlive]: keep` beside `[observe]: listen`.
const keepAlive = Symbol('puchi.retain');
export interface Derived<T> {
  (): T;
  readonly [observe]: (listener: Listener<T>, onError: ErrorHandler) => () => void;
  readonly [keepAlive]: () => () => void;
}

// inside createDerivedReader, next to listen:
function keep(): () => void {
  requireOutsideComputationOrSubscriber();
  if (isWriteBatchOpen) throw new Error('A retain cannot start inside a write batch.');
  let retained: Retain<Stored> | undefined = retainDerivedNode(handle);
  return () => {
    if (retained !== undefined) {
      requireOutsideComputationOrSubscriber();
      releaseRetain(retained);
      retained = undefined;
    }
  };
}

/** Keeps `node`'s cached value and its dependencies until the returned release runs. Calls no listener. The release is idempotent, like the stop function `subscribe` returns. */
export function retain<T>(node: Derived<T>): () => void {
  return node[keepAlive]();
}
```

```tsx
// from demos/construction/src/cells.ts (new). A library at the tier of promiseHelpers.ts: loadEntrypoint does not import it.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { batch, type Derived, derived, retain, type Source, source, subscribe } from '@isograph/puchi';
import { getPromiseState, type PromiseState, type PromiseWrapper } from '@isograph/runtime';
import { useCallback, useSyncExternalStore } from 'react';

/** A value that changes. Framework-agnostic: any code reads it by calling it and listens with `subscribe`. In React, render
 * reads it only through `useCell`, the React adapter; other frameworks and plain code use `subscribe` directly. */
export type Cell<T> = Source<T> | Derived<T>;

/** Reads `cell` in render and re-renders this component when the cell's value changes. */
export function useCell<T>(cell: Cell<T>): T {
  const subscribeToCell = useCallback((onChange: () => void) => subscribe(cell, onChange), [cell]);
  return useSyncExternalStore(subscribeToCell, cell);
}

/** A derived cell whose cached value lives until the cleanup runs. A field returns the cleanup as its own. */
export function derivedDisposable<T>(compute: (previous: T | undefined) => T): ItemCleanupPair<Derived<T>> {
  const cell = derived(compute);
  return [cell, retain(cell)];
}

/** Where a cleanup-guarded callback stands. */
type Liveness = 'Live' | 'Disposed';

/** A cell holding `wrapper`'s state. Settling is a write, so a derived cell that reads this one recomputes when `wrapper` settles. */
export function promiseStateCell<T>(wrapper: PromiseWrapper<T>): ItemCleanupPair<Cell<PromiseState<T, unknown>>> {
  const state = source<PromiseState<T, unknown>>(getPromiseState(wrapper));
  let liveness: Liveness = 'Live';
  if (state().kind === 'Pending') {
    wrapper.promise.then(
      (value) => liveness === 'Live' && state.set({ kind: 'Ok', value }),
      (error: unknown) => liveness === 'Live' && state.set({ kind: 'Err', error }),
    );
  }
  return [state, () => { liveness = 'Disposed'; }];
}

/** Session-lived state declared by the app, one source per key. Entries are never removed (decision 7). */
export function keyedCells<V>(initial: (key: string) => V): (key: string) => Source<V> {
  const cells = new Map<string, Source<V>>();
  return (key) => {
    const existing = cells.get(key);
    if (existing !== undefined) return existing;
    const created = source(initial(key));
    cells.set(key, created);
    return created;
  };
}

export type Keyed<V> = { readonly key: string; readonly value: V };

/** Where a keyedItems reconcile stands. */
type ReconcileStatus = 'Idle' | 'Scheduled' | 'Disposed';

/**
 * One item per key of `keys`, constructed by `construct` when its key first appears and cleaned up when its key leaves
 * `keys`. An item whose key stays keeps its value, so its components keep their state. A repeated key keeps its first
 * position. Reconciling runs in a microtask after the write to `keys`, because Puchi forbids writes in a subscriber;
 * several writes before that microtask reconcile once, against the last value.
 */
export function keyedItems<V>(
  keys: Cell<ReadonlyArray<string>>,
  construct: (key: string) => ItemCleanupPair<V>,
): ItemCleanupPair<Derived<ReadonlyArray<Keyed<V>>>> {
  const live = new Map<string, ItemCleanupPair<V>>();
  const reconcile = (next: ReadonlyArray<string>): ReadonlyArray<Keyed<V>> => {
    const nextKeys = new Set(next);
    [...live].reverse().forEach(([key, [, cleanup]]) => {
      if (!nextKeys.has(key)) {
        live.delete(key);
        cleanup();
      }
    });
    return [...nextKeys].map((key) => {
      const item = live.get(key) ?? construct(key);
      live.set(key, item);
      return { key, value: item[0] };
    });
  };
  const items = source(reconcile(keys()));
  let status: ReconcileStatus = 'Idle';
  const stop = subscribe(keys, () => {
    if (status !== 'Idle') return;
    status = 'Scheduled';
    queueMicrotask(() => {
      if (status === 'Disposed') return;
      status = 'Idle';
      items.set(reconcile(keys()));
    });
  });
  const [view, release] = derivedDisposable(() => items());
  return [
    view,
    () => {
      status = 'Disposed';
      stop();
      release();
      [...live.values()].reverse().forEach(([, cleanup]) => cleanup());
    },
  ];
}
```

`loadEntrypoint` must not run inside a derived computation, a subscriber, or a batch, because constructing calls `retain` and `subscribe`, and Puchi throws there. Construction runs in `useEffect` (`App.tsx`), in a promise callback (`chainDisposable`), or in the `keyedItems` microtask, which are all outside.

## The demo, end to end

The page shows the signed-in user `u1`, the best friend `u2` with a friend button, a count of friends friended this session, and the friends list (page 1 is `u2`, `u3`, `u4`) where each row has an avatar and a friend button. `u2` appears twice: as the best friend and as the first row. Clicking either `u2` button flips both buttons and the count, because both read the same keyed source. "Load more" fetches page 2 (`u5`, `u6`) and appends two rows; the three existing rows keep their components and do not refetch.

```ts
// from demos/construction/src/users.ts (new). The record table (decision 6) and the session state (decision 7).
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type Source, source } from '@isograph/puchi';
import { keyedCells } from './cells';

export type UserJson = {
  readonly id: string;
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
  /** Page 1 of the user's friends. */
  readonly friendIds: ReadonlyArray<string>;
};

/** The data backing a loaded User record. `json` is shared by every field that holds this user; `hasBeenFriendedInSession` is the session state for this id. */
export type UserRecord = {
  readonly id: string;
  readonly json: Source<UserJson>;
  readonly hasBeenFriendedInSession: Source<boolean>;
};

const friendedInSession = keyedCells<boolean>(() => false);

type Entry = { readonly record: UserRecord; holders: number };
const live = new Map<string, Entry>();

/** The live record for `json.id`. The first acquire creates it; a later acquire writes `json` into it. The cleanup drops the record when no holder remains. */
export function acquireUser(json: UserJson): ItemCleanupPair<UserRecord> {
  const existing = live.get(json.id);
  const entry: Entry =
    existing ?? {
      record: { id: json.id, json: source(json), hasBeenFriendedInSession: friendedInSession(json.id) },
      holders: 0,
    };
  if (existing === undefined) live.set(json.id, entry);
  else entry.record.json.set(json);
  entry.holders += 1;
  return [
    entry.record,
    () => {
      entry.holders -= 1;
      if (entry.holders === 0) live.delete(json.id);
    },
  ];
}

/** Writes a mutation or refetch response into the live record for `json.id`. With no holder there is no record to write, and the response is dropped. */
export function receiveUser(json: UserJson): void {
  live.get(json.id)?.record.json.set(json);
}
```

```tsx
// from demos/construction/src/User.tsx. Before: `type User = PromiseWrapper<UserJson | null>`, and each `to User`
// field returned fetchDisposable(url). After: the entity is backed by the record, and the `to User` fields go
// through fetchUser.

// iso(`entity User`)<PromiseWrapper<UserRecord | null>>();
export type User = PromiseWrapper<UserRecord | null>;

/** Fetches `url` and holds the record of the user in the response for as long as the field lives. */
function fetchUser(url: string): ItemCleanupPair<User> {
  return chainDisposable(fetchDisposable<UserJson | null>(url), (json) => {
    if (json == null) return [wrapResolvedValue(null), () => {}];
    const [record, release] = acquireUser(json);
    return [wrapResolvedValue(record), release];
  });
}

export const user = (): ItemCleanupPair<User> => fetchUser('/user');

export const userById = ({ parameters }: { readonly parameters: { readonly id: string } }): ItemCleanupPair<User> =>
  fetchUser(`/users/${parameters.id}`);

// avatarUrl and bestFriendId read `json` once, when the record loads: nothing in the demo writes those parts of a
// user, and bestFriend is a fixed link (decision 11). `image`, `Avatar` and `FriendAvatar` are unchanged.
export const avatarUrl = ({ self }: { readonly self: User }): ItemCleanupPair<PromiseWrapper<string | null>> => [
  mapPromiseWrapper(self, (record) => record?.json().avatarUrl ?? null),
  () => {},
];

export const bestFriendId = ({ self }: { readonly self: User }): ItemCleanupPair<PromiseWrapper<string | null>> => [
  mapPromiseWrapper(self, (record) => record?.json().bestFriendId ?? null),
  () => {},
];

export const bestFriend = ({ data }: { readonly data: { readonly bestFriendId: PromiseWrapper<string | null> } }): ItemCleanupPair<User> =>
  chainDisposable(data.bestFriendId, (id) => (id == null ? [wrapResolvedValue(null), () => {}] : fetchUser(`/users/${id}`)));

// The button. No selection set: it reads `self`. The click writes the session source, and every useCell over it
// re-renders. Turning it on also sends the befriend mutation, whose response receiveUser writes into the record.

// export const FriendButton = iso(`
//   field User.FriendButton
// `)(({ self }): ItemCleanupPair<Component<{}>> => [() => { ... }, () => {}]);
export const FriendButton = ({ self }: { readonly self: User }): ItemCleanupPair<Component<{}>> => [
  () => {
    const record = readPromise(self);
    return record == null ? null : <Toggle record={record} />;
  },
  () => {},
];

function Toggle({ record }: { readonly record: UserRecord }) {
  const friended = useCell(record.hasBeenFriendedInSession);
  const onClick = () => {
    const next = !record.hasBeenFriendedInSession();
    record.hasBeenFriendedInSession.set(next);
    if (next) {
      const [response] = fetchDisposable<UserJson>(`/users/${record.id}/befriend`);
      response.promise.then(receiveUser);
    }
  };
  return <button onClick={onClick}>{friended ? 'Friended' : 'Friend'}</button>;
}

// A derivation needs the flag as a cell that exists before the record loads: false until then, and the record's
// session source after. promiseStateCell makes the load a write, so friendedCount recomputes when a row whose user
// was already friended (u2, through the best friend's button) finishes loading.

// export const hasBeenFriendedInSession = iso(`
//   field User.hasBeenFriendedInSession
// `)(({ self }): ItemCleanupPair<Derived<boolean>> => ...);
export const hasBeenFriendedInSession = ({ self }: { readonly self: User }): ItemCleanupPair<Derived<boolean>> => {
  const [state, cleanupState] = promiseStateCell(self);
  const [friended, release] = derivedDisposable(() => {
    const loaded = state();
    return loaded.kind === 'Ok' && loaded.value !== null && loaded.value.hasBeenFriendedInSession();
  });
  return [friended, () => { release(); cleanupState(); }];
};
```

```tsx
// from demos/construction/src/friends.tsx. Before: friends ran the item plan once per id in u.friendIds and returned
// a resolved array. After: the ids are a cell (page 1 from json, then each loaded page), and keyedItems reconciles.

/** The value of a friend's item plan: the union of every selector's selection set under `friends` (decision 10). */
export type Friend = {
  readonly FriendAvatar: Component<{ size: number }>;
  readonly FriendButton: Component<{}>;
  readonly hasBeenFriendedInSession: Derived<boolean>;
};

export type FriendPage = { readonly ids: ReadonlyArray<string>; readonly nextPage: number | null };

/** Where "Load more" stands. */
type PageLoad = { readonly kind: 'Ready'; readonly page: number } | { readonly kind: 'Loading' } | { readonly kind: 'NoMorePages' };

export type FriendList = {
  readonly items: Derived<ReadonlyArray<Keyed<Friend>>>;
  readonly pageLoad: Cell<PageLoad>;
  /** Fetches the next page and appends its ids. Does nothing unless `pageLoad` is Ready. */
  readonly loadMore: () => void;
};

export const friends = ({ self }: { readonly self: User }): ItemCleanupPair<PromiseWrapper<FriendList | null>> =>
  chainDisposable(self, (record) => {
    if (record == null) return [wrapResolvedValue(null), () => {}];
    const [list, cleanup] = friendList(record);
    return [wrapResolvedValue(list), cleanup];
  });

function friendList(record: UserRecord): ItemCleanupPair<FriendList> {
  const pages = source<ReadonlyArray<ReadonlyArray<string>>>([]);
  const pageLoad = source<PageLoad>({ kind: 'Ready', page: 2 });
  const [ids, releaseIds] = derivedDisposable(() => [...record.json().friendIds, ...pages().flat()]);
  const [items, cleanupItems] = keyedItems(ids, (id) => loadEntrypoint(friendPlan, { id }) as ItemCleanupPair<Friend>);
  let cancelPage: CleanupFn = () => {};
  const loadMore = () => {
    const current = pageLoad();
    if (current.kind !== 'Ready') return;
    pageLoad.set({ kind: 'Loading' });
    const [response, cancel] = fetchDisposable<FriendPage>(`/users/${record.id}/friends?page=${current.page}`);
    cancelPage = cancel;
    response.promise.then(
      (page) => {
        const loaded = pages(); // Puchi throws on a read inside a batch
        batch(() => {
          pages.set([...loaded, page.ids]);
          pageLoad.set(page.nextPage == null ? { kind: 'NoMorePages' } : { kind: 'Ready', page: page.nextPage });
        });
      },
      () => pageLoad.set(current),
    );
  };
  return [{ items, pageLoad, loadMore }, () => { cancelPage(); cleanupItems(); releaseIds(); }];
}

export function FriendListView({ friends }: { readonly friends: PromiseWrapper<FriendList | null> }) {
  const list = readPromise(friends);
  return list == null ? null : <Rows list={list} />;
}

function Rows({ list }: { readonly list: FriendList }) {
  const items = useCell(list.items);
  const pageLoad = useCell(list.pageLoad);
  return (
    <>
      {items.map(({ key, value }) => (
        <Suspense key={key} fallback={<p>Loading friend...</p>}>
          <value.FriendAvatar size={32} />
          <value.FriendButton />
        </Suspense>
      ))}
      {pageLoad.kind === 'NoMorePages' ? null : (
        <button disabled={pageLoad.kind === 'Loading'} onClick={list.loadMore}>Load more</button>
      )}
    </>
  );
}

// field User.friendedCount { friends { hasBeenFriendedInSession } }. It reads the same friends node as HomePage, so it
// counts every loaded page; the derived cell re-reads `items` and each row's flag, so a new row joins its dependencies.
export const friendedCount = ({ data }: { readonly data: { readonly friends: PromiseWrapper<FriendList | null> } }): ItemCleanupPair<PromiseWrapper<Derived<number> | null>> =>
  chainDisposable(data.friends, (list) => {
    if (list == null) return [wrapResolvedValue(null), () => {}];
    const [count, release] = derivedDisposable(() => list.items().filter(({ value }) => value.hasBeenFriendedInSession()).length);
    return [wrapResolvedValue(count), release];
  });

export function FriendedCount({ count }: { readonly count: PromiseWrapper<Derived<number> | null> }) {
  const cell = readPromise(count);
  return cell == null ? null : <Count cell={cell} />;
}

function Count({ cell }: { readonly cell: Derived<number> }) {
  return <p>Friended this session: {useCell(cell)}</p>;
}
```

```tsx
// from demos/construction/src/HomePage.tsx. The literal gains FriendButton on the best friend, the friend row's
// FriendButton, and friendedCount; data's type gains the matching keys.
//   user { Avatar bestFriend { Avatar FriendButton } friends { FriendAvatar FriendButton } friendedCount }
<main>
  <p>User</p>
  <Suspense fallback={<p>Loading user...</p>}><data.user.Avatar size={48} /></Suspense>
  <p>Best friend</p>
  <Suspense fallback={<p>Loading best friend...</p>}>
    <data.user.bestFriend.Avatar size={32} />
    <data.user.bestFriend.FriendButton />
  </Suspense>
  <Suspense fallback={null}><FriendedCount count={data.user.friendedCount} /></Suspense>
  <p>Friends</p>
  <Suspense fallback={<p>Loading friends...</p>}><FriendListView friends={data.user.friends} /></Suspense>
</main>
```

```ts
// generated by hand; the compiler would generate this
// src/__isograph/User/friends/load_plan.ts. After: the union `{ FriendAvatar FriendButton hasBeenFriendedInSession }`.
// Nodes 0 to 3 are unchanged (userById, avatarUrl, image, FriendAvatar).
  // 4. User.FriendButton on node 0's record. No selection set; reads `self`.
  { field: () => FriendButton, args: {}, parentRecord: 0, selects: null },
  // 5. User.hasBeenFriendedInSession on node 0's record. No selection set; reads `self`.
  { field: () => hasBeenFriendedInSession, args: {}, parentRecord: 0, selects: null },
  // 6. A selection set on node 0's record, the item plan's value.
  {
    field: () => identity,
    args: {},
    parentRecord: 0,
    selects: [
      { alias: 'FriendAvatar', node: 3 },
      { alias: 'FriendButton', node: 4 },
      { alias: 'hasBeenFriendedInSession', node: 5 },
    ],
  },
```

```ts
// generated by hand; the compiler would generate this
// src/__isograph/Query/HomePage/load_plan.ts. After: nodes 0 to 7 are unchanged; the rest follow.
  // 8. User.FriendButton on node 3's record (the best friend).
  { field: () => FriendButton, args: {}, parentRecord: 3, selects: null },
  // 9. A selection set: `{ Avatar FriendButton }` on node 3's record.
  { field: () => identity, args: {}, parentRecord: 3, selects: [{ alias: 'Avatar', node: 7 }, { alias: 'FriendButton', node: 8 }] },
  // 10. User.friends on node 1's record. Its item plan is the union of HomePage's and friendedCount's selections.
  { field: () => friends, args: {}, parentRecord: 1, selects: null },
  // 11. User.friendedCount on node 1's record. `friends` here is node 10: one list node per field (decision 10).
  { field: () => friendedCount, args: {}, parentRecord: 1, selects: [{ alias: 'friends', node: 10 }] },
  // 12. A selection set on node 1's record.
  {
    field: () => identity,
    args: {},
    parentRecord: 1,
    selects: [
      { alias: 'Avatar', node: 5 },
      { alias: 'bestFriend', node: 9 },
      { alias: 'friends', node: 10 },
      { alias: 'friendedCount', node: 11 },
    ],
  },
  // 13. Query.HomePage on node 0's record. `user` here is node 12.
  { field: () => HomePage, args: {}, parentRecord: 0, selects: [{ alias: 'user', node: 12 }] },
```

```ts
// from demos/construction/src/promiseHelpers.ts. FakeUser becomes UserJson (it gains `id`); u1's page 1 is u2, u3, u4;
// u6 is new. respond() answers the page and befriend URLs. Its return type widens to the union of the bodies.
const users: { readonly [id: string]: UserJson } = {
  u1: { id: 'u1', avatarUrl: avatarDataUri('#777777', 'u1'), bestFriendId: 'u2', friendIds: ['u2', 'u3', 'u4'] },
  // u2 to u5 as before, each with its `id`
  u6: { id: 'u6', avatarUrl: avatarDataUri('#a8902b', 'u6'), bestFriendId: null, friendIds: [] },
};

const friendPages: { readonly [url: string]: FriendPage } = {
  '/users/u1/friends?page=2': { ids: ['u5', 'u6'], nextPage: null },
};

function respond(url: string): UserJson | FriendPage | null {
  if (url === '/user') return users[CURRENT_USER_ID] ?? null;
  const page = friendPages[url];
  if (page !== undefined) return page;
  const id = /^\/users\/([^/]+)(?:\/befriend)?$/.exec(url)?.[1];
  if (id !== undefined) return users[id] ?? null;
  throw new Error(`fetchDisposable: no fake response for ${url}`);
}
```

The demo's `package.json` gains `@isograph/puchi: workspace:*`. `libs/isograph-runtime/src/loadPlan.ts` does not change.

What happens on a click on the best friend's button: `Toggle.onClick` sets `friendedInSession('u2')`. Pico marks the two `Toggle` subscriptions for `u2`, the `hasBeenFriendedInSession` derived cell of the `u2` row, and `friendedCount`. The flush recomputes them and calls each `useCell` listener once. React re-renders the two `Toggle`s and `Count`. HomePage, the rows, and every Avatar do not re-render.

## Costs and what cannot work

- Tearing. `useSyncExternalStore` re-renders synchronously when a cell changes during a concurrent render, so no two components show different versions. In exchange, a cell write inside `startTransition` is not deferred. Decision 5 keeps that from showing fallbacks over existing content: writes are resolved values. New rows suspend inside their own boundaries.
- Work in render. A mounted `useCell` gives its cell an `onChange` retain, so the flush recomputes the cell before React reads it. A write between construction and the first commit leaves a derived cell dirty, and the first `getSnapshot` recomputes it. That recompute is pure and memoized; render never starts a side effect.
- Reading a cell without `useCell` in render. The component reads once and does not re-render on a write. The types do not prevent it, because a hook and a plain call have the same type.
- Snapshot fields. A field that reads a cell once (`avatarUrl` and `bestFriendId` read `json()` inside `mapPromiseWrapper`) does not see later writes. A field that must follow writes returns a derived cell, or runs an item plan per value (decision 11).
- The reconcile microtask. Between a write to a list's keys and the microtask, React can render once with the old items. Each such render reads committed values, so it does not tear; it renders an extra time.
- A throwing item plan. If `construct` throws inside the reconcile microtask, the error is uncaught, `items` keeps its previous value, and the item plans constructed before the throw stay in `live` until the field's cleanup.
- Memory. Each derived cell is a Pico node retained for its plan's lifetime. `keyedCells` never frees entries (decision 7). The record table frees a record when its last holder releases, and a later load fetches it again.
- Response order. `acquireUser` and `receiveUser` apply responses in arrival order, so an older fetch that resolves after a mutation response overwrites it. Upstream applies responses in arrival order too (`core/makeNetworkRequest.ts:242-271`).
- Module scope. Pico keeps one graph and one batch per module (`libs/pico-js/docs/lifetimes.md`), and the record table and `keyedCells` registries are module-scoped. Server rendering shares all three across requests. Per-request isolation needs an environment in `FieldInput`, which is a `loadPlan.ts` change this doc does not make.
- A write inside a subscriber or a derived computation throws (Puchi). Code that reacts to a change and writes defers with `queueMicrotask`, as `keyedItems` does.
