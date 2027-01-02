# GraphQL reference

This page is for coding agents, and for anyone who needs the exact behavior of the plugin `graphql`. If you have not used the plugin before, [the guide](./graphql.md) introduces it with an example.

The plugin defines the types and fields of a GraphQL schema in Isograph, and it adds a query to each `fn` that needs data from the server. The examples use the schema of [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets). A top-level `fn` is an `iso` literal that the app calls, which is also called an entrypoint. A nested `fn` is in a selection set.

## Config

The config turns the plugin on and tells it where the schema is. The compiler `isograph` contains the plugin, so the project needs no package for it.

```json title="isograph.config.json"
{
  "source_files": ["src/**/*.ts", "src/**/*.tsx"],
  "plugins": {
    "graphql": {
      "schema": "schema.graphql",
      "schema_extensions": ["schema-extension.graphql"]
    }
  }
}
```

- `schema` is a string and is required. It is the path of a file in the GraphQL schema language. The plugin does not read the JSON result of an introspection query.
- `schema_extensions` is a list of strings and is optional. The plugin reads these files like the schema, so they can contain `extend type` and new types.

Both paths are relative to the folder of the config. Any other key is an error. After a change of one of the files, the running compiler compiles again. [The config page](../isograph-config.md#plugins) has the rules for the files of all plugins.

## What the plugin reads from the schema

Only a part of a GraphQL schema exists in Isograph. These rules decide what a literal can select:

- The fields of the query type are fields on `Root`. The query type is `Query`, unless the schema contains a definition such as `schema { query: query_root }` or an extension such as `extend schema { query: query_root }`.
- An object type with the field `id: ID!` is a type in Isograph with the same name. Its ID is a member, and each other field is a field on the type.
- An object type without `id: ID!`, such as `PetStats`, is an opaque type in Isograph with the same name. All its fields are fields on the type, also a field `id` of another type, such as `id: ID`. [Objects without `id: ID!`](#objects-without-id-id) describes its value.
- `extend type` adds fields and interfaces to an object type. If the schema defines a field twice, the last definition counts, and the plugin reports no error.
- An enum is an enum in Isograph with the same name. Each value, also one from `extend enum`, is a variant without a payload. An enum with a value that does not start with an uppercase letter, such as `created_asc`, does not exist in Isograph.
- An input object is a struct in Isograph with the same name. Its fields, also those from `extend input`, are the members. An input object does not exist in Isograph if one of its members, or a member of an input object in it, has a type that an [argument](#the-compiler-reports-an-error) cannot have.
- The type of a field cannot be an enum or an input object. Only [arguments](#arguments) have these types.
- The description of a type, a field, an argument, an enum value or a member of an input object is its documentation in the editor. The description of a field is also a comment in the generated types.
- The plugin ignores directives such as `@deprecated`. It uses default values only to decide whether it can use the field [`node`](#nested-fn).
- The plugin does not validate the schema. It reports only syntax errors.

Names do not change. A type of the schema with the name of a type that Isograph has already, such as `Root`, `Option` or `Result`, is an error. The plugin also defines the types `GraphQLStore` and `GraphQLFetch`.

## Types

The type of a field in the schema decides how a literal selects the field and which TypeScript type its value has.

The type of each field in iso is `Cell<Async<Result<T>>>`, where `T` is the type from the lists below. The [cell](#reading-a-value) holds `Async.Pending` while the field is missing and `Async.Ready(Result.Ok(value))` when the store has the field. For example, `name: String!` is `field Pet.name to Cell<Async<Result<String>>>`.

### Scalars

A selection of a scalar has no braces.

- `String!` and `ID!` are `String` in iso and `string` in TypeScript.
- `Int!` and `Float!` are `Number` in iso and `number` in TypeScript.
- `Boolean!` is `Boolean` in iso and `boolean` in TypeScript.

A list is an `Array`, and a type without `!` is an `Option`:

- `[String!]!`, as in `nicknames`, is `Array<String>` in iso and `ReadonlyArray<string>` in TypeScript.
- `String`, as in `favoritePhrase`, is `Option<String>` in iso and `Option<string>` in TypeScript.
- `[Float]`, as in `weightHistory`, is `Option<Array<Option<Number>>>` in iso and `Option<ReadonlyArray<Option<number>>>` in TypeScript.

`Async`, `Result` and `Option` are exported from `__isograph/types`. Each has the keys `kind` and `value`. These are the types, without the part that makes them nominal:

```ts
type Async<T> =
  | { readonly kind: 'Async.Pending'; readonly value: InfalliblePromise<null> }
  | { readonly kind: 'Async.Ready'; readonly value: T };

type Result<T> =
  | { readonly kind: 'Result.Err'; readonly value: null }
  | { readonly kind: 'Result.Ok'; readonly value: T };

type Option<T> =
  | { readonly kind: 'Option.None'; readonly value: null }
  | { readonly kind: 'Option.Some'; readonly value: T };
```

`InfalliblePromise` is a type of `@isograph/runtime`. The promise resolves when the store gets the field, and it never rejects. After a failed request, the field is still missing and its promise still waits. After the cleanup of the page, the promise does not resolve.

### Objects

`T` is an object type. A list is an `Array` and a type without `!` is an `Option`, as for [scalars](#scalars).

- `T!`, as in `viewer: Person!`. The type in iso is `Cell<Async<Result<Person>>>`, and [`match`](../match.md) selects the fields of the object:

  ```text
  => Cell* {
    match viewer {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => { PersonCard }
      }
    }
  }
  ```

- `T`, as in `pet(id: ID!): Pet`. The type in iso is `Cell<Async<Result<Option<Pet>>>>`. The arm `Ok` has one more `match`: `Ok => match { None => {}, Some => { PetCard } }`.
- `[T!]!`, as in `potentialBestFriends: [Pet!]!`. The type in iso is `Cell<Async<Result<Array<Pet>>>>`. Braces select from each pet if [unwraps](../unwrapping.md) remove the types around the list. `Cell* Result* Async* potentialBestFriends { id, PetCard }` gives a cell of a `Result<Async<ReadonlyArray<{ id, PetCard }>>>`. An empty list gives an empty array.
- `[T]!`, as in `petsById(ids: [ID!]!): [Pet]!`. The type in iso is `Cell<Async<Result<Array<Option<Pet>>>>>`. A `when` or a `match` in the place of the fields handles an item that is `null`: `Cell* Result* Async* petsById(["pet-1", "pet-0"]) { when Some { PetCard } }` gives the array `[{ Some: { PetCard } }, { Some: null }]`. With `Option*` in place of the `when`, one item that is `null` makes the whole value `Option.None`.
- `[T]`, as in a field `friends: [Pet]`. The type in iso is `Cell<Async<Result<Option<Array<Option<Pet>>>>>>`. The first `when` is for the list and the second one for the item: `Cell* Result* Async* friends { when Some { when Some { name } } }` gives `{ Some: [{ Some: { name } }, { Some: null }] }`, and `{ Some: null }` if the list is `null`.
- `[[T!]!]!`. The type in iso is `Cell<Async<Result<Array<Array<T>>>>>`. Braces select from each `T` in the inner lists, and the value is an array of arrays.

The value of a `match` has the same keys `kind` and `value`. In the `value` is what the arm selects, which is `{}` for an arm without selections. [`when`](../match.md) works too.

Without a selection set, the cell holds the record itself. `viewer` is a cell of an `Async<Result<Person>>`, where the type `Person` from `__isograph/types` has only the key `id`. `owners` is a cell of an `Async<Result<ReadonlyArray<Person>>>`.

### Objects without `id: ID!`

A literal selects the fields of such an object in the same way. This selection gives the cuteness of a pet, or `None` if nobody has measured the pet:

```text
Cell* Result* Async* {
  match stats {
    None => {}
    Some => { cuteness }
  }
}
```

The store makes an ID for the object from the path to it: the type and the ID of the parent, the field with its arguments, and the position in each list around the object, which starts at 0. These are examples:

- `stats` of the pet `pet-1` has the ID `Pet:pet-1.stats`.
- The third item of a field `walks(year: Int!): [Walk!]!` on this pet has the ID `Pet:pet-1.walks:year=2026.2`.
- An object of the query type has the ID `__ROOT`, so its fields have the same values as those of `Root`. A query type that is called `Root` is the exception. A field with this type cannot be selected.

Without a selection set, the value of the object is this ID. Its TypeScript type is `DataId`, a string that has no other use than to identify the object in the store. The server does not know this ID.

A position does not identify an item after the list has changed. If the next response has another item at a position, this item gets the record of the earlier one. A field that the next query does not select then keeps the value of the earlier item.

### `id`

The compiler adds `id` to the query for every object whose type has the field `id: ID!`. In a component on a pet, `data.id` is a plain `string`, so it needs no `useCell`. A field that the project declares on an object type, such as `field Pet.PetCard`, receives the ID as `self`. On an object without `id: ID!`, `self` is [the ID that the store makes](#objects-without-id-id).

If the query type has a field `id`, it is a field on `Root` like every other one, and its value is a cell.

## Arguments

A selection passes arguments by position, in the order of the schema.

- A selection passes every argument, including one that can be `null` or that has a default value.
- The types are those of [scalars](#scalars), the enums and the input objects of the schema. An argument that can be `null` is an `Option`, so the selection passes `Option.Some(2)` or `Option.None`.
- A value of an enum is its variant. For an argument of type `[Species!]`, `Option.Some([Species.DOG])` becomes `[DOG]` in the query. When a parameter supplies the list, the variables object contains `["DOG"]`.
- A value of an input object has every member, and `Option.None` leaves a member out, as it leaves out an argument. The server then applies the default of the member if it has one. For example, `Option.Some(PetFilter { species: Option.Some([Species.DOG]), minimumAge: 8, hasBestFriend: Option.None })` becomes `{minimumAge: 8, species: [DOG]}` in the query. A member without `null` in its type needs a value, also if it has a default, as in `minimumAge: Int! = 0`. A member can be a parameter, as in `minimumAge: age`.
- An argument is a value in the literal, such as `"pet-1"`, `2`, `true` or `["a", "b"]`, or a parameter of the enclosing field or `fn`. [Parameters](../parameters.md#passing-arguments) has the complete list.
- `Option.Some(2)` sends `2`. A literal `Option.None` leaves a whole argument out of the query. When a parameter supplies `Option.None`, the query still refers to the variable, and the request omits it from the variables object. The server applies the argument's default in either case if it has one.
- A nullable list item stays at its original index. For an argument of type `[Int]!`, `[Option.Some(1), Option.None]` becomes `[1, null]` in the query. If a parameter supplies the whole list, the same array goes in the variables object. If a parameter supplies an item in a literal list and that parameter is `Option.None`, the request omits the variable and the server treats that item as `null`.

For the field `checkIns(limit: Int, skip: Int! = 0): [CheckIn!]!` of `Pet`, this selection asks for the two latest check-ins:

```text
Cell* Result* Async* checkIns(Option.Some(2), 0) { location }
```

If one selection set contains a field twice with different arguments, one of the two selections needs an [iso alias](../fields.md#rules-for-selections) to distinguish the properties in the data that the component receives. The compiler generates GraphQL response aliases independently from the iso aliases.

## Reading a value

The page exists before the response arrives, and a later response can change a value. The value of each GraphQL field is therefore a `ReadonlyCell` from `@isograph/runtime`, and its content is the `Async` from [Types](#types).

`useCell` from `@isograph/react` returns the content and renders the component again when it changes. `readAsync` from `@isograph/runtime` returns the payload of `Async.Ready`, and the component checks the `kind` of the `Result` in it:

```tsx
const name = readAsync(useCell(data.name));
if (name.kind === 'Result.Err') {
  return <p>The name did not load.</p>;
}
return <strong>{name.value}</strong>;
```

- A present nullable field is ready even when it holds `null`. Its generated reader returns `Result.Ok` with `Option.None` at the nullable position.
- A missing field stays `Async.Pending` even if a request for it failed. TypeScript includes `Result.Err` in the declared union. The adapter records [request failures](#a-failure) on individual requests.
- `useCell` does not suspend. `readAsync` suspends the component on an `Async.Pending` until the cell changes, and React shows the fallback of the nearest `Suspense`. This `Suspense` has to be around the component that calls `readAsync`.
- A component calls `useCell` for all its fields before its first `return`, because `useCell` is a hook. A field inside an arm of a `match` exists only after the checks, so a component of its own reads it, such as the `PetCard` in `Some => { PetCard }`.

Outside a component, `data.name.getUnsafe()` returns the current `Async`.

## `graphqlFetch` and `graphqlStore`

The app passes these two values in the first argument of an entrypoint. They are [globals](../parameters.md#globals), so no selection passes them.

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch });
```

An entrypoint needs `graphqlStore` if it reaches a GraphQL field. It needs `graphqlFetch` if it sends a query itself or contains a nested `fn` that does. TypeScript reports a missing one.

### `graphqlFetch`

The app writes this function. It sends a query to the server and returns the body of the response.

```ts title="__isograph/plugins/graphql/fetch.ts"
export type GraphQLFetch = (
  text: string,
  variables: { readonly [name: string]: unknown },
) => Promise<unknown>;
```

- `text` is the query, and `variables` are its variables, which can be written as JSON.
- The promise resolves to the parsed body, an object with `data`, `errors` or both.
- The plugin does not receive the HTTP status. The function must reject the promise for an HTTP failure that the body does not report.
- The function must return a promise even when it fails, which an `async` function always does. The plugin does not catch an error that the function throws before it returns.
- The function receives no `AbortSignal`, because the plugin never cancels a request.

### `graphqlStore`

The app calls `createGraphQLStore(): GraphQLStore` once outside its components and passes that store to its entrypoints. The adapter uses `@isograph/store` for records, subscriptions, retention and garbage collection. The store starts empty. Pages that share a store read the same records.

```ts title="demos/pets/src/PetsApp.tsx"
import { createGraphQLStore } from './__isograph/plugins/graphql/store';

const graphqlStore = createGraphQLStore();
```

The store indexes plain records by GraphQL type and ID. The query record has the ID `__ROOT`. Each field key starts with the schema field name and includes the names and converted values of its supplied arguments in schema order. An omitted argument contributes nothing to the key. On the same record, a literal and a variable with the same converted value share the field key even when the queries use different response aliases. For example, `pet("pet-1")` and `pet(id)` with `id` equal to `"pet-1"` both use the key `pet:id="pet-1"`.

For example, `pet(id: "pet-1") { name }` writes the link `{ __typename: 'Pet', __link: 'pet-1' }` on the query record and `name: 'Makayla'` on the pet record. A list of objects holds links at the corresponding list positions. The adapter publishes all record changes from one response together, so a reader following a changed link can read its target immediately.

### Field descriptors

Each generated field module exports a `graphqlField` descriptor for low-level reads and writes. It contains the parent GraphQL type, field name, argument names and converters in schema order, linked object type (`null` for a scalar), and list depth. For example, `Pet.name` has `{ type: 'Pet', field: 'name', args: [], link: null, listDepth: 0 }`.

```ts title="__isograph/plugins/graphql/cellOf.ts"
declare function cellOf(
  store: GraphQLStore,
  field: GraphQLField,
  id: DataId | null,
  args: GraphQLArgumentValues,
): ItemCleanupPair<StoreCell>;
declare function writeCell(cell: StoreCell, value: unknown): void;
```

`cellOf` takes the descriptor, the parent ID (`null` for the query record), and the field arguments keyed by `ArgumentName`. It returns a cell, which provides `getUnsafe` and `subscribe`, and a cleanup, which ends every subscription to the store that was made through this cell. `getUnsafe` of a missing field makes such a subscription, for the promise of `Async.Pending`. A cell that only `writeCell` takes needs no cleanup. `writeCell` takes a scalar value or the ID of a linked object, with lists and nulls in their field positions. This example gives the ID its store type when it creates the ID. An iso parameter of type `String` still takes a TypeScript string.

```ts
import type { DataId } from '@isograph/store';
import { cellOf, writeCell } from './__isograph/plugins/graphql/cellOf';
import { graphqlField as name } from './__isograph/plugins/graphql/entities/Pet/fields/name';

const petId = 'pet-1' as DataId;
const [cell] = cellOf(graphqlStore, name, petId, {});
writeCell(cell, 'Makayla');
```

## Queries

The compiler writes the queries, and the app sends them by calling a `fn`.

A call of a `fn` sends one query with every field of the query type that the `fn` reaches, directly or through fields that the project declares. The query does not contain the fields that only a nested `fn` reaches. The request starts during the call, before React renders. A `fn` that needs no field from the server sends nothing.

For ``iso(`fn(id: String) => PetPage(id)`)``, this is the query, with line breaks added:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Query_1a821cf69f2f05bd.ts"
query ($v0: ID!) {
  pet__v0: pet(id: $v0) {
    id
    age
    name
    tagline
  }
}
```

- The query has no name.
- Each object whose type has `id: ID!` has `id` first. Another object has `__typename` if the page selects no field of it. The other fields are in alphabetical order. Selections of the same field with the same arguments share one selection in the query.
- The compiler writes constant argument values directly into the query. For example, `pet("pet-1")` becomes `pet____id___s_pet_2d1: pet(id: "pet-1")`.
- A parameter used as an argument, as an item in a list or as a member of an input object uses a variable. The variables are `$v0`, `$v1` and so on, with the type from the schema. Two values from the same expression with the same GraphQL type share a variable.
- The compiler uses the field name and its arguments to generate response aliases. For `pet(id: $v0)` it uses the variable identifier in `pet__v0`. An alias for a field with a literal argument includes the argument names and values, as in `pet____id___s_pet_2d1`. The compiler escapes punctuation and adds underscores when an alias would duplicate another response key.

## Nested `fn`

A nested `fn` leaves its fields out of the query of the page and requests them when the component calls it. [Loading on demand](../loadable-fields.md) describes the pair that a call returns and the hooks that keep it.

`loadDetails: fn() => PetDetails` in a selection on a `Pet` gives the component a function `loadDetails`. A call sends this query:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Pet_10cb59ffa563ea75.ts"
query ($id: ID!) {
  node(id: $id) {
    ... on Pet {
      id
      checkIns____skip___l_0: checkIns(skip: 0) {
        id
      }
      favoritePhrase
      nicknames
      owners {
        id
      }
      potentialBestFriends {
        id
        age
        name
        tagline
      }
      stats {
        cuteness
      }
    }
  }
  viewer {
    id
  }
}
```

The plugin includes the `node` lookup when both conditions below hold. Otherwise the query contains only the selected fields of the query type, and [the component waits](#the-page-waits-forever) for any missing fields of the pet.

- The query type has a field `node` for which the query `node(id: $id)` is valid, such as `node(id: ID!): Node`. Its type is `Node` or `Node!`, the type of `id` is `ID!` or `ID`, and each other argument can be `null` or has a default value.
- The type of the object has `Node` in its own `implements`, in the schema or in an extension.

A nested `fn` on `Root`, such as `loadPet: fn(id: String) => Cell* pet(id) { … }`, does not need `node`. It sends a query like the one of an entrypoint. The same holds for an object of the query type if this type has no `id: ID!`. If a nested `fn` on a concrete object also selects fields of `Root`, one query contains those fields alongside the `node(id: $id)` lookup. Selections with the same argument expression and GraphQL type share a variable.

If the page has a field already and the nested `fn` selects this field itself, the query does not contain it. `PetCard` on the page of a pet selects `name`, so `fn() => { name, PetDetails }` gives the component the name and sends the same query as `fn() => PetDetails`. There are two limits:

- A field that only another field in the nested `fn` selects is requested again. If `PetDetails` selected `name`, the query of `fn() => PetDetails` would contain it.
- An object is requested again as a whole if the nested `fn` selects different fields of it than the page does. If the page selects `name` on `pet(id)` and the nested `fn` selects `name` and `age` on `pet(id)`, the query contains `name` and `age`.

## Second calls, failures and cleanup

### A second call

Each call of a `fn` sends its query again. The plugin has no setting for this and does not check whether the store has the values already. A page has the values from the store at once, and only those that are missing are `Async.Pending`. When the response arrives, a component renders again only if a value that it reads has changed.

If a response changes the object that a field leads to, or the list of objects, Isograph constructs everything in the selection set of this field again. The components in it mount again and lose their React state.

### A missing field or a null value

When a response omits a selected field, the store keeps its previous value. If the store has no value for that field, its readers wait until another response supplies it.

If a linked object of a type with `id: ID!` lacks its `id`, the adapter leaves the parent link unchanged. For a list, even one missing object ID leaves the entire list of links unchanged. The adapter can still write fields on other objects that supplied IDs.

A `null` at a nullable position is a value. For example, when the schema declares `node(id: ID!): Node`, a response with `node: null` sets the link for that ID to null. Other fields returned by the query enter the store. Readers of a field on the object keep its cached value or wait for a later write.

Each generated request selection has a `nullable` flag for the field and for every list element type, from the outside in. For `[[Int!]]!` the flags are `[false, true, false]`. A response can contain `[null, [], [1]]` for that field. An outer `null` or an inner `[1, null]` fails the request.

### A failure

A request has failed in each of these cases:

- `graphqlFetch` rejects.
- The body has a non-null `errors` member, even if it also contains `data`.
- The body or its `data` is missing or null.
- A selected value is explicitly null at a non-null position in the schema. This applies to the field and each level of a list. Both `pets: null` and `pets: [null]` fail validation for `pets: [Pet!]!`.

The adapter records the failure on the retained request that sent the query. A validation failure discards every field of that response, including valid fields that precede the invalid value. Previously stored values stay readable. An absent field stays pending until a successful write supplies it. A second call for the same fields gets its own request record.

If a function of the app throws while the plugin writes a response, the request has not failed. The exception is an unhandled rejection, which the browser shows in the console.

### Cleanup

Each request has a fresh `$Request` record, including requests with identical arguments. Its `state` starts at `Pending` and becomes `Success` or `Failure` when the active request settles. Its `root` links to the requested data. The request retains the records reachable through that link and its selected fields.

A call of a `fn` returns its value and a cleanup. The app calls the cleanup [exactly once](../index.md#starting-the-app). Cleanup releases that call's request and prevents a later reply from writing data or changing the request state. The store retains the ten most recently released requests in release order. On the eleventh release, collection removes the oldest request and any records that no active or buffered request reaches. A second call can therefore keep reading a shared pet after the first request is collected.

## Generated files

The compiler writes these files into `__isograph/plugins/graphql`:

- `store.ts` exports `createGraphQLStore` and the types `GraphQLStore` and `DataId`.
- `fetch.ts` exports the type `GraphQLFetch`.
- `cellOf.ts` exports `cellOf`, `writeCell` and the type `GraphQLField`.
- `entities/Pet/fields/name.ts` exports the function of the field `Pet.name` and its [descriptor](#field-descriptors). There is one such file for each field of the schema that a literal selects. The folder is the type that the author writes in iso, such as `Root` for the fields of the query type on `Root`.
- `entities/Species/input.ts` exports the function that makes the value for the server from a value of the type `Species`. There is one such file for each enum and each input object that is the type of an argument of a selected field, or of a member of such an input object. The files of these fields and input objects and their requests import it.
- `requests/Query_<hash>.ts` and `requests/Pet_<hash>.ts` each contain one query. The first part of the name is the query type or the type of the object of a nested `fn`. The hash is computed from the content, so a change of the query changes the name.

The generated loadable for each entrypoint imports its queries from `requests`. [Generated files](../how-isograph-works/generated-artifacts.md) describes the rest of the folder.

## In the editor

The extensions for [VS Code](../development-workflow.md#the-vs-code-extension) and [Zed](../development-workflow.md#the-zed-extension) use the schema inside `iso` literals.

- Completion offers the fields of the type with their descriptions, and also the fields that the project declares. It leaves out the fields that the plugin does not support.
- Go to Definition on a field or a type opens its name in the schema.
- Hover on a type shows its description, and hover on an argument shows the description of the argument.
- Hover on a field shows its parameters, its description and the descriptions of its arguments. The parameter `graphqlStore` is in each field, and a selection does not pass it:

```text
field Pet.tagline(graphqlStore: GraphQLStore @global) to Cell<Async<Result<String>>>

If your pet was a superhero
```

- The description is also a comment in the generated types, so TypeScript shows it on hover of `pet.tagline` in a component.
- The errors in the schema are those of the file on disk, so they do not change until you save it.

## Errors of the compiler

`isograph errors` prints these errors, and the editor shows them. While there is an error, the compiler does not write the generated files. The names in the messages are examples.

### In the config

- ``The plugin `graphql` needs the file `schema.graphql`, which does not exist.`` The path in `schema` or `schema_extensions` is wrong. It is relative to the folder of the config.
- ``The plugin `graphql` cannot read `schema.graphql`.`` The path leads to something that the compiler cannot read, such as a folder. The reason follows.
- ``The config of the plugin `graphql` is not valid: missing field `schema` `` The value of `graphql` has no `schema`.
- ``The config of the plugin `graphql` is not valid: unknown key `extensions`.`` Only `schema` and `schema_extensions` are allowed.
- ``This compiler has no plugin `graphql`.`` The project uses a compiler other than `isograph`, for example one that was built for another plugin.

### In the schema

The errors about names appear also if no literal selects the type or the field.

- `Expected colon (':'), found closing brace ('}').` and similar messages are syntax errors. The plugin reports the first one in each definition. The type with the error is then missing, so each selection that uses it has an error too. Correct the schema first.
- ``Entity `Result` is defined more than once. The earlier definition is in the plugin `graphql`.`` An object type, an enum or an input object of the schema has the name of a built-in type, and the error is in `built_ins.iso`. The type needs another name in the schema. If the project declares a type with the name of an object type, an enum or an input object of the schema, such as its own `struct PageInfo`, the error is at the type of the project. If the two names differ only in case, such as `struct SPECIES` in the project and `enum Species` in the schema, the error there is ``The names of the entities `SPECIES` and `Species` differ only in case. The earlier definition is in the plugin `graphql`.`` Rename that type.
- ``The names of these fields differ only in case: `Stats.Size` by the plugin `graphql`, `Stats.size` by the plugin `graphql`.`` An object type or an input object of the schema has two such fields, and the error is at the plugin in `isograph.config.json`. One of the fields needs another name in the schema.
- ``The plugin `graphql` gives the field `Root.count` the target `Cell<Async<Result<Number>>>`. Wrong number of type arguments: `Result` takes 0, and this type passes 1.`` An object type, an enum or an input object of the schema is called `Result` or `Async`, and a literal selects a field of the schema. The error is at the plugin in `isograph.config.json`, beside the previous one. The type needs another name in the schema.

### In an `iso` literal

- `` `Pet.species` has the type `Species!`, which the GraphQL plugin does not support yet. `` The type is one of those under [The compiler reports an error](#the-compiler-reports-an-error). The message also appears if the object type is not in the schema or has a syntax error there.
- `` `Pet.visits` has an argument `after` of the type `DateTime`, which the GraphQL plugin does not support yet. `` The type of the argument is one of those under [The compiler reports an error](#the-compiler-reports-an-error). The field cannot be selected, even if the argument can be `null`.
- ``Field `Pet.taglin` is not defined.`` The type has no such field. This is also the message for `__typename` and for a field of `Mutation` on `Root`.
- ``Field `Async<Result<Pet>>.name` is not defined.`` The selection of an object has no `match` around `name`. A scalar that has braces gives a similar message, such as ``Field `Async<Result<Number>>.id` is not defined.``
- ``Field `Cell<Async<Result<Array<Pet>>>>.name` is not defined.`` The braces after a list have no unwraps, as in `potentialBestFriends { name }`. Write `Cell* Result* Async* potentialBestFriends { name }`.
- ``Missing argument `skip` for `Pet.checkIns`.`` and ``Too many arguments for `Root.pet`. Expected 1, got 2.`` A selection passes every argument, including one with a default value.
- ``A value of type `Number` does not fit `Option<Number>`.`` The argument can be `null`. Pass `Option.Some(2)` or `Option.None`.
- ``Field `Root.viewer` is defined more than once. The earlier definition is in the plugin `graphql`.`` The project declares a field with the name of a field of the schema. Rename the one in the project.
- ``The names of the fields `Root.Viewer` and `Root.viewer` differ only in case. The earlier definition is in the plugin `graphql`.`` Rename the field of the project here too.
- ``The global `graphqlStore` has the type `GraphQLStore` in `Root.pet` and the type `String` in `Root.Page`.`` The project declares a global named `graphqlStore`. It needs another name.

### In a query

The plugin checks the queries of a top-level `fn` only if the `fn` and the fields that it reaches have no other error.

- ``A query is infinitely large, because the selection set of `Pet.potentialBestFriends` contains itself.`` A component on a pet selects itself on the friends of this pet, as in `field Pet.PetCard => Cell* Result* Async* { name, potentialBestFriends { PetCard } }`. The error is at the name `potentialBestFriends` in the schema, and it does not say which component selects itself. If the cycle has several links, the message contains the first one that the query would contain inside itself. It is also an error if the data ends, for example because the pet has no friends. Put a nested `fn` around the inner selection, as in `potentialBestFriends { id, loadCard: fn() => PetCard }`. Each call then loads one more level.

## What does not work yet

The compiler reports only the first group of these limits. The second group leaves a field `Async.Pending`, and the third one affects requests.

### The compiler reports an error

A field cannot be selected if its type is one of these:

- an enum or a custom scalar, or a list of them
- an interface or a union, or a list of them. The field `node` is an example.

A field cannot be selected either if the type of one of its arguments is one of these:

- a custom scalar, or a list of them
- an enum with a value that does not start with an uppercase letter, or a list of them
- an input object with a member of one of these types, or a list of them

### The page waits forever

A field can stay `Async.Pending` without a compiler error when no response supplies its value.

- A field that the project declares leads to an object of the schema, as `field Root.favoritePet to Pet` does. No query contains the fields that the page selects on this pet. A nested `fn` on the object does send a query for its own fields.
- A nested `fn` is on an object whose type does not implement `Node`, or the query type does not have a field `node` [that the plugin can use](#nested-fn). Without `Node`, select the fields directly. For an object without `id: ID!`, such as `stats`, you can also put the nested `fn` on a parent that implements `Node`, as in `loadStats: fn() => Cell* Result* Async* stats { … }` on the pet.
- A nested `fn` is around `when`, as in `pet(id) { loadDetails: fn() => when Ready { … } }`. Put it inside, in the arm that has the pet: `Some => { loadDetails: fn() => PetDetails }`.
- The response of another request changes which object a field leads to, or adds an object to a list, and does not contain the fields that the page on the screen reads from this object. The missing fields arrive only with a later request that contains them.

### Requests

- The plugin has no mutations and no subscriptions. A field that the project declares can [send a mutation](../mutations.md), but the plugin does not write the response into the store.
- A call of a nested `fn` sends no request when the enclosing selection already provides every field it needs. If a list has 100 items and the app calls a nested `fn` that fetches fields on each item, it sends 100 requests.
- Any non-null `errors` value fails the whole request, including an empty array.
- When requests overlap, the last successful response that supplies a field sets its value. Request start order does not affect this rule.
