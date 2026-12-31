# Introduction to plugins

A plugin is Rust code that runs inside the Isograph compiler. It can do three things:

- Define types and fields. Components select them like the ones that you declare in `iso` literals.
- Add a step to a page. The step runs when the app calls the page's entrypoint, before the page renders. It can send a request, for example.
- Report errors, which appear in the editor and in the terminal.

The GraphQL plugin does all three. It defines the types and fields of your GraphQL schema, generates one query for each page, and sends the query when the app opens the page.

## Why write a plugin

Write a plugin if your types and fields are already described somewhere else, such as in a GraphQL schema. The plugin reads that file, so you don't have to declare each field again in an `iso` literal.

Write a plugin if a page should load all of its data in one request. The compiler knows every field that a page selects, including the fields that its components select. It gives the plugin this list, and the plugin generates the request from it.

These are examples of plugins that you could write. None of them exists yet:

- A plugin for feature flags defines a field for each flag, and loads all flags of a page in one request.
- A plugin for translations defines a field for each message, and loads only the messages that a page shows.
- A plugin for a REST API reads an OpenAPI file, and defines a field for each endpoint.

## What the GraphQL plugin does

This example is from [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets).

The plugin reads `schema.graphql`. For each type in it, such as `Pet`, it defines a type in Isograph, with fields such as `name` and `age`. A component can then select these fields:

```tsx title="demos/pets/src/PetCard.tsx"
export const PetCard = iso(`
  field Pet.PetCard {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
```

The home page selects a `PetCard` for each pet:

```tsx title="demos/pets/src/HomePage.tsx"
export const HomePage = iso(`
  field Root.HomePage {
    viewer {
      pets {
        id
        PetCard
      }
    }
  }
`)(({ data }) => {
```

From these two literals, the plugin generates the query of the home page. It contains `name`, `age` and `tagline`, because `PetCard` selects them:

```graphql
query {
  viewer {
    id
    pets {
      id
      age
      name
      tagline
    }
  }
}
```

The plugin also adds a step that sends this query when the app calls ``iso(`fn() => HomePage`)``. If you add a field to `PetCard`, the compiler adds it to the query of every page that shows a `PetCard`.

## Next steps

- [GraphQL](./graphql.md) shows how to use the GraphQL plugin in your app.
- [Writing a plugin](./writing-a-plugin.md) shows how to write your own plugin.
- [The GraphQL reference](./graphql-reference.md) and [the plugin API](./plugin-api.md) are complete references, mainly for coding agents.
