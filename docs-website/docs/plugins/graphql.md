# GraphQL

With the `graphql` plugin, each component says which fields of your GraphQL schema it needs, and the compiler writes the queries. [The introduction](./introduction.md#what-the-graphql-plugin-does) has a short overview of how that works.

This guide is for app developers. It uses [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets), a small React app with a GraphQL server. Every setting, type and error is in the [GraphQL reference](./graphql-reference.md).

## Run the demo

If you don't have the repository yet, start with [the quickstart](../quickstart.md#get-the-repository). You also need [bacon](https://dystroy.org/bacon/) and the Rust target `wasm32-unknown-unknown`. Then run this in the root of the repository:

```sh
pnpm watch
```

It builds everything and starts the app and its server. When the build is done, open `http://localhost:5200/`. You should see cards for six pets.

## Add the plugin to your app

The plugin is part of the `isograph` compiler, so there's no package to install. You turn it on in the config by saying where your schema is:

```json title="demos/pets/isograph.config.json"
{
  "$schema": "../../libs/isograph-compiler/isograph-config-schema.json",
  "source_files": ["src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "graphql": { "schema": "schema.graphql" }
  }
}
```

The plugin doesn't know the address of your server or how your users log in, so you write the function that sends a query. You also create a store, which keeps the data from the responses:

```tsx title="demos/pets/src/PetsApp.tsx"
const graphqlStore = createGraphQLStore();

const graphqlFetch: GraphQLFetch = async (query, variables) => {
  const response = await fetch('/graphql', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ query, variables }),
  });
  return response.json();
};
```

The compiler generates `createGraphQLStore` and the type `GraphQLFetch`. You import them from `__isograph/plugins/graphql/store` and `__isograph/plugins/graphql/fetch`.

## Select the fields a component needs

This component shows one pet. The fields it needs are in the `iso` literal at the top:

```tsx title="demos/pets/src/PetCard.tsx"
import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard => {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const name = useCell(data.name);
    const age = useCell(data.age);
    const tagline = useCell(data.tagline);
    if (
      name.kind === 'Async.Pending' ||
      age.kind === 'Async.Pending' ||
      tagline.kind === 'Async.Pending'
    ) {
      return <p>Loading…</p>;
    }
    if (
      name.value.kind === 'Result.Err' ||
      age.value.kind === 'Result.Err' ||
      tagline.value.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    return (
      <a className="card" href={`#/pets/${data.id}`}>
        <strong>{name.value.value}</strong>
        <span>{tagline.value.value}</span>
        <small>Age: {age.value.value}</small>
      </a>
    );
  };
});
```

The name comes from a request, so it might not be there when the card first renders, and the request can fail. `useCell(data.name)` is therefore an enum inside an enum, `Async<Result<String>>`. Its `kind` is `Async.Pending` until the response arrives, and then `Async.Ready`. In that case, `name.value` is either `Result.Err` or `Result.Ok`, and `Result.Ok` holds the name. TypeScript only lets you use the name after you've checked both, and then it knows that `name.value.value` is a `string`. The card renders again when the response arrives, and when a later response has a different name for this pet.

The literal also adds a field called `PetCard` to the type `Pet`. It exists only in your app, and its value is the component. The home page can therefore select `PetCard` on each pet that it shows. This is its literal, shortened to two of the six pets:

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

The type of `pet("pet-1")` is `Cell<Async<Result<Option<Pet>>>>`, a cell with three enums in it. [`match`](../match.md) handles one enum at a time and says what to select in each case: `PetCard` if there is a pet, and nothing otherwise.

`HomePage` is a field on `Root`, the type where every page starts. `Root` has the fields of your `Query` type, such as `pet`.

## Show the page

To get the page, the app calls an entrypoint with the store and the function from above:

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch });
```

