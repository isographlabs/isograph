# The get-or-create store

Steps 1 to 3 are open as [#1776](https://github.com/isographlabs/isograph/pull/1776), [#1777](https://github.com/isographlabs/isograph/pull/1777) and [#1778](https://github.com/isographlabs/isograph/pull/1778). Steps 4 and 5 are not built.

Open president 26, go to 27 and back to 26: page 26 is there at once and sends no request. The first version keeps everything it constructs. Nothing changes and nothing is destroyed.

## The idea

- The plan has the same steps as today. It does not know about a store.
- The store is an argument of the call that starts a plan. No module holds a store, and no setting exists.
- Each time the code that runs the plan is about to call a resolver, it asks the store: here is what I am about to construct, and here is a function that constructs it. The store decides whether to call that function.
- The author can write the store. Isograph ships one, which keeps the first result.

## What the author writes

```ts
// from demos/presidents/src/store.ts, new
import { createGetOrCreateStore } from '@isograph/runtime';

export const store = createGetOrCreateStore();
```

```ts
// from demos/presidents/src/application/App.tsx, before
return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(route.number);

// after
return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(store, route.number);
```

A project without a store passes `null`. A `fn` inside a field, such as `loadFacts`, is called as today, because it already belongs to the store of its page.

A store of one's own is one function:

```ts
const store = createStore((key, construct) => {
  console.log(key);
  return construct();
});
```

## What the runtime gets

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
export type Store = {
  readonly execute: (
    plan: ExecutionPlan,
    variables: Variables,
    record: unknown,
  ) => ItemCleanupPair<unknown>;
};

export function executeLoadable(
  store: Store | null,
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  return store == null
    ? execute(plan, variables, record)
    : store.execute(plan, variables, record);
}
```

`execute` is the `executeLoadable` of today, unchanged. The store brings the code that asks it, so a bundler removes that code from a project without a store.

```ts
// from libs/isograph-runtime/src/store.ts, new
export function createStore(construct: Construct): Store;

/** Decides whether to call `construct`, and when its cleanup runs. */
export type Construct = <T>(
  key: ConstructionKey,
  construct: () => ItemCleanupPair<T>,
) => ItemCleanupPair<T>;

export type ConstructionKey = FieldKey | SelectedKey;

/** One call of the resolver `field`. */
export type FieldKey = {
  readonly kind: 'Field';
  readonly record: RecordKey;
  readonly field: Function;
  readonly parameters: ReadonlyArray<unknown>;
};

/** What `plan` constructs on the records that `field` points to. */
export type SelectedKey = {
  readonly kind: 'Selected';
  readonly field: FieldKey;
  readonly plan: (() => NestedPlan) | null;
  readonly variables: ReadonlyArray<unknown>;
};

export type RecordKey =
  | { readonly kind: 'Root' }
  /** Added by step 4. */
  | {
      readonly kind: 'Identified';
      readonly type: string;
      readonly id: ReadonlyArray<unknown>;
    }
  /** A record without `@id`, found from the field that returned it. */
  | {
      readonly kind: 'FromField';
      readonly field: FieldKey;
      readonly record: unknown;
    }
  /** The payload of an enum, when it has no `@id`. */
  | {
      readonly kind: 'Payload';
      readonly of: RecordKey;
      readonly variant: string;
    };
```

`FieldKey` identifies a field by its function, because two plans that use `Term.Card` hold the same function. This is wrong when two fields share one function:

```ts
const readData = ({ data }) => data;
export const A = iso(`field Root.A { x }`)(readData);
export const B = iso(`field Root.B { y }`)(readData);
```

After `A` is loaded, loading `B` returns `{ x }`. See the open question at the end.

The store is asked twice for a field with `to`: for the call of the resolver, which sends the request, and for the call of `mergedSelectionSet`, which constructs what is selected below it. If the store were asked only for the first one, closing a page before its response arrives would cancel the construction that the kept page waits for.

The store that Isograph ships:

```ts
// from libs/isograph-runtime/src/getOrCreateStore.ts, new
/**
 * Keeps the first result for each key and never runs a cleanup. Arguments that
 * are arrays or plain objects are compared by content. Every other argument and
 * every record is compared by identity.
 */
export function createGetOrCreateStore(): Store;

type Entry = {
  readonly children: Map<unknown, Entry>;
  constructed: { readonly item: unknown } | null;
};
```

The entries form a tree, and the parts of a key lead from the root to its entry. A `WeakMap` holds the entry of each key object, so that a deep record is not searched from the root for each of its fields.

## What the compiler writes

The function of a top-level `fn` gets the parameter:

```ts
// generated by crates/typescript_artifacts/src/loadable.rs, after
export default (
  store: Store | null,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  executeLoadable(store, executionPlan(), parameters, null) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

The plan of a record whose type has `@id` states the ID. This is the only new fact, and the runtime cannot find it by itself: president 27 arrives as two objects, once as the successor of 26 and once as the page.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, after
export default (): NestedPlan => (recordPlan ??= {
  id: { type: 'Term', members: ['number'] },
  steps: [
```

Two steps are not fields and must not reach the store. Before step 1 they were written as `ConstructOpaqueField` with `returnData`, and as `ConstructField` with `selectVariant('Option.Some')`. Step 1 makes them the steps `SelectionSet` and `SelectVariant`. Without the first change, `fn(ids) => { terms(ids) { Card } }` would return the terms of the first call for every list of IDs, because `returnData` receives no arguments.

The parser, the checks, the Babel plugin and the SWC plugin do not change.

## What a project without a store pays

- Time: nothing measurable. In #1778, constructing 200 rows with a component each takes 92.4 µs, and 91.5 µs before the three PRs. There is one `if` for each call of a top-level `fn`.
- Size: the runtime functions that generated code imports grow from 947 to 970 bytes gzipped.
- Text: `null` as the first argument of each top-level `fn`, and the line `id` in plans of types with `@id`.

With a store, constructing the same 200 rows for the first time took 0.80 ms, measured before the `WeakMap` was added. When they are in the store, it takes 3 µs.

## What the demo does with it

The results are from Chromium. The first one was repeated with #1778. The second one needs step 4 and comes from a prototype.

- 26, 27, back to 26: the way back sends 0 requests, constructs 0 fields, and is complete in the first frame. Without a store it sends 3 requests and constructs 41 fields.
- Page 27 constructs 25 fields and not 41, because it uses the card and the president that page 26 constructed. It still sends its 3 requests, because `term(27)` is another field than `neighbor(26, Successor)`.
- Leaving a page before its responses arrive does not cancel them. The page is complete on return.
- Loading the timeline again sends 0 requests, and favorites with other IDs are fetched and shown correctly.

These things break, and all of them follow from "keep everything":

- "Try again" after a failed request does nothing, because the failure is kept. Any second call of a `fn` with the same arguments returns the first result.
- The title of the browser tab is wrong after going back. `TabTitle` sets it when it is constructed, and it is not constructed again.
- The zoom level of a portrait stays as it was, although the description of `President.zoom` says that it resets.
- Memory grows until the tab closes.

Step 5 has to deal with the title and the zoom level.

## Open question

May each field step of a plan contain the name of the field, such as `Root.A`? `FieldKey` would then hold that name in place of the function. I recommend this. The alternative is a rule that a function belongs to only one field, and nothing enforces such a rule. The cost is one string for each field step, also in a project without a store.

## The pull requests

1. `SelectionSet` and `SelectVariant` are steps of their own. Behavior-preserving, useful without a store.
2. The `store` parameter. The demo passes `null`.
3. `createStore` and `createGetOrCreateStore`, with tests in the runtime.
4. The plans state the ID. Needs [#1763](https://github.com/isographlabs/isograph/pull/1763).
5. The demo uses the store.

## Not tested

A page on a server, which would create one store for each request, was not tried.
