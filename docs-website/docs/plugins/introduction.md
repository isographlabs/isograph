# Introduction to plugins

A plugin is Rust code that runs inside the Isograph compiler. It can do three things:

- Define types and fields. Components select them like the ones that you declare in `iso` literals.
- Add a step to a page. The step runs when the app calls the page's entrypoint, before the page renders. It can send a request, for example.
- Report errors, which appear in the editor and in the terminal.

The GraphQL plugin does all three. It defines the types and fields of your GraphQL schema, generates one query for each page, and sends the query when the app opens the page.

## Why write a plugin

You can write a plugin to:

- Load all data of a page in one request. The compiler knows every field that a page selects, including the fields that its components select. The plugin gets this list and generates the request from it.
- Log what your app does. The plugin adds a step to every page that logs when the page opens and when it closes. You don't have to change the pages.
- Measure how long a page takes. The plugin adds one step at the start of the page and one at the end.
- Use types and fields from a file that you already have, such as a GraphQL schema, an OpenAPI file or a JSON file. You don't have to declare them again in `iso` literals.
- Load only what a page shows. For feature flags or translations, the plugin knows which flags or messages the components of a page select.
- Add a field to every type. With a field `log`, for example, any component can log the object that it shows.
- Save values in the browser. The plugin defines a field such as `Root.theme`, which reads and writes the local storage.
- Enforce a rule. The plugin reports an error in the editor if a public page selects a field that only administrators may see, for example.
- Generate a file about each page, such as the permissions that a user needs to open it.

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
