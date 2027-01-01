# A GraphQL interface has shared fields and a variant for each implementing object

This PR lets a page select a field on an interface beside fields of a particular implementation. It uses [union variants and fragments](./pr-graphql-unions.md). The Pets example also uses [custom scalars](./pr-graphql-scalars.md) for `DateTime`.

## What a page reads

The [Pets schema](../../../demos/pets/schema.graphql) gives `Activity` the fields `id`, `pet` and `time`. The plugin supplies these declarations.

```iso
enum Activity { CheckIn(CheckIn), VetVisit(VetVisit) }
field Pet.activities to Cell<Async<Result<Array<Activity>>>>
field Activity.id to Cell<Async<Result<String>>>
field Activity.pet to Cell<Async<Result<Pet>>>
field Activity.time to Cell<Async<Result<DateTime>>>
```

```ts
export const RecentActivity = iso(`
  field Pet.RecentActivity => Cell* Async* Result* {
    activities {
      id
      time
      when CheckIn { location }
      when VetVisit { reason }
    }
  }
`)(({ data }) => data);
```

The request that loads [the pet's details](../../../demos/pets/src/PetDetails.tsx) includes the whole selection. Here is the query for the activity alone.

```graphql
query ($id: ID!) {
  node(id: $id) {
    ... on Pet {
      id
      activities {
        __typename
        id
        time
        ... on CheckIn { CheckIn__location: location }
        ... on VetVisit { VetVisit__reason: reason }
      }
    }
  }
}
```

For [Makayla's yearly checkup](../../../demos/pets/server/data.ts#L369-L376), the reader gets this item inside the successful array.

```ts
const item = {
  id: 'vet-visit-2',
  time: '2026-03-14T14:30:00.000Z',
  CheckIn: null,
  VetVisit: { reason: 'Yearly checkup' },
};
```

## Which fields and variants exist

[The schema reader](../../../crates/graphql_plugin/src/graphql_schema.rs) adds `TypeKind::Interface`. A lookup of one field uses the interface definition and its extensions for its signature, descriptions and source location. The [plugin](../../../crates/graphql_plugin/src/lib.rs) publishes the interface and its fields like an object with one difference for `id`. An enum has no struct members, so `Node.id` and `Activity.id` are fields even when the concrete type has a member `id: String @id`.

`possible_types` now also returns the set of objects whose definition or extension lists the requested interface in `implements`. An interface with no implementations gives `Some` of the empty set and an enum with no variants. `Activity` implements `Node`. Both `CheckIn` and `VetVisit` explicitly implement both, so each appears once in each enum. No interface is a variant. The existing `is_node` check asks about one object, so it still needs only that object's membership.

The proposal follows explicit declarations. In a malformed schema where an object lists only `Activity`, the object would be absent from `Node`. The owner needs to settle whether to infer membership through undeclared ancestors for such schemas. The [Pets declarations](../../../demos/pets/schema.graphql) need no inference.

## How the fields share a cell

```rust
enum Target {
    Concrete(Concrete),
    Abstract(Abstract),
}

struct Abstract {
    common: Selections,
    fragments: BTreeMap<EntityName, Concrete>,
}
```

The [request builder](../../../crates/graphql_plugin/src/request.rs) places fields of the interface in `common` and fields under a `when` or a `match` in the corresponding fragment. A union has no common fields. The generated abstract link gets `readonly common: ReadonlyArray<Selection>`. The writer, the response check and the traversal for errors visit the common fields and the matching fragment on the same concrete object. The shared `id` supplies the response key for each implementation that uses it for identity. Otherwise the [object identity rule](./pr-graphql-object-identity.md) applies per implementation.

When a reader also selects `time` under `when VetVisit`, the query still asks for `time` once. The compiler compares arguments by name and value. Equal selections share a field. When two selections of a link have different children, the query needs all the children. For a field that needs a different selection per implementation, the builder merges the shared and specific selections in each applicable concrete fragment, using that implementation's return type. Only possible inner fragments remain. Different arguments keep separate response keys.

The function of a field on `Activity`, including a client field, receives the whole variant as `self`. A generated conversion for the interface maps its qualified tag and payload back to the concrete link. For `Activity.VetVisit` it takes `self.value.id`. For a type without an ID it takes the opaque payload itself. The query object uses its [configured identity](./pr-graphql-object-identity.md#how-the-request-identifies-each-object). Each interface field has its own generated file.

```ts
declare function Activity$link(self: Activity): StoreLink;
export function Activity$time({ self, parameters }: {
  readonly self: Activity;
  readonly parameters: { readonly graphqlStore: GraphQLStore };
}) {
  const link = Activity$link(self);
  return readField(link.__typename, 'time', (value) => value as DateTime)({
    self: link.__link,
    parameters,
  });
}
```

The generated function passes the concrete type and store ID to [readField](../../../crates/graphql_plugin/src/readField.ts). For a singleton query object the store ID is `null`. The compiler supplies the arguments to [cellOf](../../../crates/graphql_plugin/src/cellOf.ts) and the writer in the concrete declaration's order, even if the interface declares them in a different order. For the visit both readers use `["VetVisit", "vet-visit-2", "time", {}]`. Each applies the conversion of its own declared result type to the shared value.

## Decision before implementation

The `graphql-interfaces-of-interfaces` fixture in `refs/old-worktrees/graphql-stack-tests` has a concrete implementation that narrows an interface's result type. These declarations show the relevant fields.

```graphql
interface Named { friend: Named }
interface Actor implements Named { friend: Named }
type User implements Actor & Named { id: ID! friend: User! }
```

For a user, `Actor.friend` and `User.friend` read and write the same `friend` cell. If the concrete request writes only an ID, the interface reader lacks the type needed to select the `Named` variant. If the interface request writes a tagged link, the concrete reader expects the wrong value.

The proposal needs owner approval to change the stored value of every non-null concrete object link from an ID to the same [`StoreLink` as upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/IsographEnvironment.ts#L122-L125). This costs one object and a type reference per link, including list items. `mapLinks` and `itemsOf` then handle only `StoreLink` at non-null leaves. A concrete writer already knows the type from the schema. A concrete reader passes `__link` to the object conversion. The interface reader uses both properties, then applies its own nullable layers. The store keys, nulls, list order and values visible to the app stay the same.

## Checks and Pets

[PetDetails](../../../demos/pets/src/PetDetails.tsx) shows each activity's time and either the location or the reason. [The app test](../../../demos/pets/test/app.test.ts) checks both kinds in the same details request. The [unsupported types fixture](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types/src/page.ts) loses its three `Node` errors.

The [compile fixtures](../../../crates/isograph_cli/tests/fixtures/compile) cover extensions, an empty interface, a client field on the enum, a shared field without a `when`, a type without an ID and both write orders for the narrowed link above. A second response changing the concrete type must replace the active arm even with an equal ID. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md) describes shared fields and `self`. [Starting a new request on the interface itself](./pr-graphql-abstract-requests.md) is a separate change.
