# Introduction to plugins

A compiler plugin lets components select fields from a data source. The [GraphQL plugin](./graphql.md) reads your schema and generates a query from the fields that a page and its components select.

## Why write a plugin

A plugin can [define types and fields](./plugin-api.md#entity), [report errors](./plugin-api.md#errors) and [add steps to a plan](./plugin-api.md#additions). You can use these features independently. A feature flag plugin can expose a Boolean from a JSON file. A tracing plugin can add a step without defining any fields.

Plugins are Rust crates. You [build a CLI](./writing-a-plugin.md#set-up-your-own-compiler) that includes your plugin, then enable it in the app’s config. The [test CLI](https://github.com/isographlabs/isograph/blob/i2/crates/isograph_test_plugin_cli/src/main.rs) includes two plugins. The Rust API can change between commits.

## What a SQL plugin could do

Suppose a component selects `id` and `name` on a pet. A SQLite plugin could generate this query for an app with a local database:

```sql
SELECT id, name FROM pets WHERE id = ?
```

- The plugin reads a schema file and exposes the table as a type with a field for each column.
- In [`additions`](./plugin-api.md#additions), the plugin walks the [plans](./plugin-api.md#reached_plans) for one top-level or nested `fn`. It collects the selected columns and generates a TypeScript module with the query.
- The app supplies a database connection. The generated step binds the pet ID as a parameter and writes the row to a store that the field readers share.

Isograph provides the compiler hooks. The plugin author implements the schema mapping, query generation and row reads. If your server needs one file containing every query, the API has [no project-wide output hook](./plugin-api.md#all-entrypoints-of-an-app).

## What the GraphQL plugin does

This example is from [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets).

The plugin reads `schema.graphql` and exposes [supported types and fields](./graphql-reference.md#what-does-not-work-yet) to Isograph. The card selects four fields on `Pet`.

```tsx title="demos/pets/src/PetCard.tsx"
export const PetCard = iso(`
  field Pet.PetCard => Cell* Result* Async* {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
```

The home page selects a `PetCard` for each pet. This is its literal:

```tsx title="demos/pets/src/HomePage.tsx"
export const HomePage = iso(`
  field Root.HomePage => {
    Cell* Result* Async* pets(Option.None, PetOrder.NAME, 6, Option.None) {
      edges {
        node {
          id
          PetCard
        }
      }
    }
  }
`)(({ data }) => {
```

From these two literals, the plugin generates the query of the home page. It writes `orderBy` and `first` directly into the query, leaves out the two arguments with `Option.None`, and selects the `name`, `age` and `tagline` of each pet for its `PetCard`.

```graphql
query {
  pets____orderBy___e_NAME____first___l_6: pets(orderBy: NAME, first: 6) {
    edges {
      node {
        id
        age
        name
        tagline
      }
    }
  }
}
```

The plugin adds a step that sends this query when the app calls the entrypoint ``iso(`fn() => HomePage`)``. If you add a field to `PetCard`, the compiler adds it to the query of every page that shows a `PetCard`.

The [Pets profile](./graphql.md#load-more-after-a-click) uses a nested `fn` to load details on demand. One query asks for the signed-in viewer, the pet’s owners and its potential best friends. The directory and profile read the same pet from [the shared store](./graphql-reference.md#graphqlstore).

## Next steps

- [GraphQL](./graphql.md) shows how to use the GraphQL plugin in your app.
- [Writing a plugin](./writing-a-plugin.md) shows how to write your own plugin.
- [The GraphQL reference](./graphql-reference.md) and [the plugin API](./plugin-api.md) are complete references, mainly for coding agents.
