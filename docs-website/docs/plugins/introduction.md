# Introduction to plugins

If your app gets its data from a server, you probably maintain code that repeats what the server already defines, such as a type for each response and a function for each request. Whenever the server changes, that code has to change too.

The requests are also hard to keep right, because each one has to ask for the data that components deep in the page need. To show a tagline on a card that five pages use, you have to add it to five requests. If you remove it from the card later, the requests keep asking for it until somebody checks that nothing else uses it.

A plugin for the Isograph compiler can generate this code for you. It reads a file, such as a schema, and defines the types and fields in it. Your components select those fields as if you had declared them yourself, and your editor reports an error if you misspell one.

A plugin also knows everything that a page selects. The compiler reads all the `iso` literals in your app, so it can start at a page and follow the selections into every component before the app runs. Without a compiler, the app only learns what a component needs when it renders that component. If each component then fetches its own data, a nested component can't send its request until its parent has finished loading. With a plugin, the app can send one request for the whole page before it renders anything.

## What the GraphQL plugin does

The home page of [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets) shows a card for each pet. The card selects what it displays:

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

The page selects that card for each pet:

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

The app never declares the type `Pet` or fields like `viewer` and `tagline`. The plugin defines them from the GraphQL schema.

`HomePage` doesn't mention a name, an age or a tagline. The plugin follows the selection of `PetCard` to find them, and generates this query:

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

It also adds a step that sends the query when the app calls the entry point, ``iso(`fn() => HomePage`)``. If you add a field to `PetCard`, the compiler updates the query of every page that shows the card.

## Other plugins you could write

None of these exist yet, but the same approach would work. A plugin for feature flags could ask your flag service for all the flags of a page in one request. One for translations could load only the messages that the page shows. For a REST API, a plugin could define a field for each endpoint in an OpenAPI file.

## Where to go next

To use GraphQL in your app, continue with [the GraphQL guide](./graphql.md). To write your own plugin, start with [Writing a plugin](./writing-a-plugin.md).

There are also two complete references, mainly for coding agents: [the GraphQL reference](./graphql-reference.md) and [the plugin API](./plugin-api.md).
