# The get-or-create store

This design is under discussion again, because the normalized store has to have the same interface. Prototypes of steps 1 to 4 exist as closed PRs: [#1776](https://github.com/isographlabs/isograph/pull/1776), [#1777](https://github.com/isographlabs/isograph/pull/1777), [#1779](https://github.com/isographlabs/isograph/pull/1779) and [#1778](https://github.com/isographlabs/isograph/pull/1778).

Open president 26, go to 27 and back to 26: page 26 is there at once and sends no request. The first version keeps everything it constructs. Nothing changes and nothing is destroyed.

## The idea

- The plan does not know about a store.
- The call that starts a plan receives an environment, which holds the store. For now it holds nothing else. No module of the runtime holds a store, and no setting exists.
- Every project has a store. One that keeps nothing is `createNoopStore()`. The generated files are the same for every store.
- Each time the code that runs the plan is about to call a resolver, it asks the store: here is what I am about to construct, and here is a function that constructs it. The store decides whether to call that function.
- The author can write the store. Isograph also ships one that keeps the first result.

## What the author writes

```ts
// from demos/presidents/src/environment.ts
import { createGetOrCreateStore, type Environment } from '@isograph/runtime';

export const environment: Environment = { store: createGetOrCreateStore() };
```

```ts
// from demos/presidents/src/application/App.tsx, before
return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(route.number);

// after
return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(environment, route.number);
```

A `fn` inside a field, such as `loadFacts`, is called as today, because it already belongs to the store of its page.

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
/** The first argument of a top-level `fn`. */
export type Environment = { readonly store: Store };

export type Store = {
  readonly execute: (
    plan: ExecutionPlan,
    variables: Variables,
    record: unknown,
  ) => ItemCleanupPair<unknown>;
};

export function createNoopStore(): Store {
  return { execute };
}
```

`execute` is the function that ran every plan before. The no-op store is therefore called once for each call of a top-level `fn`, and not once for each field. The other stores are in files of their own, so a bundler leaves out the code of the stores that a project does not use.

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
  /** Such as `Root.A`. */
  readonly name: string;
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
  /** Added by step 5. */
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

The plan contains the name of each field, because two fields can share one function:

```ts
const readData = ({ data }) => data;
export const A = iso(`field Root.A { x }`)(readData);
export const B = iso(`field Root.B { y }`)(readData);
```

The function is also in the key. A hot reload replaces it, and the store then does not return the result of the old function.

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
  environment: Environment,
  ...parameters: readonly [termNumber: TermNumber]
) =>
  environment.store.execute(executionPlan(), parameters, null) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

Each step that calls the function of a field contains the name of the field:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, after
{ kind: 'ConstructOpaqueField', name: 'Term.Card', field: Term__Card__resolver, ... },
```

The plan of a record whose type has `@id` states the ID. The runtime cannot find it by itself: president 27 arrives as two objects, once as the successor of 26 and once as the page.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, after
export default (): NestedPlan => (recordPlan ??= {
  id: { type: 'Term', members: ['number'] },
  steps: [
```

Two steps are not fields and must not reach the store. Before step 1 they were written as `ConstructOpaqueField` with `returnData`, and as `ConstructField` with `selectVariant('Option.Some')`. Step 1 makes them the steps `SelectionSet` and `SelectVariant`. Without the first change, `fn(ids) => { terms(ids) { Card } }` would return the terms of the first call for every list of IDs, because `returnData` receives no arguments.

The parser, the checks, the Babel plugin and the SWC plugin do not change.

## What a project with the no-op store pays

- Time: nothing measurable. Constructing 200 rows with a component each takes 91.5 µs, and 90.9 µs before the PRs.
- Size: the runtime functions of a project shrink from 933 to 927 bytes gzipped. The names of the fields add 284 bytes gzipped to the 62 kB of the demo.
- Text: the argument `environment` of each top-level `fn`.

With the get-or-create store, constructing the same 200 rows for the first time took 0.80 ms, measured before the `WeakMap` was added. When they are in the store, it takes 3 µs.

## What the demo does with it

The results are from Chromium. The first one was repeated with #1778. The second one needs step 5 and comes from a prototype.

- 26, 27, back to 26: the way back sends 0 requests, constructs 0 fields, and is complete in the first frame. With the no-op store it sends 3 requests and constructs 41 fields.
- Page 27 constructs 25 fields and not 41, because it uses the card and the president that page 26 constructed. It still sends its 3 requests, because `term(27)` is another field than `neighbor(26, Successor)`.
- Leaving a page before its responses arrive does not cancel them. The page is complete on return.
- Loading the timeline again sends 0 requests, and favorites with other IDs are fetched and shown correctly.

These things break, and all of them follow from "keep everything":

- "Try again" after a failed request does nothing, because the failure is kept. Any second call of a `fn` with the same arguments returns the first result.
- The title of the browser tab is wrong after going back. `TabTitle` sets it when it is constructed, and it is not constructed again.
- The zoom level of a portrait stays as it was, although the description of `President.zoom` says that it resets.
- Memory grows until the tab closes.

Step 6 has to deal with the title and the zoom level.

## The pull requests

1. `SelectionSet` and `SelectVariant` are steps of their own. Behavior-preserving, useful without a store.
2. The `environment` parameter and `createNoopStore`, which the demo uses.
3. Each field step of a plan contains the name of its field.
4. `createStore` and `createGetOrCreateStore`, with tests in the runtime.
5. The plans state the ID. Needs [#1763](https://github.com/isographlabs/isograph/pull/1763).
6. The demo uses the get-or-create store.

## Not tested

A page on a server, which would create one store for each request, was not tried.
