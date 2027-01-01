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

The `isograph` compiler includes the GraphQL plugin. Add `@isograph/store` to your app's dependencies for the generated code. The [Pets demo](https://github.com/isographlabs/isograph/blob/i2/demos/pets/package.json) uses `workspace:*` to resolve that package within the repository. The config points the plugin to the schema.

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

The unwraps in the literal give `useCell(data)` the type `Result<Async<{ id; name; age; tagline }>>`. The card checks `Result.Err` because the declared type includes that variant. `readAsync` from `@isograph/runtime` returns the value of an `Async.Ready`. While a field is missing, the value is `Async.Pending`, and `readAsync` suspends the card until the cell changes. React then shows the fallback of the nearest `Suspense`, which the page puts around the card. If a request fails while a selected field is missing, the fallback stays. When a response supplies the fields, the card renders their values. A later response can change the pet's name and render the card again.

The literal also adds a field called `PetCard` to the type `Pet`. It exists only in your app, and its value is the component. The home page can therefore select `PetCard` on each pet that it shows. This is the page without its cover and its headings, shortened to two of the six pets:

```tsx title="demos/pets/src/HomePage.tsx"
export const HomePage = iso(`
  field Root.HomePage => Cell* {
    makayla: Result* Async* Option* pet("pet-1") {
      PetCard
    }
    mimi: Result* Async* Option* pet("pet-2") {
      PetCard
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const { makayla, mimi } = useCell(data);
    const pets = [makayla, mimi];
    return (
      <div className="cards">
        {pets.map((pet, index) => (
          <Suspense key={index} fallback={<p>Loading…</p>}>
            <Card pet={pet} />
          </Suspense>
        ))}
      </div>
    );
  };
});

type Pets = ReturnType<Root__HomePage__param['data']['getUnsafe']>;

function Card({ pet }: { readonly pet: Pets[keyof Pets] }) {
  if (pet.kind === 'Result.Err') {
    return <p>The request failed. Does the server run at port 4100?</p>;
  }
  const loadedPet = readAsync(pet.value);
  if (loadedPet.kind === 'Option.None') {
    return <p>There is no pet with this ID.</p>;
  }
  const { PetCard } = loadedPet.value;
  return <PetCard />;
}
```

The type of `pet("pet-1")` is `Cell<Async<Result<Option<Pet>>>>`, a cell with three enums in it. The unwraps `Result* Async* Option*` before `pet` remove these three enums from its type, so the braces select `PetCard` on the pet. They put the enums around the value of these braces. The component of `HomePage` reads one cell with `useCell(data)` and gets all pets. `Card` checks `Result.Err` and `Option.None` on the value of each pet, and `readAsync` waits for the pet. The `Suspense` shows `Loading…` while `Card` waits for the pet and while `PetCard` waits for its fields. Each pet has a `Suspense` of its own, so a pet that is there appears while another one is loading.

`HomePage` is a field on `Root`, the type where every page starts. `Root` has the fields of your `Query` type, such as `pet`.

## Show the page

To get the page, the app calls an entrypoint with the store and the function from above:

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn() => HomePage`)({ graphqlStore, graphqlFetch });
```

The call sends the query immediately, before React renders anything. It returns the page and a cleanup function, and [the introduction](../index.md#starting-the-app) shows what to do with them. The plugin puts the literal IDs in one query. The query below shows the two pets above.

```graphql
query {
  pet____id___s_pet_2d1: pet(id: "pet-1") {
    id
    age
    name
    tagline
  }
  pet____id___s_pet_2d2: pet(id: "pet-2") {
    id
    age
    name
    tagline
  }
}
```

`HomePage` never mentions a name, an age or a tagline. They're in the query because `PetCard` selects them. If you want nicknames on the card, add `nicknames` to the literal in `PetCard.tsx` and render them there. The compiler then updates this query, and the query of every other page that shows a `PetCard`.

## Arguments and missing objects

The profile uses the schema field `pet(id: ID!): Pet`. This example leaves out the [profile layout](https://github.com/isographlabs/isograph/blob/i2/demos/pets/src/PetPage.tsx).

```tsx title="demos/pets/src/PetPage.tsx"
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* Result* Async* Option* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => {
  function Profile() {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <p>The request failed. Does the server run at port 4100?</p>;
    }
    const loadedPage = readAsync(page.value);
    if (loadedPage.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { PetCard, loadDetails } = loadedPage.value.pet;
    return (
      <>
        <Suspense fallback={<p>Loading…</p>}>
          <PetCard />
        </Suspense>
        <ShowMore load={loadDetails} />
      </>
    );
  }

  return function PetPageComponent() {
    return (
      <Suspense fallback={<p>Loading…</p>}>
        <Profile />
      </Suspense>
    );
  };
});
```

`readAsync` has to run in a component below the `Suspense`, so `Profile` is a component of its own. `PetCard` has a second `Suspense`. Without it, the page can keep showing `Loading…` if `pet(id)` becomes another pet while `PetCard` waits for its fields.

You pass arguments by position, in the order of the schema, so the selection is `pet(id)`. The app passes the ID when it calls the entrypoint. The plugin sends that ID as the GraphQL variable `$v0: ID!`.

```tsx title="demos/pets/src/PetsApp.tsx"
iso(`fn(id: String) => PetPage(id)`)({ graphqlStore, graphqlFetch }, petId);
```

In the schema, the type of this field is `Pet` without a `!`, so the server can return `null`. Isograph turns that into an `Option`: the unwrap `Option*` removes it from `pet`, you select the fields of the pet in the braces, and the component checks `Option.None` on the value of the page. You can see that case at `http://localhost:5200/#/pets/pet-99`.

