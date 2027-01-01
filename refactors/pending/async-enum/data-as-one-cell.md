# The `data` of every field is one cell

This change makes the runtime build the `data` of every field as one `ReadonlyCell` whose object is replaced when a value in the field's selection set changes, so that a component calls `useCell(data)` once and reads plain values. It follows the PRs in [async-enum-prs.md](./async-enum-prs.md). Nothing here is built, and no part of it has run.

## The example

```text
field Root.pet(id: String) to Async<Result<Option<Pet>>>
field Pet.age to Async<Result<Number>>
```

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
            age
            PetCard
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const { pet } = useCell(data);
    if (pet.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (pet.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    if (pet.value.value.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { age, PetCard } = pet.value.value.value;
    return (
      <>
        <PetCard />
        <Age age={age} />
      </>
    );
  };
});
```

```ts
data: ReadonlyCell<{
  readonly pet: Async<
    Result<
      Option<{
        readonly age: Async<Result<number>>;
        readonly PetCard: Pet__PetCard__output_type;
      }>
    >
  >;
}>;

// 1. before the response
{ pet: { kind: 'Async.Pending', value: null } }

// 2. after the response, for Makayla
{
  pet: {
    kind: 'Async.Ready',
    value: {
      kind: 'Result.Ok',
      value: {
        kind: 'Option.Some',
        value: {
          age: { kind: 'Async.Ready', value: { kind: 'Result.Ok', value: 11 } },
          PetCard,
        },
      },
    },
  },
}

// 3. after a later response with the age 12
// `data` holds a new object. The four objects from `pet` down to the one that holds `age` are new.
// `PetCard` is the function of object 2.
```

## What the function of a field returns

The function of a field with `to T` returns a `T` or a `ReadonlyCell<T>`, in a pair with a cleanup if the field is `@disposable`. It runs once for each construction of the field.

```ts
export const term = iso(`
  field Root.term(
    termId: TermId
    cache: ResponseCache @global
  ) to Async<Result<Option<Term>>> @disposable
`)(({ parameters: { termId, cache } }) => {
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
  return [loaded(wrapper), cancel]; // loaded returns a ReadonlyCell<Async<Result<Option<Term>>>>
});
```

- A function that computes from its `data` returns `mapCell(data, …)`, because `data.getUnsafe()` gives only the object at the construction.
- `ConstructedField`, `applyDirectly`, `CheckedConstructedField` and `ConstructedOnRecord` go away. The compiler writes the type that a reader gets from the selection set alone.

## What the runtime does

```ts
// libs/isograph-runtime/src/cell.ts
export function createCell<T>(initial: T): Cell<T>;

export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U>;

// libs/isograph-runtime/src/executionPlan.ts
type Reader = (constructedRecord: ConstructedRecord) => ReadonlyCell<unknown>;

function constructLatest(
  records: ReadonlyCell<unknown>,
  constructRecord: (record: unknown) => ItemCleanupPair<ConstructedRecord>,
  selectionSets: ReadonlyArray<Reader>,
): ItemCleanupPair<ReadonlyArray<ReadonlyCell<unknown>>>;
```

- `runPlan` runs the steps in order as today, and no step waits.
- Each selection set has one cell that holds its object. When the value of one of its fields changes, the cell holds a new object, and every other key holds the value that it held before. The `data` of a field is this cell for the field's own selection set.
- The step of a field with `to` passes the cell that its function returned to `constructLatest`, which moves here from the GraphQL plugin ([store.ts](../../../crates/graphql_plugin/src/store.ts#L186-L207)). It runs the field's selection set on the current record.
- For a later record, `constructLatest` runs the selection set on the new record, then sets the cell, and then runs the cleanup of the previous record.
- In a `match`, only the arm of the current variant is constructed. A record of another variant is a later record of the field.
- For a list, the selection set runs on each item, and the reader gets one `ReadonlyArray`. A change in one item gives a new array in which every other item is the object of before. A later list is a later record of the field.
- The value of a nested `fn` is the last value of its steps, which is a cell.
- The runtime does not subscribe to the value of an opaque field and does not read it. The reader gets it as the function returned it.

In the example, the age 12 reaches `data` in these steps.

1. The store sets its cell of the age of Makayla. The function of `Pet.age` returned a cell that maps this cell.
2. The cell of `{ age, PetCard }` holds a new object with the `PetCard` of before.
3. The arms `Some`, `Ok` and `Ready` each give a new `{ kind, value }`.
4. The `data` of `PetPage` holds a new object, and `useCell(data)` renders the component.

## Several changes together

`set` calls each listener before it returns, so each `set` gives one new object in each `data` that contains the value. The GraphQL plugin writes the cells of one response one after the other ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L81-L104)). A `PetCard` whose `name`, `age` and `tagline` change with one response gets three objects. React renders once, with the third. A function that subscribed to `data` itself receives all three.

## The stores

A store caches an error like any other value and knows nothing about results. The cell of the GraphQL store has `write` and no `writeError` or `clearError`. `fetch.ts` writes `Result.Err` with `write`.

## The PRs

No PR changes a core library.

1. `createCell` and `mapCell` are in `@isograph/runtime`. This PR is a behavior-preserving refactor.
2. The stores cache an error as a value. This PR depends on PR 4 of [async-enum-prs.md](./async-enum-prs.md).
3. A variant and the items of a list are kinds of steps. This PR is a behavior-preserving refactor of the execution plan, and it exists only with the first option of the decision about these steps.
4. The function of a field returns its record or a cell, and the runtime builds `data`. This PR depends on all PRs of [async-enum-prs.md](./async-enum-prs.md). The contract changes for all fields together, so it changes the runtime, `typescript_artifacts`, the GraphQL plugin, the test plugin, both demos and the docs.

## The differences from upstream

- Upstream reads the whole selection set of a fragment again from the store after each write. Here only the objects above the changed field are built again, because the runtime has no store.
- Upstream calls the function of a client field again at each read. Here it runs once for each construction, because a function can send a request or create a cell.
- Upstream calls its subscribers once for one response. Here each written field gives one new object.
- Upstream keeps the component of a fragment in a cache, so a read after a change returns the same function. Here a later record constructs its fields again.

## Not decided

- How does the runtime know that a function returned a cell? It tests the value for `subscribe`, or a directive says it, as `@disposable` says that the function returns a pair.
- Which fields are opaque before a syntax for it exists? Every field without `to` is, as its step is today, or none is and the runtime also subscribes to a cell from a field without `to`.
- Does a component that reads an opaque cell, as `ZoomControls` does, call a second `useCell`? If not, the cell, its value and the function that sets it are three fields.
- What is kept when a later record arrives? Nothing is kept today, so a list that gets one more pet constructs every pet again and React mounts each `PetCard` again. Keeping needs a rule for when two records are the same: `Object.is`, the `@id` key or the position.
- What does a call of a `fn` return? `ItemCleanupPair<ReadonlyCell<T>>` changes the type of every `fn`. `ItemCleanupPair<T>` gives the caller no later value.
- Can several calls of `set` give one object? That needs a function in the cell API that groups them.
- How does a step say that its record is a variant or a list, now that its function returns one record? The plan gets a kind of step for each, or `selectVariant` and `selectListMember` stay functions that only the runtime uses.
- What does a cell of the GraphQL store hold before its first write? The store knows `Async.Pending`, or `cell` takes the first value as an argument.
- Is the response cache of the presidents demo a store in this sense? If it keeps a failed response, "Try again" gets the same error.
- Does `@isograph/runtime` export `createCell` and `mapCell`?
