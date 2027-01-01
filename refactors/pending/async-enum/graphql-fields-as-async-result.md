# Each GraphQL field is `Async<Result<…>>`

This PR makes the GraphQL plugin declare the type `Async<Result<T>>` for every field of a schema, and it rewrites the pets demo so that each selection set handles these enums with `match`. [async-enum-prs.md](./async-enum-prs.md) says how a field whose record changes gives its reader a cell.

## The declared types

The plugin declares `Async<Result<T>>` around the type that it computes today. Every field gets a `to`, also a field without an object, which has none today.

```text
Query.viewer: Person!              field Root.viewer to Async<Result<Person>>
Query.pet(id: ID!): Pet            field Root.pet(id: String) to Async<Result<Option<Pet>>>
Pet.name: String!                  field Pet.name to Async<Result<String>>
Pet.favoritePhrase: String         field Pet.favoritePhrase to Async<Result<Option<String>>>
Pet.nicknames: [String!]!          field Pet.nicknames to Async<Result<Array<String>>>
Person.pets: [Pet!]!               field Person.pets to Async<Result<Array<Pet>>>
```

```rust
// crates/graphql_plugin/src/lib.rs
fn signature<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    field: &'a ObjectField,
) -> Result<(Vec<FieldParameter>, IsoType), UnsupportedType<'a>>;
```

## The store and the function of a field

A cell of the store holds an `Async<Result<unknown>>` in place of a `PromiseWrapper<unknown>`, and one function `read` takes the place of `readScalar`, `readLink` and `readLinks`.

```ts
// crates/graphql_plugin/src/store.ts
type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly write: (value: unknown) => void;
  readonly writeError: (error: unknown) => void;
  readonly clearError: () => void;
};

export const read =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: Async<Result<R>>) => readonly [C, () => void],
    ): readonly [ReadonlyCell<C>, () => void] => …,
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<C>,
      read: (record: C) => T,
    ): ReadonlyCell<T> => …,
  });
```

```ts
// demos/pets/src/__isograph/plugins/graphql/Pet$fields.ts
export const Pet$name = store.read('Pet', 'name', store.value<string>);
export const Pet$potentialBestFriends = store.read('Pet', 'potentialBestFriends', store.list(store.record<import('../../types').Pet>));
```

- A cell is `Async.Pending` until its first write. `write` sets `Ready(Ok(value))`. `writeError` sets `Ready(Err)` on a pending cell. The error that `writeError` receives is not in the cell. `clearError` sets `Pending` on a cell with an error. These are the three functions of today with enum values.
- The record of a field is the value of its cell, with `convert` applied to the value in `Ok`.
- `store.ts` imports `Async` and `Result` from `types.ts`, as it imports `Option` today.
- `fetch.ts` reads the `kind` of a cell where it reads `result` today ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L114-L119)).
- The request of a page does not change. It finds the fields of `Pet` below the arms, because it follows every variant on the same entity ([request.rs](../../../crates/graphql_plugin/src/request.rs#L266-L268)).

## The example

```tsx
export const PetPage = iso(`
  field Root.PetPage(id: String) => {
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
    const pet = useCell(useCell(data).pet);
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

```ts
data: ReadonlyCell<{
  readonly pet: ReadonlyCell<
    | { readonly kind: 'Async.Pending'; readonly value: Record<PropertyKey, never> }
    | {
        readonly kind: 'Async.Ready';
        readonly value:
          | { readonly kind: 'Result.Err'; readonly value: Record<PropertyKey, never> }
          | {
              readonly kind: 'Result.Ok';
              readonly value:
                | { readonly kind: 'Option.None'; readonly value: Record<PropertyKey, never> }
                | {
                    readonly kind: 'Option.Some';
                    readonly value: {
                      readonly PetCard: Pet__PetCard__output_type;
                      readonly loadDetails: () => ItemCleanupPair<Pet__PetDetails__output_type>;
                    };
                  };
            };
      }
  >;
}>;
```

```ts
// before the response
{ kind: 'Async.Pending', value: {} }

// after the response, for Makayla
{
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: { kind: 'Option.Some', value: { PetCard, loadDetails } },
  },
}
```

`PetCard` of Makayla is constructed when the second value arrives.

## What follows

- A field without an object is selected without a selection set, and its cell holds the record: `useCell(useCell(data).name)` is an `Async<Result<string>>`. An arm of a `match` on it could select only fields of `String`.
- `Err` has no payload, so the component does not get the error. The pets demo shows a fixed text for a failed request today.
- No read suspends or throws. `RequestErrorBoundary.tsx` and the `Suspense` elements of `PetsApp.tsx` and `ShowMore.tsx` have nothing to catch, and the PR removes them.

## The files

- `crates/graphql_plugin/src/lib.rs`, `store.ts` and `fetch.ts`, and the tests in `lib.rs` that expect `readScalar` or a target such as `Option<Pet>`.
- `demos/pets/src`: `HomePage.tsx`, `PetCard.tsx`, `PetDetails.tsx`, `PetPage.tsx`, `PetsApp.tsx`, `ShowMore.tsx`, and the generated files.
- `demos/pets/test`: the tests that read `promise` or `result`, or call `readPromise`, read the `kind`.
- `docs-website/docs/plugins/graphql.md`, `docs-website/docs/plugins/graphql-reference.md` and `demos/pets/README.md`. The trait `Plugin` does not change, so `plugin-api.md` does not.

## Not decided

- `HomePage.tsx` and `PetDetails.tsx` select the pets of a list, so they wait for the decision about lists in [async-enum-prs.md](./async-enum-prs.md). This PR cannot land before it, because the plugin changes all fields of a schema together.
- The cell of the store keeps `write`, `writeError` and `clearError`. It is not decided whether the store gets one function that writes an `Async<Result<…>>` value in their place.
- It is not decided where the error that `writeError` receives goes. Today `readPromise` throws it to an error boundary.
