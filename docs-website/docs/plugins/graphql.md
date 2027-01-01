# GraphQL

With the `graphql` plugin, each component says which fields of your GraphQL schema it needs, and the compiler writes the queries. [The introduction](./introduction.md#what-the-graphql-plugin-does) has a short overview of how that works.

This guide is for app developers. It uses [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets), a small React app with a GraphQL server. Every setting, type and error is in the [GraphQL reference](./graphql-reference.md).

## Run the demo

If you don't have the repository yet, start with [the quickstart](../quickstart.md#get-the-repository). You also need [bacon](https://dystroy.org/bacon/) and the Rust target `wasm32-unknown-unknown`. Then run this in the root of the repository:

```sh
pnpm watch
```

It builds everything and starts the app and its server. When the build is done, open `http://localhost:5200/`. You should see cards for two pets, Makayla and Mimi.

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
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const pet = useCell(data);
    const name = readPromise(useCell(pet.name));
    const age = readPromise(useCell(pet.age));
    const tagline = readPromise(useCell(pet.tagline));
    return (
      <a className="card" href={`#/pets/${pet.id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>Age: {age}</small>
      </a>
    );
  };
});
```

The name comes from a request, so it might not be there when the card first renders. `readPromise(useCell(pet.name))` suspends the component until it arrives. If a later response has a different name for this pet, the card renders again. TypeScript knows that `name` is a `string`.

The literal also adds a field called `PetCard` to the type `Pet`. It exists only in your app, and its value is the component. The home page can therefore select `PetCard` next to `id`, which comes from the server:

```tsx title="demos/pets/src/HomePage.tsx"
import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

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
  return function HomePageComponent() {
    const viewer = readPromise(useCell(useCell(data).viewer));
    const pets = readPromise(useCell(viewer.pets));
    return (
      <>
        <h1>My pets</h1>
        <div className="cards">
          {pets.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
      </>
    );
  };
});
```

`HomePage` is a field on `Root`, the type where every page starts. `Root` has the fields of your `Query` type, such as `viewer`.

## Show the page

To get the page, the app calls an entrypoint with the store and the function from above:

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch });
```

The call sends the query immediately, before React renders anything. It returns the page and a cleanup function, and [the introduction](../index.md#starting-the-app) shows what to do with them. This is the query that the compiler wrote, with line breaks added:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Query_66c6b8bb1d04a7af.ts"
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

`HomePage` never mentions a name, an age or a tagline. They're in the query because `PetCard` selects them. If you want nicknames on the card, add `nicknames` to the literal in `PetCard.tsx` and render them there. The compiler then updates this query, and the query of every other page that shows a `PetCard`.

## Arguments and missing objects

The page for a single pet uses the field `pet(id: ID!): Pet` of the schema:

```tsx title="demos/pets/src/PetPage.tsx"
export const PetPage = iso(`
  field Root.PetPage(id: String) {
    pet(id) {
      when Some {
        PetCard
        loadDetails: fn() => PetDetails
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const { Some: pet } = readPromise(useCell(useCell(data).pet));
    if (pet == null) {
      return <p>There is no pet with this ID.</p>;
    }
    return (
      <>
        <pet.PetCard />
        <ShowMore load={pet.loadDetails} />
      </>
    );
  };
});
```

You pass arguments by position, in the order of the schema, so it's `pet(id)`. The app passes the actual ID when it calls the entrypoint:

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn(id: String) => PetPage(id)`)({ graphqlStore, graphqlFetch }, petId);
```

In the schema, the type of this field is `Pet` without a `!`, so the server can return `null`. Isograph turns that into an `Option`: you select the fields of the pet under `when Some`, and `Some` is `null` if there is no pet. You can see that case at `http://localhost:5200/#/pets/pet-99`.

## Load more after a click

The button on this page loads the pet's nicknames, favorite phrase and potential best friends. They're in a component of their own:

```tsx title="demos/pets/src/PetDetails.tsx"
export const PetDetails = iso(`
  field Pet.PetDetails {
    nicknames
    favoritePhrase
    potentialBestFriends {
      id
      PetCard
    }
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
    <Suspense fallback={<p>Loading…</p>}>
      <Details />
    </Suspense>
  );
}
```

When you click the button, `load()` sends a second query, and only this part of the page shows `Loading…` while it runs:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Pet_953834f1e550f513.ts"
query ($id: ID!) {
  node(id: $id) {
    ... on Pet {
      id
      favoritePhrase
      nicknames
      potentialBestFriends {
        id
        age
        name
        tagline
      }
    }
  }
}
```

For this to work, your schema needs a field such as `node(id: ID!): Node`, and the type of the object has to implement `Node`. [Loading on demand](../loadable-fields.md) has more about `fn` in a selection set, and about the hook that `ShowMore` uses to keep the result.

## Loading and errors

You decide with `Suspense` what people see while a request is running. If the request fails, the components that need its data throw, so you also want an error boundary. The demo puts both around the page:

```tsx title="demos/pets/src/PetsApp.tsx"
<ErrorBoundary key={hash}>
  <Suspense fallback={<p>Loading…</p>}>
    <Page />
  </Suspense>
</ErrorBoundary>
```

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
