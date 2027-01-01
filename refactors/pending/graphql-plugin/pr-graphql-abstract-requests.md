# A request can start on a union or an interface

This PR lets a nested `fn` on a [union](./pr-graphql-unions.md) or an [interface](./pr-graphql-interfaces.md) fetch fields of its active object. The same request runs when a [linked client field](./pr-graphql-linked-requests.md) returns such a value. A GraphQL link already includes these fields in the query that fetched the link.

## A nested `fn` on an activity

In the [Pets schema](../../../demos/pets/schema.graphql), both implementations of `Activity` implement `Node`. The plugin supplies `enum Activity { CheckIn(CheckIn), VetVisit(VetVisit) }`. The page can defer the time and the details of one activity until the user opens it.

```ts
export const ActivityDetails = iso(`
  field Activity.ActivityDetails => {
    load: fn() => {
      time
      when CheckIn { location }
      when VetVisit { reason }
    }
  }
`)(({ data }) => data.load);
```

For Makayla's [visit](../../../demos/pets/server/data.ts#L360-L372), the generated step receives `{ kind: 'Activity.VetVisit', value: { id: 'vet-visit-1' } }` as `self`. It sends one query with `{ id: 'vet-visit-1' }`. A call on a check-in uses the same query with its own ID.

```graphql
query ($id: ID!) {
  node(id: $id) {
    __typename
    ... on CheckIn { CheckIn__id: id CheckIn__location: location CheckIn__time: time }
    ... on VetVisit { VetVisit__id: id VetVisit__reason: reason VetVisit__time: time }
  }
}
```

```ts
type Details = {
  readonly time: ReadonlyCell<Async<Result<DateTime>>>;
  readonly CheckIn: { readonly location: ReadonlyCell<Async<Result<string>>> } | null;
  readonly VetVisit: { readonly reason: ReadonlyCell<Async<Result<string>>> } | null;
};
```

The call returns `ItemCleanupPair<Details>`. The time and reason cells resolve to `'2025-10-06T14:30:00.000Z'` and `'Allergy test'` inside `Async.Ready` and `Result.Ok`. The `CheckIn` property is `null`.

## From the plan to the store

- [The request builder](../../../crates/graphql_plugin/src/request.rs) determines the abstract type from the interface field or the entity of a variant step. A union selection can consist entirely of `when` arms. A nested `fn` inside one arm already starts on the concrete payload. A nested `fn` around the arms starts on the enum.
- The lookup returns `Node`, which has no `time` field. For each possible object the lookup can return, the compiler merges [`Abstract.common`](./pr-graphql-interfaces.md#how-the-fields-share-a-record) with that object's own arm in a concrete fragment. It reuses the alias and merge rules of the interface. An interface can omit `id` in its declaration. Each concrete object supplies its own identity.
- The generated conversion from the qualified variant to `StoreLink`, here `Activity$link(self)`, gives the step the concrete type and store ID before dispatch. For a server ID the step uses the ID as `$id`. If the active member needs no fields, there is no lookup just for `id` or `__typename`. [Fields of `Root`](./pr-graphql-combined-requests.md) still share the operation or form the whole query.
- If the active member has [query identity](./pr-graphql-object-identity.md), the plugin selects the interface fields and that member's fields directly on the schema query type. The writer and both readers use the same query key. This also fetches interface fields when the query object cannot be found with `node`. The choice for a query type with its own ID belongs to the identity PR.
- As [upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/cache.ts#L345-L365) does, the writer uses `__typename` to follow only the matching fragment. Failure and retry use the known concrete identity because a failed request may have no response object. The same cells serve the interface and its concrete variant. The [union failure rule](./pr-graphql-unions.md#from-the-response-to-a-variant) applies to an unknown type.

## Q123 remains open

[Q122](../graphql-plugin-status.md#q122-what-happens-if-no-request-can-find-the-object) decides whether an object that cannot be fetched causes a compile error or waits for another request. Only the error option raises [Q123](../graphql-plugin-status.md#q123-is-a-nested-fn-on-an-interface-an-error-if-one-possible-type-does-not-implement-node). Suppose one possible type cannot be fetched and only another has a selected `when` arm.

- Rejecting the whole selection rules out the call even if the active object needs nothing. The author can put the nested `fn` inside the fetchable arm.
- Rejecting only selections that need fields on the object the server cannot fetch allows that call. An interface field applies to every implementation.
- Allowing the call even with such selections can leave those cells pending indefinitely.

## Checks and Pets

The [Pets app test](../../../demos/pets/test/app.test.ts) opens one search result. A nested `fn` on `SearchResult` selects a component with `when Pet { age }` and `when Clinic { name }`. The call returns the component and its cleanup to [`ShowMore`](../../../demos/pets/src/ShowMore.tsx). Opening the clinic requests its name once and displays The Brave Patient.

The [fixture suite](../../../crates/isograph_cli/tests/fixtures/compile) exercises the activity example and a linked client field returning `SearchResult` with only a `when Pet` arm. A pet loads its fields and a clinic sends no request. A query object implementing an interface must resolve the shared field, and a mixed set of implementations must follow the owner's decision on Q123. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#nested-fn) describes where the call starts.
