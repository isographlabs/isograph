# Store integration: GraphQL records in the construction model

Status: under discussion. Not approved for implementation.

This doc puts a normalized store under the construction model (`refactors/pending/runtime/construction.md`, `libs/isograph-runtime/src/loadPlan.ts`, `demos/construction/src`) for GraphQL. A request node sends the entrypoint's merged query and writes the response into the store. The root node does nothing. Schema fields read records from the store and suspend until the store holds what they read. It builds on the cell library of `refactors/pending/runtime/mutable-state.md` (Puchi over Pico, `Cell`, `useCell`, `keyedItems`, `derivedDisposable`) and replaces that doc's record table (its decision 6) with the store. It replaces construction.md's GraphQL section, in which node 0 is the request and schema fields project one response.

Upstream paths without a directory are under `../isograph/libs/isograph-react/src/core`. Paths starting with `react/` are under `../isograph/libs/isograph-react/src`, and paths starting with `demos/` are under `../isograph`.

## Decisions

1. Where the store lives. Upstream: one store per environment; the app creates the environment and passes it down (`IsographEnvironment.ts:73-93`, `:178-209`). Options: one store per entrypoint; one per environment; a module-level singleton. Held: one per environment, as upstream. A per-entrypoint store cannot show a mutation response in another entrypoint's components, and a singleton gives every server render the same store.
2. How a field reaches the environment. Upstream: every read starts at a root link (`read.ts:74-83`) and gets the environment from React context (`react/useReadAndSubscribe.ts:32`); a constructor has no context. Options: an `environment` member on every `FieldInput`; a singleton; a third `loadEntrypoint` parameter that becomes node 0's `self`, so node 0's value is the environment and every record handle carries it. Held: the parameter. It changes one expression in `loadPlan.ts`, and a field reaches only the records it was handed.
3. Record ids and store keys. Upstream: `getDataIdOfNetworkResponse` (`cache.ts:599-642`) and `getParentRecordKey` (`cache.ts:454-521`). Held: store.md's Record ids and Store keys with the deltas stated there, and normalization-v0.md's root operation records (`Query:__ROOT`, `Mutation:__ROOT`). This doc adds nothing; the item is listed so that it stays closed.
4. How readers learn of a write. Upstream: after each normalize, `callSubscriptions` re-reads every fragment subscription whose records overlap the written ones and compares the results deeply (`subscribe.ts:63-109`, `:111-162`). Options: that; a listener set per store key; a Puchi source per store key, read through derived cells. Held: a Puchi source per store key (mutable-state.md decision 2; pico-runtime.md's store with one source per store key). A schema-field node reads one key of one record, so a write reaches exactly the cells of the keys it changed. A response writes many keys inside one `batch`, and Pico calls each subscriber once, after every cell is current; a bare listener set calls a reader of one key while other keys of the same response are still unwritten.
5. What a schema field's value is. Upstream: a read returns plain data and suspends while a key is missing (`read.ts:92-122`, `:616-634`). Options: a cell whose value can be a pending state; a `PromiseWrapper` of a cell (mutable-state.md decision 5). Held: `PromiseWrapper<Cell<T>>`. The wrapper settles at the key's first write, or with the request's error. After that the cell always holds a value, so a later write re-renders its readers and never suspends a shown component.
6. What a linked selection is. Upstream: the reader follows the link in the store at each read (`read.ts:636-651`), and a component is cached per record it was read on (`FragmentReference.ts:75-79`, `componentCache.ts:19-26`), so a link to another record gives another component. Options: flat, as the REST demo, with every node under the link following it; a nested load plan per linked selection, constructed once per target record (mutable-state.md decision 11). Held: the nested plan. It keys components by record as upstream does, treats a singular link as a list of at most one, and keeps `avatarUrl: String!` a `string`. The flat shape types every leaf under a nullable link as `| null`, which merges "no best friend" with "no URL". Cost: a parent reads a linked selection with `useCell` in a component of its own, as the REST demo's `FriendList` already does.
7. What a write re-runs. Options: re-call every constructor whose data changed and every node that selects it, up to the plan's last node (`useEffect` with dependencies); re-call only the nested plans whose target record changed, and re-render the components that read a changed cell. Held: the second, as mutable-state.md decision 3. Question 4 traces both.
8. Where state lives. Options: all mutable state in store records, with constructors re-called freely; React state for component and DOM state, and cells (store keys, or mutable-state.md's `keyedCells`) for state that several components share or that outlives a component. Held: the second. Question 5 argues both.
9. Who owns a mutation's request. Upstream: `useImperativeReference` disposes the previous request on the next call and on unmount (`react/useImperativeReference.ts:61-80`), and a disposed request does not normalize its response (`makeNetworkRequest.ts:235`). Options: that; the field that started it, until the field's cleanup; the request itself, until it settles. Held: until it settles. The first two drop the response of a mutation the server already applied (a second click, or the best friend changing while the mutation is in flight), which leaves the store stale.
10. Packages. Upstream: everything is in `libs/isograph-react/src/core`. Options: the store inside `@isograph/runtime`; a new `@isograph/store` (`libs/isograph-store`). Held: `@isograph/store`. `loadEntrypoint` knows nothing about time (construction.md), and the store changes values after construction. It depends on `@isograph/runtime`, `@isograph/puchi`, and `@isograph/cells` (`libs/isograph-cells`): mutable-state.md's `cells.ts` plus the demo's `chainDisposable` and `mapPromiseWrapper`, moved out of the demo because a library cannot import a demo.

## The demo on GraphQL

### The schema

```graphql
# from demos/construction/schema/schema.graphql
type Query { user: User }
type Mutation { set_avatar_url(user_id: ID!, url: String!): SetAvatarUrlPayload! }
type SetAvatarUrlPayload { user: User }
type User { id: ID!  avatarUrl: String!  bestFriend: User  friends: [User!]! }
```

### What the user writes

```tsx
// from demos/construction/src/HomePage.tsx. Against the REST demo: user, bestFriend, friends and avatarUrl come from
// the schema, and each linked selection is a PromiseWrapper of a cell, read in a component of its own.
import { readPromise } from '@isograph/runtime';
import { useCell } from '@isograph/cells';
import { Suspense } from 'react';

export const HomePage = iso(`
  field Query.HomePage {
    user { Avatar bestFriend { Avatar } friends { FriendAvatar } }
  }
`)(({ data }): ItemCleanupPair<Component<{}>> => {
  console.log('creating HomePage');
  return [
    () => (
      <main>
        <Suspense fallback={<p>Loading user...</p>}>
          <UserSection user={data.user} />
        </Suspense>
      </main>
    ),
    () => console.log('destroying HomePage'),
  ];
});

function UserSection({ user }: { readonly user: HomePage__param['data']['user'] }) {
  const value = useCell(readPromise(user));
  if (value === null) return null;
  return (
    <>
      <value.Avatar size={48} />
      <Suspense fallback={<p>Loading best friend...</p>}>
        <BestFriend bestFriend={value.bestFriend} />
      </Suspense>
      <Suspense fallback={<p>Loading friends...</p>}>
        <FriendList friends={value.friends} />
      </Suspense>
    </>
  );
}

function BestFriend({ bestFriend }: { readonly bestFriend: HomePage__user['bestFriend'] }) {
  const value = useCell(readPromise(bestFriend));
  return value === null ? null : <value.Avatar size={32} />;
}

function FriendList({ friends }: { readonly friends: HomePage__user['friends'] }) {
  return useCell(readPromise(friends)).map(({ key, value }) => (
    <Suspense key={key} fallback={<p>Loading friend...</p>}>
      <value.FriendAvatar size={32} />
    </Suspense>
  ));
}
```

```tsx
// from demos/construction/src/User.tsx. Avatar reads its URL at render; a write to the URL re-renders Avatar and does
// not re-call its constructor. image starts a load per URL and keeps showing the last loaded image while the next loads.
export const Avatar = iso(`
  field User.Avatar {
    avatarUrl
    setAvatarUrl
  }
`)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
  console.log('creating Avatar');
  return [
    ({ size }) => {
      const url = useCell(readPromise(data.avatarUrl));
      return <img src={url} width={size} onClick={() => data.setAvatarUrl(DEFAULT_AVATAR_URL)} />;
    },
    () => console.log('destroying Avatar'),
  ];
});

export const image = iso(`
  field User.image {
    avatarUrl
  }
`)(({ data }): ItemCleanupPair<PromiseWrapper<Cell<Result<string, unknown>>>> =>
  chainDisposable(data.avatarUrl, (url) => loadLatest(url, fetchImageDisposable)),
);

export const FriendAvatar = iso(`
  field User.FriendAvatar {
    image
  }
`)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
  console.log('creating FriendAvatar');
  return [
    ({ size }) => {
      const loaded = useCell(readPromise(data.image));
      if (loaded.kind === 'Err') throw loaded.error;
      return <img src={loaded.value} width={size} />;
    },
    () => console.log('destroying FriendAvatar'),
  ];
});

// The mutation is an entrypoint like any query. Its selection decides what the response writes. Its value is its
// request (`self` is the Mutation record handle), so the caller knows when the response is written.
export const SetAvatarUrl = iso(`
  field Mutation.SetAvatarUrl($userId: ID!, $url: String!) {
    set_avatar_url(user_id: $userId, url: $url) { user { avatarUrl } }
  }
`)(({ self }): ItemCleanupPair<PromiseWrapper<void>> => [self.request, () => {}]);

const loadSetAvatarUrl = iso(`entrypoint Mutation.SetAvatarUrl`);

// Each call's plan lives until its request settles, then cleans itself up (decision 9). The field owns nothing.
export const setAvatarUrl = iso(`
  field User.setAvatarUrl
`)(({ self }): ItemCleanupPair<(url: string) => void> => [
  (url) => {
    const [request, cleanup] = loadSetAvatarUrl(self.environment, { userId: self.link.id, url });
    request.promise.then(cleanup, cleanup);
  },
  () => {},
]);

const DEFAULT_AVATAR_URL = '/default-avatar.svg';
```

```tsx
// from demos/construction/src/App.tsx. Before: loadHomePage({}). After: the app creates one environment and passes it.
const environment = createIsographEnvironment(new Map(), networkFunction);

export function App() {
  const [HomePage, setHomePage] = useState<Component<{}> | null>(null);
  useEffect(() => {
    const [value, cleanup] = loadHomePage(environment, {});
    setHomePage(() => value);
    return cleanup;
  }, []);
  return (
    <>
      <Suspense fallback={null}>{HomePage == null ? null : <HomePage />}</Suspense>
      <Log />
    </>
  );
}
```

```ts
// from demos/construction/src/network.ts. The demo's fake server answers /graphql from its users table after a random
// delay, as fakeRequest does today.
export const networkFunction: IsographNetworkFunction = ({ text }, variables) =>
  fetch('/graphql', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ query: text, variables }),
  })
    .then((response) => response.json() as Promise<{ readonly data?: JsonObject | null; readonly errors?: unknown }>)
    .then((body) => (body.errors == null && body.data != null ? body.data : Promise.reject(new Error('GraphQL errors', { cause: body }))));
```

### What the compiler generates

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/entrypoint.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { loadEntrypoint, type Variables } from '@isograph/runtime';
import type { IsographEnvironment } from '@isograph/store';
import type { Component } from '../../../component';
import loadPlan from './load_plan';

export default (environment: IsographEnvironment, variables: Variables) =>
  loadEntrypoint(loadPlan, variables, environment) as ItemCleanupPair<Component<{}>>;
```

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/request.ts. The query text is printed by
// query-generation.md's rules; shown here without the aliases and `__typename` those rules add.
import { requestField } from '@isograph/store';
import normalizationAst from './normalization_ast';

export default requestField({
  text: 'query HomePage { user { id avatarUrl bestFriend { id avatarUrl } friends { id avatarUrl } } }',
  normalizationAst,
});
```

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/load_plan.ts
import { type LoadPlan, returnSelf } from '@isograph/runtime';
import { linkedField } from '@isograph/store';
import { HomePage } from '../../../HomePage';
import request from './request';
import userPlan from './user/load_plan';

const loadPlan: LoadPlan = [
  // 0. The root node: returns the environment the caller passed. No effect.
  { field: () => returnSelf, args: {}, parentRecord: null, selects: null },
  // 1. The request: sends the merged query and writes the response into the store. Its value is the Query record,
  //    as a record handle that knows this request.
  { field: () => request, args: {}, parentRecord: 0, selects: null },
  // 2. Query.user on node 1's record: user/load_plan.ts, once per User record the link points at.
  { field: () => linkedField({ selectableName: 'user', arguments: null }, userPlan), args: {}, parentRecord: 1, selects: null },
  // 3. Query.HomePage on node 1's record. `user` is node 2's value.
  { field: () => HomePage, args: {}, parentRecord: 1, selects: [{ alias: 'user', node: 2 }] },
];
export default loadPlan;
```

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/user/load_plan.ts. The selection set under
// `user`. Node 0's self is the user's record handle, which Query.user passes.
import { identity, type LoadPlan, returnSelf } from '@isograph/runtime';
import { linkedField, linkedListField, scalarField } from '@isograph/store';
import { Avatar, setAvatarUrl } from '../../../../User';
import bestFriendPlan from './bestFriend/load_plan';
import friendsPlan from './friends/load_plan';

const loadPlan: LoadPlan = [
  { field: () => returnSelf, args: {}, parentRecord: null, selects: null },
  // 1. User.avatarUrl: one key of node 0's record.
  { field: () => scalarField({ selectableName: 'avatarUrl', arguments: null }), args: {}, parentRecord: 0, selects: null },
  { field: () => setAvatarUrl, args: {}, parentRecord: 0, selects: null },
  { field: () => Avatar, args: {}, parentRecord: 0, selects: [{ alias: 'avatarUrl', node: 1 }, { alias: 'setAvatarUrl', node: 2 }] },
  { field: () => linkedField({ selectableName: 'bestFriend', arguments: null }, bestFriendPlan), args: {}, parentRecord: 0, selects: null },
  { field: () => linkedListField({ selectableName: 'friends', arguments: null }, friendsPlan), args: {}, parentRecord: 0, selects: null },
  // 6. The selection set `{ Avatar bestFriend friends }`: this plan's value.
  { field: () => identity, args: {}, parentRecord: 0, selects: [{ alias: 'Avatar', node: 3 }, { alias: 'bestFriend', node: 4 }, { alias: 'friends', node: 5 }] },
];
export default loadPlan;
```

`user/bestFriend/load_plan.ts` is nodes 0 to 3 of `user/load_plan.ts` and then `identity` selecting `{ Avatar: 3 }`. `user/friends/load_plan.ts` is `returnSelf`, `avatarUrl`, `image` (selects `{ avatarUrl: 1 }`), `FriendAvatar` (selects `{ image: 2 }`), and `identity` selecting `{ FriendAvatar: 3 }`. The mutation entrypoint `Mutation/SetAvatarUrl` has the same four files: `returnSelf`, its request (`Mutation:__ROOT`), `set_avatar_url` as a `linkedField` whose nested plan holds `user` as a `linkedField`, and `SetAvatarUrl`.

A linked node's `args` hold every variable its nested plan and its own `arguments` use; its field passes its `parameters` to the nested plan as that plan's variables. The compiler merges every selection under one linked selection of one record into one nested plan, as mutable-state.md decision 10 does for lists.

```ts
// generated by crates/typescript_artifacts: src/__isograph/Query/HomePage/param_type.ts
export type HomePage__param = {
  readonly data: { readonly user: PromiseWrapper<Cell<HomePage__user | null>> };
};
export type HomePage__user = {
  readonly Avatar: Component<{ size: number }>;
  readonly bestFriend: PromiseWrapper<Cell<{ readonly Avatar: Component<{ size: number }> } | null>>;
  readonly friends: PromiseWrapper<Cell<ReadonlyArray<Keyed<{ readonly FriendAvatar: Component<{ size: number }> }>>>>;
};
```

### The runtime change

```ts
// from libs/isograph-runtime/src/loadPlan.ts:74-77 and :90-93, before
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
): ItemCleanupPair<unknown> {
        self:
          node.parentRecord == null
            ? null
            : earlierValue(values, node.parentRecord, index),
```

```ts
// from libs/isograph-runtime/src/loadPlan.ts, after. The doc comment gains: `root` is node 0's `self`: the environment
// for a store entrypoint, the record handle for a nested plan, `null` for a REST plan.
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  root: unknown,
): ItemCleanupPair<unknown> {
        self:
          node.parentRecord == null
            ? root
            : earlierValue(values, node.parentRecord, index),

/** The field of a root node that does nothing: its value is the `root` the caller passed. */
export const returnSelf = ({ self }: { readonly self: unknown }): ItemCleanupPair<unknown> => [self, () => {}];
```

`FieldInput.self`'s comment becomes "`root` for the root node". The REST demo's two callers (`Query/HomePage/entrypoint.ts`, `friends.tsx`) pass `null`.

### `@isograph/store`

```ts
// from libs/isograph-store/src/environment.ts. network-and-subscriptions.md's IsographEnvironment without
// networkRequestCache (no request is shared by two holders) and subscriptions (Puchi delivers changes).
export type IsographEnvironment = {
  readonly store: Store;
  readonly networkFunction: IsographNetworkFunction;
  readonly retainedQueries: Set<RetainedQuery>;
};

/** Sends `operation` with `variables`. Resolves to the operation's data object, or rejects. */
export type IsographNetworkFunction = (operation: { readonly text: string }, variables: Variables) => Promise<JsonObject>;

export function createIsographEnvironment(store: Store, networkFunction: IsographNetworkFunction): IsographEnvironment;
```

```ts
// from libs/isograph-store/src/store.ts. pico-runtime.md's store with Puchi sources and without `derived`: in the
// construction model a client field's value is constructed, not stored.
export type Store = Map<EntityName, Map<RecordId, RecordContainer>>;
export type RecordContainer = {
  presence: RecordPresence;
  readonly sources: Map<StoreKey, Source<StoreValue | Missing>>;
};
```

`normalize`, `garbageCollect` and `RetainedQuery` are store.md's. `normalize` writes through pico-runtime.md's `writeValue` (no write when the value is unchanged, so a re-sent link or list wakes no reader) inside one Puchi `batch`.

```ts
// from libs/isograph-store/src/record.ts
/** The data backing a record of `TEntityName`: what every field on that record receives as `self`. */
export type RecordHandle<TEntityName extends EntityName> = {
  readonly environment: IsographEnvironment;
  readonly link: Link<TEntityName>;
  /** The request expected to write this record's selected keys. A nested plan's record inherits its parent's. */
  readonly request: PromiseWrapper<void>;
};

/** What a field on a record receives. */
export type RecordFieldInput = { readonly self: RecordHandle<EntityName>; readonly parameters: FieldParameters };

/** A selection of a schema field: its name and arguments, which `storeKey` turns into the store key. */
export type StoreSelection = { readonly selectableName: string; readonly arguments: Arguments | null };
```

```ts
// from libs/isograph-store/src/request.ts
type Liveness = 'Live' | 'Disposed';

/** What a generated request.ts passes to requestField. */
export type Operation = { readonly text: string; readonly normalizationAst: NormalizationAst };

/** The field of a request node, on the root node (`self` is the environment). */
export function requestField(operation: Operation) {
  return ({ self: environment, parameters }: { readonly self: IsographEnvironment; readonly parameters: FieldParameters }): ItemCleanupPair<RecordHandle<EntityName>> => {
    const retained: RetainedQuery = { ast: operation.normalizationAst, variables: parameters };
    environment.retainedQueries.add(retained);
    let liveness: Liveness = 'Live';
    const request = wrapPromise<void>(
      environment.networkFunction({ text: operation.text }, parameters).then((data) => {
        if (liveness === 'Live') batch(() => normalize(environment.store, operation.normalizationAst, data, parameters));
      }),
    );
    return [
      { environment, link: operation.normalizationAst.root, request },
      () => {
        liveness = 'Disposed';
        environment.retainedQueries.delete(retained);
        garbageCollect(environment.store, [...environment.retainedQueries]);
      },
    ];
  };
}
```

- The request retains its AST and variables from construction to cleanup, as upstream's (`makeNetworkRequest.ts:183-189`, `:325-337`), and collects on release without upstream's buffer of recently released queries (`garbageCollection.ts:39-53`), as store.md drops it.
- A response that arrives after the cleanup is not written, as upstream's (`makeNetworkRequest.ts:235`).
- `normalize` throwing on a malformed response rejects `request`. Puchi commits the writes made before the throw (i2's `libs/puchi/README.md`, `batch`), as pico-runtime.md open decision 2 holds.
- A `loadEntrypoint` cleanup runs in reverse node order, so every reader of the store is released before the request node collects.

```ts
// from libs/isograph-store/src/storeField.ts
/**
 * The value under `key` on `self`'s record. The wrapper resolves when the store holds a value under `key` (at once when
 * it already does) and rejects with `self.request`'s error when the request fails first. The cell then always holds a
 * value: `null` is a value, and a later delete of the key leaves the cell at its last value. The cleanup stops waiting
 * and releases the cell.
 */
export function storeField<T extends StoreValue>(self: RecordHandle<EntityName>, key: StoreKey): ItemCleanupPair<PromiseWrapper<Cell<T>>>;

/** A leaf schema field: `storeField` at the selection's store key. */
export function scalarField<T extends StoreValue>(selection: StoreSelection): (input: RecordFieldInput) => ItemCleanupPair<PromiseWrapper<Cell<T>>>;

/** A singular linked schema field: `plan` once per record the link points at, with that record as node 0's `self`.
 * A change of target cleans up the previous plan, then constructs the next. `null` while the link is `null`. */
export function linkedField<V>(selection: StoreSelection, plan: LoadPlan): (input: RecordFieldInput) => ItemCleanupPair<PromiseWrapper<Cell<V | null>>>;

/** A plural linked schema field: `plan` once per record in the list, kept while the record stays in the list, keyed
 * by `entityName:id`. A `null` item is `null` at its position. A record twice in the list has one plan, at both positions. */
export function linkedListField<V>(selection: StoreSelection, plan: LoadPlan): (input: RecordFieldInput) => ItemCleanupPair<PromiseWrapper<Cell<ReadonlyArray<Keyed<V> | null>>>>;
```

`T` is the type the compiler prints from the schema (`String!` is `string`, `User` is `Link<'User'> | null`). `storeField` casts the stored JSON to it; that is the guarantee `FieldFn`'s `never` parameter already relies on (`loadPlan.ts:48-55`).

```ts
// from libs/isograph-store/src/linkedField.ts
export function linkedField<V>(selection: StoreSelection, plan: LoadPlan) {
  return ({ self, parameters }: RecordFieldInput): ItemCleanupPair<PromiseWrapper<Cell<V | null>>> => {
    const [link, releaseLink] = storeField<Link<EntityName> | null>(self, storeKey(selection, parameters));
    const [value, cleanup] = chainDisposable(link, (target) => {
      const [items, cleanupItems] = keyedItemsBy(
        derived(() => {
          const current = target();
          return current === null ? [] : [current];
        }),
        linkKey,
        (current) => loadEntrypoint(plan, parameters, { ...self, link: current }) as ItemCleanupPair<V>,
      );
      const [first, release] = derivedDisposable(() => items()[0]?.value ?? null);
      return [wrapResolvedValue(first), () => { release(); cleanupItems(); }];
    });
    return [value, () => { cleanup(); releaseLink(); }];
  };
}

/** `entityName:id`. GraphQL names contain no `:`, so two links have one key only when they are equal. */
function linkKey(link: Link<EntityName>): string;
```

`storeKey(selection, parameters)` is store.md's `selectableName` followed by `argumentChunks(arguments, parameters)`.

### What this doc adds to the cell helpers

```ts
// from libs/isograph-cells/src/cells.ts
/** mutable-state.md's keyedItems over items that are not their own key. keyedItems(keys, construct) is
 * keyedItemsBy(keys, (key) => key, construct). */
export function keyedItemsBy<K, V>(
  items: Cell<ReadonlyArray<K>>,
  keyOf: (item: K) => string,
  construct: (item: K) => ItemCleanupPair<V>,
): ItemCleanupPair<Derived<ReadonlyArray<Keyed<V>>>>;

/**
 * `load(value)` for `input`'s value now, and again after each change of it, cleaning up the previous load first. The
 * wrapper resolves when the first load settles. The cell then holds the result of the latest load that settled, so a
 * change does not suspend a reader: it keeps the previous result until the next load settles.
 */
export function loadLatest<T, U>(
  input: Cell<T>,
  load: (value: T) => ItemCleanupPair<PromiseWrapper<U>>,
): ItemCleanupPair<PromiseWrapper<Cell<Result<U, unknown>>>>;
```

`keyedItemsBy`'s body is `keyedItems`'s with `nextKeys` a `Map` from `keyOf(item)` to the item, and `construct(item)` where `keyedItems` calls `construct(key)`. `loadLatest` subscribes to `input` and starts the next load in a microtask, because Puchi throws on a write inside a subscriber.

## First load, step by step

1. `useEffect` calls `loadHomePage(environment, {})`. In the same tick, `loadEntrypoint` constructs node 0 (`returnSelf`: the environment), node 1 (the request starts; `request` pending), node 2 (`linkedField` for `user`: the `user` key on `Query:__ROOT` is missing, so its wrapper is pending and nothing under it is constructed), node 3 (`HomePage`; logs "creating HomePage").
2. React renders `HomePage`. `UserSection` reads `readPromise(data.user)` and suspends: "Loading user...".
3. The response arrives. One `batch` writes `Query:__ROOT.user`, `User:u1` (`id`, `avatarUrl`, `bestFriend`, `friends`), and `User:u2` to `User:u5` (`id`, `avatarUrl`). After the batch, the subscriber `storeField` placed on `Query:__ROOT.user` resolves node 2's link wrapper.
4. In that promise callback, `chainDisposable` runs `linkedField`'s continuation. `keyedItemsBy` constructs `user/load_plan.ts` for `User:u1`: `avatarUrl` (already written, so its wrapper is resolved), `setAvatarUrl`, `Avatar` ("creating Avatar"), `bestFriend` (the link is written, so `bestFriend/load_plan.ts` for `User:u2` is constructed inside this same call: "creating Avatar"), `friends` (three nested plans for `u3`, `u4`, `u5`; each `image` starts its image load at once), and the selection set.
5. Node 2's wrapper resolves. React retries `UserSection`, which renders the user's Avatar, the best friend's Avatar, and three friend rows that suspend until their images load.

Every record arrives in one response, so the only waterfall left is image loads, which the REST demo also has.

## A mutation updates the best friend's avatarUrl

1. A click on the best friend's Avatar calls `data.setAvatarUrl(DEFAULT_AVATAR_URL)`, which calls `loadSetAvatarUrl(environment, { userId: 'u2', url })`. Its plan constructs `returnSelf`, the request (the mutation is sent), a pending `linkedField` for `set_avatar_url`, and `SetAvatarUrl`.
2. The response `{ set_avatar_url: { user: { id: 'u2', avatarUrl } } }` is written in one `batch`: `Mutation:__ROOT.set_avatar_url`, the payload record's `user`, and `User:u2.avatarUrl`. `normalize` writes no unchanged key.
3. After the batch, Pico brings every subscribed cell up to date and calls each subscriber once. The `useCell` subscription in the best friend's mounted Avatar component reads the new URL. React re-renders that one component.
4. When the request settles, `setAvatarUrl` cleans up the mutation's plan: any nested plan its linked fields constructed, then the request, which releases its retain and collects. `User:u2` stays, because HomePage's retained query reaches it.

No constructor of HomePage's plans runs again. HomePage, `UserSection`, the user's Avatar and the friend rows do not re-render. Had `u2` also been a friend, that row's `image` would start loading the new URL in a microtask, and its `FriendAvatar` would keep showing the old image until the load settles, then re-render.

## The five questions

### 1. Fetching and writing

The request is node 1 of the entrypoint's plan, on the root node, with `requestField` (above). Its only effect is the fetch and the write; its value is the Query record handle that the Query fields sit on. The store lives in the environment, one per app (decision 1), and reaches fields through node 0's `self` (decision 2). Records are keyed by entity name and id; the id is the response's `id`, a path-derived id for objects without one, or `__ROOT` for root operation records. Keys within a record are the selectable name plus its arguments with variables substituted (store.md, decision 3).

### 2. Reading

A schema field is `scalarField`, `linkedField` or `linkedListField` (above), all built on `storeField`. A component reads `useCell(readPromise(data.x))`.

- While the key has never been written, the wrapper is pending and `readPromise` suspends.
- When the record's request rejects before the key is written, `readPromise` throws the request's error, as upstream throws `NetworkError` (`read.ts:102-116`).
- A key that holds `null` holds data. A nullable leaf reads as `T | null`, and a nullable link reads as a nested plan's value or `null`.
- A record the store does not hold has no written key, so every read of it is pending. A key that its request completed without writing stays pending, as upstream suspends until the record changes (`read.ts:122`).
- After the first write, the cell always holds a value. A later write re-renders its readers and never suspends them.

### 3. How readers learn of a write

Each store key is a Puchi source. A schema field's cell is a derived cell over that source. Its readers are the `useCell` subscriptions of mounted components and the subscriptions of `keyedItemsBy` and `loadLatest` inside fields. A `batch` of writes calls each of them once, after every cell is current (decision 4). Nothing re-reads a plan. Upstream re-reads every subscribed fragment whose records overlap the write and compares the result (`subscribe.ts:63-109`).

### 4. Does a change destroy and re-call constructors?

`loadEntrypoint` never re-calls a constructor. Inside fields, two things re-run, each like `useEffect` with one dependency.

- A link or list whose target records change. `keyedItemsBy` cleans up the nested plan of each record that left, in reverse list order, each plan's nodes in reverse node order; then it constructs a nested plan for each record that arrived, in list order. A record that stays keeps its plan and its component values.
- An effect a field derives from a cell (`image` through `loadLatest`). It cleans up the previous load, then starts the next.

A scalar write re-renders the components that read the scalar and re-calls nothing. For three kinds of write on the demo's records:

- `User:u2.avatarUrl` changes: the best friend's Avatar re-renders (above).
- `User:u1.bestFriend` changes from `u2` to `u3`: in a microtask after the batch, `keyedItemsBy` cleans up `bestFriend/load_plan.ts` for `u2` (selection set, Avatar "destroying Avatar", `setAvatarUrl`, `avatarUrl`, `returnSelf`; a mutation started from `u2`'s Avatar keeps running, decision 9), then constructs it for `u3` ("creating Avatar"), then writes its items. `BestFriend` re-renders with the new Avatar function, so React unmounts the old element and mounts the new one, as upstream gives `u3` its own cached component. Until that render, the old Avatar stays mounted and reads `u2`, which the store still holds.
- `User:u1.friends` changes from `[u3, u4, u5]` to `[u5, u3, u6]`: the plan for `u4` is cleaned up, a plan for `u6` is constructed, and `u3` and `u5` keep theirs. `FriendList` re-renders; React keys rows by `entityName:id`, so the rows for `u3` and `u5` move and keep their state.

The alternative, re-calling every constructor whose data changed: a write to `u2.avatarUrl` re-calls the best friend's Avatar, which returns a new function, so the selection set of `bestFriend/load_plan.ts`, the `bestFriend` field, the selection set of `user/load_plan.ts`, the `user` field and `HomePage` are re-called in that order. `HomePage` returns a new function, so React unmounts and remounts the whole page, including every friend row.

### 5. Component state

Held: scalar writes do not re-call constructors, so component state survives data changes; a component's state resets when the record it was constructed for leaves (React's `key` rule, and upstream's per-record component cache). State that several components share or that must outlive one component lives in cells: store keys for record data, mutable-state.md's `keyedCells` for app state such as `hasBeenFriendedInSession`. Everything else stays in React.

The case for re-calling constructors on every change and keeping all mutable state in store records:

- One rule covers every change. A constructor sees current data, so no component needs a hook to read data, and no closure captures a stale value.
- State in the store survives any remount, route changes included. It is serializable for server rendering and persistence, inspectable in one place, and shareable by any component that reaches the record.
- A local draft initialized from server data resets when that data changes, which is often the wanted behavior. Upstream's `PetUpdater` holds its tagline input in `useState` and carries a TODO that it goes stale when the tagline changes (`demos/pet-demo/src/components/Pet/PetUpdater.tsx:23-26`).

Why that does not hold:

- Some state cannot live in a store: focus, caret and selection, IME composition, scroll position, an uncontrolled input's text, media playback, an iframe, a running CSS transition. A remount discards each of them. A text input whose value lives in the store loses focus on every keystroke: the keystroke writes the store, the write re-calls the input's constructor, and the new component function remounts the input. Moving more state into the store does not fix this. Restoring focus, caret and scroll after each remount would need every component to save and replay them on every write, and React already keeps that state for a component that is not remounted.
- A re-call propagates up the plan to the last node, because a component's new function is new data for every node that selects it. One write remounts the page (question 4). Every `useEffect` in the remounted tree runs its cleanup and runs again.
- The two behaviors are not symmetric. Under the held design, a component that wants a reset on change asks for it with `key={value}`. Under the alternative, a component that wants to keep its state across a change has no way to ask.

Keeping app state in cells is right independently of this question. Cells let two components share state and let state outlive a component. They do not make remounting free, because the state a remount loses belongs to the browser and React.

## Where this meets mutable-state.md

- Both docs construct once and derive in cells (its decision 3, this doc's decision 7), key nested plans by target (its decisions 9 and 11, this doc's decision 6), and keep pending outside cells (its decision 5, this doc's decision 5). The store is that doc's record table (its decision 6), replaced.
- This doc moves `cells.ts` into `@isograph/cells` and adds `keyedItemsBy` and `loadLatest` (decision 10). `keyedItems(keys, construct)` stays, defined as `keyedItemsBy(keys, (key) => key, construct)`.
- Its decisions 6 and 7 keep the record table and `keyedCells` at module scope because `FieldInput` has no environment. With this doc's decision 2, every record handle carries the environment, so `keyedCells` could live on the environment, one registry per server render, instead of one per module. That doc decides; at module scope, two server renders share session state.
- Its decision 7 rejects record-owned app state because the state would reset after navigating away and back. In a store build that state can also be a client-only key in the record's container (upstream's `@updatable`), collected with the record. This doc does not choose between the two.

## Changes

Each is one commit, in order.

1. `loadEntrypoint`'s `root` parameter and `returnSelf` (`libs/isograph-runtime`); the REST demo passes `null`.
2. `@isograph/cells`: mutable-state.md's `cells.ts`, `chainDisposable` and `mapPromiseWrapper` moved out of the demo, plus `keyedItemsBy` and `loadLatest`.
3. `@isograph/store`: the environment, the store with Puchi sources, store.md's `normalize` and `garbageCollect`.
4. `storeField`, `scalarField`, `linkedField`, `linkedListField`, `requestField`.
5. The compiler: `request.ts`, a nested load plan per linked selection, schema fields as `scalarField` and `linkedField` calls, and `param_type.ts` with `PromiseWrapper<Cell<..>>`.
6. A GraphQL build of `demos/construction` with a fake `/graphql` server and the `SetAvatarUrl` mutation.
