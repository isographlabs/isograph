# A GraphQL input object becomes an iso struct

This PR lets an author pass an input object as a literal or a parameter. It builds on [omission](./pr-graphql-argument-omission.md) and [enums](./pr-graphql-enums.md). An input that contains a [custom scalar](./pr-graphql-scalars.md) also needs that scalar's declaration policy under Q120 and Q121. The [Pets filter](../../../demos/pets/schema.graphql) uses no custom scalar.

```iso
struct PetFilter {
  hasBestFriend: Option<Boolean>
  minimumAge: Number
  species: Option<Array<Species>>
}
```

```ts
const load = iso(`
  fn() => Cell* Async* Result* {
    pets(
      Option.Some(PetFilter {
        species: Option.Some([Species.DOG])
        minimumAge: 8
        hasBestFriend: Option.None
      })
      PetOrder.NAME
      10
      Option.None
    ) { totalCount }
  }
`);
```

The caller passes `Option<PetFilter>`, `PetOrder`, `Number` and `Option<String>` in that order. Every member is present in iso. The default on `minimumAge: Int! = 0` leaves its type non-null. The request declares `$v0: PetFilter, $v1: PetOrder!, $v2: Int!, $v3: String` and sends these variables.

```json
{ "v0": { "minimumAge": 8, "species": ["DOG"] }, "v1": "NAME", "v2": 10 }
```

The [server](../../../demos/pets/server/schema.ts#L79-L85) counts Makayla and Rezor. The field has type `Cell<Async<Result<PetConnection>>>`. The reader's cell contains `{ pets: { totalCount: 2 } }` inside `Async.Ready` and `Result.Ok`.

## Schema and generated files

[The plugin](../../../crates/graphql_plugin/src/lib.rs) adds `TypeKind::InputObject` to the lookup for one schema type. The definition and `extend input` supply all the keys. A key called `id` is an ordinary member. The plugin returns `EntityBody::Struct(Struct { id: None, members })` with no type parameters, the input description and each member's description. The plugin lists the input in `entity_names` and returns the declaration location from `entity_location`. Core supplies the member selections. The plugin adds no GraphQL output field for a member.

The [schema reader](../../../crates/graphql_plugin/src/graphql_schema.rs) can iterate the keys for a complete definition. A lookup for one member uses the input and the key, including when the editor asks for its location.

```rust
#[memo]
fn input_member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    input: EntityName,
    key: ValueKeyName,
) -> Option<GraphQLType>;
```

The plugin maps each member type as it maps a field argument. A reference to another input object requires only its name and kind. A member may lead back to its own type through a nullable member or a list. Defining an entity never recursively defines its referenced entities. If Q120 restricts publication to inputs with declared scalars, a separate walk of the schema needs a visited set for cycles and the [decision about type lookups](./pr-graphql-scalars.md#decisions-before-implementation).

The files of the entity include one converter in `entities/PetFilter/input.ts`. The [request](../../../crates/graphql_plugin/src/request.rs) imports that converter for `inputOption(PetFilter$input)`. The generated function reads only declared keys, in name order. Here is its body with imports omitted.

```ts
export const PetFilter$input: ConvertInput = (value) => {
  const filter = value as PetFilter;
  const hasBestFriend = inputOption((item) => item)(filter.hasBestFriend);
  const species = inputOption(inputList(Species$input))(filter.species);
  return {
    ...(hasBestFriend === undefined ? {} : { hasBestFriend }),
    minimumAge: filter.minimumAge,
    ...(species === undefined ? {} : { species }),
  };
};
```

Each reference to a converter for another input occurs inside the function body, so mutually recursive imports are safe during module initialization. A self-reference calls the local function. For `or: [PetFilter]`, the expression is `inputOption(inputList(inputOption(PetFilter$input)))`. An absent member leaves out the key, a missing list item stays null, and a present empty object stays present.

[Upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L458-L497) uses stable JSON of resolved arguments for the field key. The plugin can provide member order from the schema. The reader and writer use the same converted values in that order, including nested inputs in lists. Omitting an optional member omits it from the converted object. TypeScript callers can supply members in any order.

## Pets and verification

The first PR with both input objects and [objects without IDs](../../past/graphql-plugin/pr-graphql-object-identity.md) adds the filtered count to [HomePage](../../../demos/pets/src/HomePage.tsx) in its existing query. Reading `totalCount` needs no traversal of `PetConnection.edges`. The [app test](../../../demos/pets/test/app.test.ts) checks the count and one request. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#arguments) shows the struct and the resulting variables.

A compile and run fixture uses a scalar result and a recursive filter extended with `or: [PetFilter]`. The literal and a parameter with keys in a different order share a cell. The request includes a null list item and a nested filter whose omitted member gets its schema default. The [unsupported arguments case](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments) loses its three input object cases. A missing required key uses the ordinary struct diagnostic.