## Load more after a click

On the profile, `Show more` loads the pet’s owners and the signed-in viewer in one query. The component compares the viewer’s ID with each owner’s ID. The selection `checkIns(Option.None, 0)` omits `limit` and writes `skip: 0` into the query, so the component can count all check-ins.

```tsx title="demos/pets/src/PetDetails.tsx"
export const PetDetails = iso(`
  field Pet.PetDetails => {
    checkIns(Option.None, 0)
    owners
    details: Cell* Result* Async(*await) {
      *await nicknames
      *_ favoritePhrase
      root {
        *await viewer { id }
      }
    }
  }
`)(({ data }) => {
  return function PetDetailsComponent() {
    const details = useCell(data.details);
    const checkIns = useCell(data.checkIns);
    const owners = useCell(data.owners);
    if (details.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { nicknames, favoritePhrase, root } = readAsync(details.value);
    const loadedCheckIns = readAsync(checkIns);
    const loadedOwners = readAsync(owners);
    if (
      loadedCheckIns.kind === 'Result.Err' ||
      loadedOwners.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    return (
      <>
        <p>
          {loadedOwners.value.some(({ id }) => id === root.viewer.id)
            ? 'You own this pet.'
            : 'You do not own this pet.'}
        </p>
        <div className="facts">
          <div>
            <h2>Nicknames</h2>
            <p>{nicknames.length === 0 ? 'None' : nicknames.join(', ')}</p>
          </div>
          <div>
            <h2>Favorite phrase</h2>
            <p>
              {favoritePhrase.kind === 'Async.Pending'
                ? 'Loading…'
                : (favoritePhrase.value.value ?? 'None')}
            </p>
          </div>
          <div>
            <h2>Check-ins</h2>
            <p>{loadedCheckIns.value.length}</p>
          </div>
        </div>
      </>
    );
  };
});
```

The component waits with `readAsync` for everything except the favorite phrase. `*_` keeps the `Async` of this phrase, so its paragraph shows `Loading…` by itself if only the phrase is missing.

The [`Pet.root` field](https://github.com/isographlabs/isograph/blob/i2/demos/pets/src/petRoot.ts) returns the app’s `Root`, so `PetDetails` can select `viewer` alongside fields on the pet. The nested `fn` in `loadDetails: fn() => PetDetails` defers both selections until the click. `ShowMore` keeps the resulting component and runs its cleanup when it unmounts.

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

```graphql title="demos/pets/src/__isograph/plugins/graphql/requests/Pet_6803eec4b609c743.ts"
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
    }
  }
  viewer {
    id
  }
}
```

The plugin uses `node(id: $id)` to find the pet again. This lookup requires [a compatible `node` field](./graphql-reference.md#nested-fn) and a pet type that implements `Node`. The query asks for `viewer` directly on the query root. [Loading on demand](../loadable-fields.md) explains how the nested `fn` and the hook work together.

## Loading and errors

`PetPage` shows the fallback `Loading…` until the store has a value for `pet(id)`. If the server returns `null`, the page shows “There is no pet with this ID.” For the details, the `Suspense` in `ShowMore` shows `Loading…`. If a request fails, its request record holds the failure and the missing field stays `Async.Pending`, so the page still shows `Loading…`. [The reference](./graphql-reference.md#a-failure) lists the conditions that fail a request.

The demo server waits 300 milliseconds before it answers. If you reopen the home page while the store still has the pets, their cards appear immediately. A successful response can update them. If the server is offline, the existing cards stay visible. You can log a transport error in your `graphqlFetch`.

## In the editor

The extensions for [VS Code](../development-workflow.md#the-vs-code-extension) and [Zed](../development-workflow.md#the-zed-extension) complete the fields of your schema and show their descriptions. Go to Definition on a field opens it in `schema.graphql`. If you misspell one, the editor and the terminal both report it:

```text
Field `Pet.taglin` is not defined.
```

## What does not work yet

The plugin only makes queries. It has no mutations and no subscriptions. Each call loads its own data. If each of the 100 pets in a list loads its own details, the app sends 100 requests. A response with a non-null `errors` member counts as failed, even if most of its data is there.

You can't select every field yet. Enums, custom scalars, interfaces, unions and objects without an `id` are missing, and so are arguments that are enums or input objects. The compiler reports an error if you try.

In a few cases, the compiler reports nothing and the page never stops loading. [The reference](./graphql-reference.md#what-does-not-work-yet) lists them, so look there first if that happens to you.
