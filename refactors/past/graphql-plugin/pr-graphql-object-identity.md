# GraphQL objects without an ID

This is built, as [PR 2575](https://github.com/isographlabs/isograph/pull/2575).

A literal can select fields of an object type without `id: ID!`, such as `PetStats`, `PageInfo` or a connection. The store identifies such an object by its path, which is the type and the ID of the parent, the field with its arguments, and the position in each list around the object.

## What a reader gets

In [Pets](../../../demos/pets/schema.graphql), `Pet.stats` has the type `PetStats`, and `PetStats.cuteness` has the type `Int!`. In iso, the type of `Pet.stats` is `Cell<Async<Result<Option<PetStats>>>>`.

```ts
iso(`
  fn(id: String) => Cell* Result* Async* pet(id) {
    when Some {
      match stats {
        None => {}
        Some => { cuteness }
      }
    }
  }
`);
```

A call of this top-level `fn` sends one query, which asks for the ID of the pet and for no ID under `stats`.

```graphql
query ($v0: ID!) { pet__v0: pet(id: $v0) { id stats { cuteness } } }
```

For the response `{ id: 'pet-1', stats: { cuteness: 50 } }`, the store contains these records, and the value of `stats` is `{ kind: 'Option.Some', value: { cuteness: 50 } }`.

```ts
const records = {
  Pet: {
    'pet-1': {
      id: 'pet-1',
      stats: { __typename: 'PetStats', __link: 'Pet:pet-1.stats' },
    },
  },
  PetStats: { 'Pet:pet-1.stats': { cuteness: 50 } },
};
```

In iso, `PetStats` is an opaque type. Without braces, the value of `stats` is the ID `Pet:pet-1.stats`, and its TypeScript type is `DataId`. A field that the project declares on `PetStats` receives this ID as `self`.

## How the store identifies an object

[object_identity](../../../crates/graphql_plugin/src/graphql_schema.rs) returns the identity of an object type of the schema.

```rust
enum Identity { Id, Path, Query }

#[memo]
fn object_identity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<Identity>;
```

- `Id` is the identity of a type with the field `id: ID!`, also if it is the query type. The type is a struct with the member `id`, and the plugin adds `id` to each selection in the query. A field `id` of another type, such as `id: ID` or `id: String!`, is an ordinary field and does not identify the object.
- `Path` is the identity of each other object type. The position in a list starts at 0 and counts the items that are null. The second item in the first list of `walkLists: [[Walk!]!]!` on `Root` has the ID `Query:__ROOT.walkLists.0.1`. Arguments are a part of the ID, as in `Pet:1.friends:first=2:after="2"`.
- `Query` is the identity of the query type without `id: ID!`. Its ID is `__ROOT`, so `pet(id) { query { version } }` and `version` read the same record. A query type that is called `Root` has no identity, because iso has a type with this name, and a literal cannot select a field that leads to it.

If a literal selects no field of an object with the identity `Path` or `Query`, the query asks for `__typename`, because GraphQL needs a selection.

If a list has another item at a position after the next response, this item gets the record of the earlier one. A field that the next query does not ask for keeps its earlier value.

## From the schema to the store

[linked_object](../../../crates/graphql_plugin/src/lib.rs) returns the identity together with the type, and the [request builder](../../../crates/graphql_plugin/src/request.rs) writes it into the generated link.

```rust
fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<(EntityName, Identity)>;

struct LinkedSelections {
    object: EntityName,
    identity: Identity,
    list_depth: usize,
    selections: Selections,
}
```

```ts
type Link = {
  readonly type: TypeName;
  readonly identity: 'Id' | 'Path' | 'Query';
  readonly listDepth: ListDepth;
  readonly selections: Selections;
};

function mapLinks(
  value: unknown,
  listDepth: ListDepth,
  writeObject: (
    object: ResponseObject,
    indexes: ReadonlyArray<number>,
  ) => StoreLink | undefined,
  indexes?: ReadonlyArray<number>,
): DataTypeValueLinked;
```

[mapLinks](../../../crates/graphql_plugin/src/graphqlLinkValues.ts) follows the [list depth](./pr-graphql-list-depth.md) and passes the positions of each object. [normalizeGraphQLResponse](../../../crates/graphql_plugin/src/normalizeGraphQLResponse.ts) makes the ID from the identity, as [upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/cache.ts#L575-L617) does for a path.

## A nested `fn`

The server cannot find an object by its path. A nested `fn` on such an object, as in `stats { load: fn() => cuteness }`, sends no query for the fields of the object, and they stay `Async.Pending`. A nested `fn` on the pet, as in `load: fn() => Cell* Result* Async* stats { when Some { cuteness } }`, sends a query with `node(id: $id)`.

A nested `fn` on an object with the identity `Query`, such as `query { load: fn() => count }`, sends `{ count }`, like a nested `fn` on `Root`.

## Names

Every object type of the schema is a type in iso, also if no literal selects it. The existing errors for names therefore apply to each one. For a project with its own `struct PageInfo` and a schema with `type PageInfo`, the error is ``Entity `PageInfo` is defined more than once. The earlier definition is in the plugin `graphql`.``

## Verification

- [PetDetails](../../../demos/pets/src/PetDetails.tsx) shows the cuteness of the pet, and the [app test](../../../demos/pets/test/app.test.ts) checks the value and the query.
- [graphql-connection](../../../crates/isograph_cli/tests/fixtures/compile/graphql-connection) has a connection with its `pageInfo` for two pets and for different arguments.
- [graphql-types-with-another-id](../../../crates/isograph_cli/tests/fixtures/compile/graphql-types-with-another-id) has types without `id` and with an `id` of another type.
- [graphql-lists-of-objects](../../../crates/isograph_cli/tests/fixtures/compile/graphql-lists-of-objects) has a list with a null and a list of lists.
- [graphql-objects-without-braces](../../../crates/isograph_cli/tests/fixtures/compile/graphql-objects-without-braces) has an object without a selected field.
- [graphql-query-type-with-another-name](../../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-with-another-name) has a link to the query type.
