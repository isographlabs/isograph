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

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/libs/isograph-react/src/core/cache.ts#L510-L519) sorts object keys at run time. Here [literal members](../../../crates/iso_value_check/src/argument_value.rs#L24-L27) already have name order. [The writer](../../../crates/graphql_plugin/src/fetch.ts) and [reader](../../../crates/graphql_plugin/src/cellOf.ts) use the original iso argument for the cell and [path](./pr-graphql-object-identity.md#how-the-request-identifies-each-object). TypeScript callers can supply members in any order. For input objects both paths build the iso value for the key in the same generated member order, recursively through lists and options. This keeps the tags and the omitted members in the key. The converter that produces the variables alone would leave two cells for equivalent filters.

## Pets and verification

The first PR with both input objects and [objects without IDs](./pr-graphql-object-identity.md) adds the filtered count to [HomePage](../../../demos/pets/src/HomePage.tsx) in its existing query. Reading `totalCount` needs no traversal of `PetConnection.edges`. The [app test](../../../demos/pets/test/app.test.ts) checks the count and one request. The [GraphQL reference](../../../docs-website/docs/plugins/graphql-reference.md#arguments) shows the struct and the resulting variables.

A compile and run fixture uses a scalar result and a recursive filter extended with `or: [PetFilter]`. The literal and a parameter with keys in a different order share a cell. The request includes a null list item and a nested filter whose omitted member gets its schema default. The [unsupported arguments case](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments) loses its three input object cases. A missing required key uses the ordinary struct diagnostic.
