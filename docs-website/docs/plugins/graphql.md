# GraphQL

With the plugin `graphql`, your components select fields of a GraphQL schema. You write no queries. The compiler reads the schema and your components, and writes one query for each page. A part of the page that loads after a click has a query of its own.

All examples on this page are from [the pets demo](https://github.com/isographlabs/isograph/tree/i2/demos/pets), a small React app with a GraphQL server.

## Run the demo

[The quickstart](../quickstart.md#get-the-repository) shows how to get the repository. You also need [bacon](https://dystroy.org/bacon/) and the Rust target `wasm32-unknown-unknown`. Then run this command in the root of the repository:

```sh
pnpm watch
```

It builds everything and starts the app and its server. When the build is done, open `http://localhost:5200/`.

## Turn the plugin on

The plugin is a part of the compiler `isograph`, so it needs no package of its own. The config of the project has the path of the schema:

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

[The config page](../isograph-config.md#the-plugin-graphql) describes the settings of the plugin.

The app decides how a request is sent. It writes one function for this, and creates a store for the responses:

```tsx title="demos/pets/src/App.tsx"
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

`createGraphQLStore` and the type `GraphQLFetch` are in the files that the compiler generates, in `__isograph/plugins/graphql/store.ts` and `__isograph/plugins/graphql/fetch.ts`.

## One page, one query

The schema has people and pets. This is the part that the home page uses, without the descriptions:

```graphql title="demos/pets/schema.graphql"
type Query {
  viewer: Person!
}

type Person implements Node {
  id: ID!
  name: String!
  pets: [Pet!]!
}

type Pet implements Node {
  id: ID!
  name: String!
  age: Int!
  tagline: String!
}
```

`PetCard` is a component that shows one pet. The text in `iso` says which fields of the pet it needs:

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

`field Pet.PetCard` adds the field `PetCard` to the type `Pet`. The value of this field is the component. The server does not know about it.

The home page selects `PetCard` in the same way as the fields of the schema. It does not import the component, and it does not know what the component needs:

```tsx title="demos/pets/src/HomePage.tsx"
import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Root.HomePage {
    viewer {
      name
      pets {
        id
        PetCard
      }
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const viewer = readPromise(useCell(useCell(data).viewer));
    const name = readPromise(useCell(viewer.name));
    const pets = readPromise(useCell(viewer.pets));
    return (
      <>
        <h1>The pets of {name}</h1>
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

`Root` is the type where a page starts. The fields of the GraphQL type `Query` are fields on `Root`. If a `schema` definition in the schema has another query type, `Root` has the fields of that type.

The app calls a function to get the page. It passes the store and the function that sends requests:

```tsx title="demos/pets/src/App.tsx"
iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch });
```

The call returns the page and a cleanup function. It also sends the query, before React renders anything. This is the query, which the compiler wrote. The line breaks are added here:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Query_cdbac66a3acbf092.ts"
query {
  viewer {
    id
    name
    pets {
      id
      age
      name
      tagline
    }
  }
}
```

The query has the fields that `HomePage` selects and the fields that `PetCard` selects. It has nothing else. The page shows this:

```text
The pets of Nora

Makayla   The OG         Age: 16
Mimi      The lost one   Age: 21
Biscuit   The new one    Age: 1
```

If `PetCard` needs one more field, you add it to `PetCard`. For example, after you add `nicknames` there, the compiler adds it to the query of the home page and to the query of every other page with a `PetCard`. You change no other file.

## Arguments, lists and `null`

The page of one pet uses this field:

```graphql title="demos/pets/schema.graphql"
type Query {
  pet(id: ID!): Pet
}
```

It has an argument, and its value can be `null`:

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
```

- `PetPage` has a parameter `id`, and passes it to `pet`. An argument has no name in a selection. The order in the schema decides which one it is.
- A type without `!` is an `Option` in Isograph. An `Option` is `Some` with a value, or `None`. `when Some` selects fields of the pet if there is one.
- [Load more after a click](#load-more-after-a-click) explains `loadDetails`.

The app passes the ID in the call:

```tsx title="demos/pets/src/App.tsx"
iso(`fn(id: String) => PetPage(id)`)({ graphqlStore, graphqlFetch }, petId);
```

This is the query. The compiler gives a field with arguments an alias, so that one query can have the field twice with different arguments:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Query_65fb0c9a413eaa2c.ts"
query ($v0: ID!) {
  pet__v0: pet(id: $v0) {
    id
    age
    name
    tagline
  }
}
```

In the component, `Some` is the selected fields, or `null` if the server returned `null`:

```tsx title="demos/pets/src/PetPage.tsx"
const { Some: pet } = readPromise(useCell(useCell(data).pet));
```

```tsx title="demos/pets/src/PetPage.tsx"
if (pet == null) {
  return <p>There is no pet with this ID.</p>;
}
```

`http://localhost:5200/#/pets/pet-99` shows this text.

These are the types in TypeScript:

- `String` and `ID` are `string`, `Int` and `Float` are `number`, and `Boolean` is `boolean`.
- `nicknames: [String!]!` is a `ReadonlyArray<string>`.
- `favoritePhrase: String` is an `Option<string>`, an object with the keys `kind` and `value`. `favoritePhrase.value` is a `string` or `null`.
- `potentialBestFriends: [Pet!]!` is an array with one item for each pet. The selection after it applies to each pet.

An argument that can be `null`, such as `limit: Int` of the field `checkIns`, is an `Option` too. A selection passes `Option.Some(2)` or `Option.None`. It has to pass every argument, and the plugin does not use the default values of the schema.

## Read a value

The response arrives after the page is constructed, so each GraphQL field has a value that can still be missing. A component reads it in two steps:

```tsx title="demos/pets/src/PetCard.tsx"
const name = readPromise(useCell(pet.name));
```

- `useCell` renders the component again if the value in the store changes. If a later request brings a new name for this pet, the card shows the new name.
- `readPromise` returns the value if it is there. TypeScript knows that `name` is a `string`.

While the request is running, `readPromise` makes the component suspend, and React shows the fallback of the nearest `Suspense`. If the request failed, `readPromise` throws the error, and the nearest error boundary shows its text. The demo has both around each page:

```tsx title="demos/pets/src/App.tsx"
<ErrorBoundary key={hash}>
  <Suspense fallback={<p>Loading…</p>}>
    <Page />
  </Suspense>
</ErrorBoundary>
```

The server of the demo waits 300 milliseconds, so you see `Loading…` for a moment. If you stop the server and load the page again, you see `The request failed. Does the server run at port 4100?`

Each call of ``iso(`fn() => HomePage`)`` sends the query again. If the store has all values from an earlier request, the page shows them at once, and does not wait for the response. After a failed request, the next call waits for its own response.

## Load more after a click

The page of a pet has a button `Show more`. The details behind it are a component of their own:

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

`PetPage` does not select `PetDetails` directly. It puts `fn` in front:

```text
loadDetails: fn() => PetDetails
```

This is a nested `fn`. The component receives a function, and the query of the page does not have the fields of `PetDetails`. A call of the function sends a second query for them:

```tsx title="demos/pets/src/PetPage.tsx"
<button type="button" onClick={() => setState(pet.loadDetails())}>
  Show more
</button>
```

The compiler wrote this query too, and it finds the pet with `node(id)`:

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Pet_3af769be02488550.ts"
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

For Makayla, the page then shows her nicknames `Princess, Your Highness`, her favorite phrase, and a card for each potential best friend. While the second query is running, only this part of the page shows `Loading…`.

The function does not ask again for a field that the page has already. `PetCard` on this page selects `name`. With `loadDetails: fn() => { name, PetDetails }`, the component would also receive the name, and the second query would stay the same. This holds only for the fields that the `fn` itself selects. If `PetDetails` selects `name`, the second query has it.

A nested `fn` on an object needs the field `node(id: ID!): Node` in the query type, and the type of the object has to implement `Node`. If the server returns `null` for `node`, the request has failed.

[Loading on demand](../loadable-fields.md) has more on `fn` in a selection set, and on `setState` and the cleanup.

## In the editor

The extensions for [VS Code](../development-workflow.md#the-vs-code-extension) and [Zed](../development-workflow.md#the-zed-extension) know the fields of the schema. The descriptions in the schema are the documentation:

```graphql title="demos/pets/schema.graphql"
type Pet implements Node {
  """
  If your pet was a superhero
  """
  tagline: String!
}
```

Hover on `tagline` in `PetCard` shows this:

```text
field Pet.tagline(graphqlStore: GraphQLStore @global)

If your pet was a superhero
```

- `graphqlStore` is the store that the app passes in the call. You do not pass it in a selection.
- Completion in the braces of `field Pet.PetCard` offers the fields of `Pet` with their descriptions, and also `PetCard` and `PetDetails`.
- Go to Definition on `tagline` opens `schema.graphql` at the field `tagline` of the type `Pet`. On `Pet` it opens the type.
- The description is also a comment in the generated types, so hover on `pet.tagline` in the component shows it too.
- A field that the schema does not have is an error in the editor and in the terminal, such as ``Field `Pet.taglin` is not defined.``

## What does not work yet

- The plugin makes only queries. It has no mutations and no subscriptions. A field that you write yourself can [send a mutation](../mutations.md), but the plugin does not write its response into the store.
- Requests are not combined. If a list has 100 items and you call a nested `fn` on each of them, the app sends 100 requests.
- `Option.None` as an argument is sent as `null`. You cannot leave an argument out, so the server does not use its default value.
- If a response has `errors`, the whole request has failed. Its `data` is not used, also if only one field has an error.
- You cannot select a field with one of these types: an enum, a custom scalar, an interface, a union, an object type without a field `id: ID!`, and a list of objects that is not `[T!]!`. The same is true for a field with an argument that is an enum, a custom scalar or an input object. The compiler reports, for example, `` `Pet.species` has the type `Species!`, which the GraphQL plugin does not support yet. ``

In these cases, no query has a field that the page reads. The page then waits forever, and the compiler reports no error:

- A field that you write yourself leads to an object of the schema. Only a nested `fn` on this object sends a query for its fields.
- A nested `fn` is on an object whose type does not implement `Node`, or the query type does not have `node(id: ID!): Node`.
- A nested `fn` is around `when`, as in `pet(id) { loadDetails: fn() => when Some { PetDetails } }`. Put it inside `when`, as `PetPage` does.
- A component selects itself on another object, for example if `PetCard` selects `potentialBestFriends { PetCard }`. The query stops after a few levels.
- Another request changes which object a field leads to, or adds an object to a list, and does not have the fields that the page on the screen reads from this object.
