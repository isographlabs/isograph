# Each GraphQL field is `Async<Result<…>>`

This PR makes the GraphQL plugin declare the type `Async<Result<T>>` for every field of a schema that is not a list of objects, and it rewrites the pets demo so that each selection set handles these enums with `match`. [async-enum-prs.md](../../pending/async-enum/async-enum-prs.md) says how a field whose record changes gives its reader a cell.

## The declared types

Every field gets a `to`, also a field without an object.

```text
Query.viewer: Person!              field Root.viewer to Async<Result<Person>>
Query.pet(id: ID!): Pet            field Root.pet(id: String) to Async<Result<Option<Pet>>>
Pet.name: String!                  field Pet.name to Async<Result<String>>
Pet.favoritePhrase: String         field Pet.favoritePhrase to Async<Result<Option<String>>>
Pet.nicknames: [String!]!          field Pet.nicknames to Async<Result<Array<String>>>
Person.pets: [Pet!]!               field Person.pets to Pet
```

A list of objects keeps the object as its target for now, and its selection set is on each object, such as `pets { id, PetCard }`. Its value is a cell of `Async<Result<ReadonlyArray<…>>>`, so the component handles these enums, and the literal does not.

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

A cell of the store holds an `Async<Result<unknown>>`. The function `readField` is for every field that is not a list of objects, and `readLinks` is for a list of objects.

```ts
// crates/graphql_plugin/src/store.ts
type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly write: (value: unknown) => void;
  readonly writeError: () => void;
  readonly clearError: () => void;
};

// crates/graphql_plugin/src/readField.ts
export const readField: <T>(type: string, field: string, convert: Convert<T>) => (input: Input) => {
  mergedSelectionSet: <C>(
    construct: (record: Async<Result<T>>) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<ReadonlyCell<C>>;
  readerSelectionSet: <C, U>(
    constructed: ReadonlyCell<C>,
    read: (record: C) => U,
  ) => ReadonlyCell<U>;
};

// crates/graphql_plugin/src/readLinks.ts
export const readLinks: <R>(type: string, field: string, convert: Convert<R>) => (input: Input) => {
  mergedSelectionSet: <C>(
    construct: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<ReadonlyCell<Async<Result<ReadonlyArray<C>>>>>;
  readerSelectionSet: <C, T>(
    constructed: ReadonlyCell<Async<Result<ReadonlyArray<C>>>>,
    read: (record: C) => T,
  ) => ReadonlyCell<Async<Result<ReadonlyArray<T>>>>;
};
```

Each field has a generated file of its own.

```ts
// demos/pets/src/__isograph/plugins/graphql/entities/Pet/fields/name.ts
export const Pet$name = readField('Pet', 'name', (value) => value as string);
```

- A cell is `Async.Pending` until its first write. `write` sets `Ready(Ok(value))`. `writeError` sets `Ready(Err)` on a pending cell. `clearError` sets `Pending` on a cell with an error.
- The record of a field is the value of its cell, with `convert` applied to the value in `Ok`.
- Only a failed request leads to `writeError`. An exception that an author's function throws while the response is written is an unhandled rejection.
- The request of a page finds the fields of `Pet` below the arms, because it follows every variant on the same entity ([request.rs](../../../crates/graphql_plugin/src/request.rs#L281-L283)).

## The example

```tsx
export const PetPage = iso(`
  field Root.PetPage(id: String) {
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
- `Err` has no payload, so the component does not get the error. The pets demo shows a fixed text for a failed request.
- No read of a GraphQL field suspends or throws. `RequestErrorBoundary.tsx` and the `Suspense` elements of `PetsApp.tsx` and `ShowMore.tsx` have nothing to catch, and the PR removes them.
- `HomePage.tsx` selects the six pets one by one, each with an alias and a `match`, and `PetDetails.tsx` selects no friends of the pet. Neither selects a list of objects.
