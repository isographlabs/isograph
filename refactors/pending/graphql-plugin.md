# The GraphQL plugin

The GraphQL plugin gives Isograph the types and fields of a GraphQL schema and generates queries from the fields that components select. The [GraphQL reference](../../docs-website/docs/plugins/graphql-reference.md) describes the supported operations. The [plugin plan](./graphql-plugin-plan.md) covers the remaining work, including mutations.

## 1. The model

This part of the [Pets schema](../../demos/pets/schema.graphql) supplies the fields for one card.

```graphql
type Query {
  pet(id: ID!): Pet
}

interface Node { id: ID! }

type Pet implements Node {
  id: ID!
  name: String!
  age: Int!
  tagline: String!
}
```

### Structs and fields

The plugin provides the supported fields of the query type on `Root`. In Pets, a component on `Root` can select `pet`. The plugin also defines each object type of the schema as an iso entity. An object type with `id: ID!`, such as `Pet`, is a struct. An object type without it, such as `PetStats` or `Query`, is [an opaque type](../past/graphql-plugin/pr-graphql-object-identity.md). The [generated types](../../demos/pets/src/__isograph/types.ts) contain all of them.

The struct for `Pet` has only the member `id: String @id`. The response contains the other properties only when the query selects them, so the plugin defines each as a field. The function of a client field on `Pet` gets the ID as `self`. Two pets with the same ID would share their fields in the store.

### Types

The plugin maps `ID!` and `String!` to `String`, `Int!` and `Float!` to `Number`, and `Boolean!` to `Boolean`. Each nullable position adds an `Option` and each list adds an `Array`. For example, `[Float]` becomes `Option<Array<Option<Number>>>`.

A selection supplies every argument in schema order, including arguments with defaults. The `id` parameter of `Root.pet` has type `String`. The plugin writes a literal ID into the query. When a parameter supplies the ID at runtime, the plugin takes the variable type `ID!` from the schema because the iso type also represents GraphQL strings.

Each field returns a cell of the store. A stored value gives `Async.Ready` with `Result.Ok`, including `Option.None` for a nullable null. An absent field gives `Async.Pending`. These are the declared targets for the card and for a list of objects.

```text
Root.pet     Cell<Async<Result<Option<Pet>>>>
Pet.name     Cell<Async<Result<String>>>
Pet.age      Cell<Async<Result<Number>>>
Pet.tagline  Cell<Async<Result<String>>>

Pet.potentialBestFriends  Cell<Async<Result<Array<Pet>>>>
```

An [input object](../past/graphql-plugin/pr-graphql-input-objects.md) is a struct with all its members, and a [GraphQL enum](../past/graphql-plugin/pr-graphql-enum-arguments.md) is an enum without payloads. Arguments have these types. A [field whose type is an enum](./graphql-plugin/pr-graphql-enums.md) is not built yet. In the [proposed mappings](./graphql-plugin-plan.md), unions and interfaces have one variant per concrete object type, with that object as its payload. An interface also exposes its shared fields.

### Names

The plugin currently keeps schema identifiers unchanged. A type such as `Result` [conflicts with the built-in type](../../crates/isograph_cli/tests/fixtures/compile/graphql-type-with-the-name-of-a-built-in/compile.expected). A custom scalar called `Number` would also conflict with a built-in type. The plan leaves type namespaces for later.

An iso enum variant must start with an uppercase letter. An enum with a value such as `created_asc` does not exist in iso, and a field with such an argument cannot be selected. One proposal for `created_asc` is to expose `Created_asc` in iso. Any such mapping must distinguish values that would otherwise collide and preserve the original GraphQL value in requests and responses. [Q124](./graphql-plugin-status.md#questions-for-the-owner) is open.

### Errors of the schema

The [schema parser](../../crates/graphql_plugin/src/graphql_schema.rs) reports syntax errors. The plugin does not validate the schema as a whole. A selection of a field with an unsupported argument or result type gets an [error at the selection](../../docs-website/docs/plugins/graphql-reference.md#in-an-iso-literal).

### What the author writes

[PetCard](../../demos/pets/src/PetCard.tsx) uses `Cell* Result* Async*` to read the card when its fields have values. Its generated type includes `Result.Err`. An author-defined field can return that variant, while a failed GraphQL request leaves an absent field pending.

```tsx
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard => Cell* Result* Async* {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { id, name, age, tagline } = readAsync(card.value);
    return (
      <a className="card" href={`#/pets/${id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>Age: {age}</small>
      </a>
    );
  };
});
```

The [generated parameter type](../../demos/pets/src/__isograph/entities/Pet/fields/PetCard/param_type.ts) gives the component one `ReadonlyCell`. `readAsync` suspends the card until the value is `Async.Ready`, and the page has a `Suspense` around the card. The card then reads `age` as a number and `id`, `name` and `tagline` as strings.

## 2. The architecture

The [plugin](../../crates/graphql_plugin/src/lib.rs) implements [`Plugin`](../../docs-website/docs/plugins/plugin-api.md). The compiler asks for one entity or field by name. The plugin supplies the definition and the files it needs, including a separate TypeScript file for each field. The compiler checks selections on these definitions the same way it checks selections on definitions from iso literals.

The [request generator](../../crates/graphql_plugin/src/request.rs) reads the execution plan and supplies the query text, variable conversions and the instructions for writing the response to the store. The plugin adds a step to the plan that sends the request. The core and runtime have no GraphQL operations.

### Requests

[PetsApp](../../demos/pets/src/PetsApp.tsx) passes `graphqlStore` and `graphqlFetch` to the top-level `fn` for [PetPage](../../demos/pets/src/PetPage.tsx). The [generated query](../../demos/pets/src/__isograph/plugins/graphql/requests/Query_1a821cf69f2f05bd.ts) includes the fields selected by the card.

```graphql
query ($v0: ID!) {
  pet__v0: pet(id: $v0) { id age name tagline }
}
```

For Makayla, `$v0` is `"pet-1"`. The [request step](../../crates/graphql_plugin/src/fetch.ts) writes her name to the [store](../../crates/graphql_plugin/src/store.ts) under `["Pet", "pet-1", "name", {}]`. The [generated reader for `Pet.name`](../../demos/pets/src/__isograph/plugins/graphql/entities/Pet/fields/name.ts) uses the same key on the home page and the pet page.

[Show more](../../demos/pets/src/ShowMore.tsx) calls the nested `fn` for [PetDetails](../../demos/pets/src/PetDetails.tsx). Its [query](../../demos/pets/src/__isograph/plugins/graphql/requests/Pet_10cb59ffa563ea75.ts) asks for fields such as `favoritePhrase` and `potentialBestFriends` through `node(id: $id)`. This lookup requires the object to implement `Node` and the query type to provide [a compatible `node` field](../../docs-website/docs/plugins/graphql-reference.md#nested-fn).

## 3. Pull requests

The [plugin plan](./graphql-plugin-plan.md) gives the dependencies between changes to the compiler, the plugin and Pets. The [status report](./graphql-plugin-status.md) reviews the existing PRs.

## Open questions

The [questions for the owner](./graphql-plugin-status.md#questions-for-the-owner) cover custom scalar declarations, requests for objects that the plugin cannot fetch by ID and enum values that are invalid in iso.
