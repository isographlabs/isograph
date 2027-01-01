# Only a top-level `fn` enters the GC release buffer

One call of a top-level `fn` retains its own GraphQL data and the data loaded by its nested `fn` calls. Closing a nested call stops its work. Only closing the entrypoint moves the whole tree into the release buffer.

## Pets

Opening Makayla’s profile runs the [entrypoint](../../../demos/pets/src/PetsApp.tsx). Clicking [Show more](../../../demos/pets/src/ShowMore.tsx) runs the nested `fn` [`loadDetails`](../../../demos/pets/src/PetPage.tsx). Both requests have their own status. The profile retains both sets of records.

- Closing the details ignores a late reply. Details already received stay reachable through the profile. Closing and reopening details ten times leaves the buffer unchanged.
- Leaving the profile closes any remaining children and buffers the profile once. Releasing ten more entrypoints evicts the profile and its children together. A second profile that still reaches Makayla keeps her record alive.
- Opening the same profile twice creates two entrypoint calls, even with identical arguments and the same store. A hover prefetch that navigation reuses is one call.

## How the request finds its parent

[The runtime](../../../libs/isograph-runtime/src/executionPlan.ts#L471-L505) already disposes nested calls with their parent. The [request step](../../../crates/graphql_plugin/src/fetch.ts) also needs the identity of that parent. A nested `fn` can start at `Root`, and an entrypoint can issue its first request inside a nested `fn`, so the query text and `self` cannot identify the parent.

The proposed runtime change passes the following value to a disposable step as a second argument. The first argument, execution plan, iso syntax and app calls stay unchanged.

```ts
type PlanCall = {
  readonly parent: PlanCall | null;
  readonly afterCleanup: Set<CleanupFn>;
};
```

The entrypoint creates one call with a null parent. Constructing fields on records, including list items, keeps that call. Invoking a nested `fn` creates a fresh child of the call that constructed the function. After the existing cleanup finishes, the runtime runs the registered callbacks once. The runtime has no knowledge of GraphQL.

## What the adapter retains

Each GraphQL store associates live calls with their request links and selections. The [adapter](../../../crates/graphql_plugin/src/retainGraphQLRequest.ts) creates the chain lazily on the first request. A call with no request of its own needs only a record for its child links. An entirely local entrypoint consumes no buffer entry.

```text
$Request/1  profile
  root     → Query/__ROOT  → pet(id: "pet-1")
  child:2  → $Request/2    → Query/__ROOT  → node(id: "pet-1"), viewer
```

For each child the adapter writes a distinct link on the parent and appends a `StoreSelection.Linked` for that key with depth zero and the child’s selections. The parent references the same selection list as descendants are added. Each request follows its own argument keys. No selection is shared across siblings merely because both requests start at the query root.

The adapter calls `retainQuery` only for the entrypoint. Each request keeps its own disposed flag. Cleanup removes the live call association but leaves the stored links and selections intact. Only the entrypoint’s final callback calls `unretainQuery` and collects on eviction. Buffered trees hold no runtime calls or cleanup closures. The cost is that a long-lived page retains every child it opened until the page leaves the buffer.

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/garbageCollection.ts#L36-L60) buffers each released retain. The [standalone store](../../../libs/isograph-store/src/garbageCollect.ts) keeps that rule, including the size limit, shared-record tracing and deferred collection when selections are unavailable or an optimistic layer exists. The adapter changes which calls create retains.

## Verification

The Pets fixture opens the profile, opens and closes details ten times, then closes the profile. It checks the exact buffer entries and the surviving records after eviction. A second fixture starts with a local entrypoint, calls a nested `fn` on `Root`, then a second nested `fn` on a record. Closing the entrypoint before the last reply must dispose both calls, ignore that reply and add one buffer entry. With a zero-sized buffer the same cleanup collects immediately.
