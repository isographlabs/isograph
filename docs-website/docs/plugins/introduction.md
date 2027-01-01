# Introduction to plugins

A plugin is Rust code that runs inside the Isograph compiler. It can do three things:

- Define types and fields. Components select them like the ones that you declare in `iso` literals.
- Add a step to a page. The step runs when the app calls the page's entrypoint, before the page renders. It can send a request, for example.
- Report errors, which appear in the editor and in the terminal.

The GraphQL plugin does all three. It defines the types and fields of your GraphQL schema, generates one query for each page, and sends the query when the app opens the page.

## Why write a plugin

The compiler knows every field that a page selects, including the fields that its components select. A plugin gets this list and can generate code from it. For example, you can write a plugin to:

- Call gRPC services. The plugin reads your `.proto` files and defines a type for each message and a field for each method. It generates the calls of each page. If a service supports field masks, the page receives only the fields that it selects.
- Query a SQL database. The plugin reads the schema of the database and defines a type for each table. For each page, it generates a query that selects only the columns that the page needs.
- Call a REST API. The plugin reads an OpenAPI file, defines a field for each endpoint, and sends the requests of a page before the page renders.
- Log and trace. The plugin adds steps to every page, for example to start and end an OpenTelemetry span. You don't have to change the pages.
- Load feature flags. The plugin defines a field for each flag, and loads all flags that a page uses in one request.
- Translate your app. The plugin defines a field for each message, and a page loads only the messages that its components select.
- Receive live updates. The plugin opens a WebSocket for a page and subscribes to the records that the page shows.
- Validate responses. The plugin generates a function that checks at run time whether a response has the types that your fields declare.
- Generate test data. The plugin knows which fields a component selects, so it can generate mock data for tests and Storybook.

## What the GraphQL plugin does

This example is from [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets).

The plugin reads `schema.graphql`. For each type in it, such as `Pet`, it defines a type in Isograph, with fields such as `name` and `age`. A component can then select these fields:

```tsx title="demos/pets/src/PetCard.tsx"
export const PetCard = iso(`
  field Pet.PetCard => {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
```

The home page selects a `PetCard` for each pet. This is its literal, shortened to two of the six pets:

```tsx title="demos/pets/src/HomePage.tsx"
export const HomePage = iso(`
  field Root.HomePage => Cell* {
    makayla: match pet("pet-1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
    mimi: match pet("pet-2") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
  }
`)(({ data }) => {
```

From these two literals, the plugin generates the query of the home page. It contains `name`, `age` and `tagline`, because `PetCard` selects them:

```graphql
query ($v0: ID!, $v1: ID!) {
  pet__v0: pet(id: $v0) {
    id
    age
    name
    tagline
  }
  pet__v1: pet(id: $v1) {
    id
    age
    name
    tagline
  }
}
```

The plugin also adds a step that sends this query when the app calls ``iso(`fn() => HomePage`)``. If you add a field to `PetCard`, the compiler adds it to the query of every page that shows a `PetCard`.

## Next steps

- [GraphQL](./graphql.md) shows how to use the GraphQL plugin in your app.
- [Writing a plugin](./writing-a-plugin.md) shows how to write your own plugin.
- [The GraphQL reference](./graphql-reference.md) and [the plugin API](./plugin-api.md) are complete references, mainly for coding agents.