The call sends the query immediately, before React renders anything. It returns the page and a cleanup function, and [the introduction](../index.md#starting-the-app) shows what to do with them. One query asks for all the pets. This is the query for the two pets above, with line breaks added:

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

`HomePage` never mentions a name, an age or a tagline. They're in the query because `PetCard` selects them. If you want nicknames on the card, add `nicknames` to the literal in `PetCard.tsx` and render them there. The compiler then updates this query, and the query of every other page that shows a `PetCard`.

## Arguments and missing objects

The page for a single pet uses the field `pet(id: ID!): Pet` of the schema:

```tsx title="demos/pets/src/PetPage.tsx"
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            loadDetails: fn() => PetDetails
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const pet = useCell(data.pet);
    if (pet.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (pet.value.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    if (pet.value.value.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { PetCard, loadDetails } = pet.value.value.value;
    return (
      <>
        <PetCard />
        <ShowMore load={loadDetails} />
      </>
    );
  };
});
```

You pass arguments by position, in the order of the schema, so it's `pet(id)`. The app passes the actual ID when it calls the entrypoint:

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn(id: String) => PetPage(id)`)({ graphqlStore, graphqlFetch }, petId);
```

In the schema, the type of this field is `Pet` without a `!`, so the server can return `null`. Isograph turns that into an `Option`: you select the fields of the pet in the arm `Some`, and the component checks for `Option.None`. You can see that case at `http://localhost:5200/#/pets/pet-99`.

## Load more after a click

The button on this page loads the pet's nicknames and favorite phrase. They're in a component of their own:

```tsx title="demos/pets/src/PetDetails.tsx"
export const PetDetails = iso(`
  field Pet.PetDetails => {
    nicknames
    favoritePhrase
  }
`)(({ data }) => {
```

If `PetPage` selected `PetDetails` directly, all of this would be in the query of the page. Because of the `fn` in `loadDetails: fn() => PetDetails`, the page loads without the details, and the component receives a function. It passes this function to a component with the button:

```tsx title="demos/pets/src/ShowMore.tsx"
export function ShowMore({
  load,
}: {
  readonly load: () => ItemCleanupPair<() => ReactNode>;
}) {
  const { state: Details, setState } =
    useUpdatableDisposableState<() => ReactNode>();
  return Details === UNASSIGNED_STATE ? (
    <button type="button" onClick={() => setState(load())}>
      Show more
    </button>
  ) : (
    <Details />
  );
}
```

When you click the button, `load()` sends a second query, and only this part of the page shows `Loading…` while it runs:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Pet_6cab4ba4fbdda96c.ts"
query ($id: ID!) {
  node(id: $id) {
    ... on Pet {
      id
      favoritePhrase
      nicknames
    }
  }
}
```

For this to work, your schema needs a field such as `node(id: ID!): Node`, and the type of the object has to implement `Node`. [Loading on demand](../loadable-fields.md) has more about `fn` in a selection set, and about the hook that `ShowMore` uses to keep the result.

## Loading and errors

Each component decides what people see while a request is running and after it failed. `PetPage` shows `Loading…` for `Async.Pending` and a message for `Result.Err`. No component throws, so the page needs no `Suspense` and no error boundary.

`Result.Err` has no information about what went wrong. If you want to log the error, do it in your `graphqlFetch`.

The server of the demo waits 300 milliseconds before it answers, which is long enough to see `Loading…`. To see the error, stop the server and reload the page.

If you go back to the home page, there's nothing to wait for. The store still has the pets, so the page shows them at once and updates them when the new response arrives.

## In the editor

The extensions for [VS Code](../development-workflow.md#the-vs-code-extension) and [Zed](../development-workflow.md#the-zed-extension) complete the fields of your schema and show their descriptions. Go to Definition on a field opens it in `schema.graphql`. If you misspell one, the editor and the terminal both report it:

```text
Field `Pet.taglin` is not defined.
```

## What does not work yet

The plugin only makes queries. It has no mutations and no subscriptions. It doesn't combine requests either: if each of the 100 pets in a list loads its own details, the app sends 100 requests. A response that contains `errors` counts as failed, even if most of its data is there.

You can't select every field yet. Enums, custom scalars, interfaces, unions and objects without an `id` are missing, and so are arguments that are enums or input objects. The compiler reports an error if you try.

In a few cases, the compiler reports nothing and the page never stops loading. [The reference](./graphql-reference.md#what-does-not-work-yet) lists them, so look there first if that happens to you.
