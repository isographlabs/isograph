# The presidents and terms of the presidents demo are `Async<Result<…>>`

This PR gives the fields of the presidents demo that load a president or a term a type with `Async<Result<…>>`, and it rewrites the components that read them. [async-enum-prs.md](./async-enum-prs.md) says how a field whose record changes gives its reader a cell.

## The fields

These fields of [fields.ts](../../../demos/presidents/src/data-layer/fields.ts) change their type.

```text
PresidentId.fetch    to President       to Async<Result<President>>
PresidentRef.fetch   to President       to Async<Result<President>>
TermId.fetch         to Term            to Async<Result<Term>>
TermRef.fetch        to Term            to Async<Result<Term>>
Root.term            to Option<Term>    to Async<Result<Option<Term>>>
Root.neighbor        to Option<Term>    to Async<Result<Option<Term>>>
Term.predecessor     to Option<Term>    to Async<Result<Option<Term>>>
```

Two functions in `demos/presidents/src/data-layer/latestRecord.ts` take the place of `promisedRecord`.

```ts
export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>>;

export function latestRecord<R>(cell: ReadonlyCell<R>): {
  readonly mergedSelectionSet: <C>(
    construct: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<ReadonlyCell<C>>;
  readonly readerSelectionSet: <C, T>(
    constructed: ReadonlyCell<C>,
    read: (record: C) => T,
  ) => ReadonlyCell<T>;
};
```

- The cell of `loaded` is `Pending` until the promise settles, and then `Ready(Ok(value))` or `Ready(Err(error))`. For a wrapper that has its result, the cell is `Ready` at once.
- The response cache still returns a `PromiseWrapper`. It is no field.
- `PresidentRef.fetch` and `TermRef.fetch` select `when Id { fetch }` as today. The value of that `fetch` is now a cell of the record, and the function passes it to `latestRecord`. For a `Record`, the function passes a cell that is `Ready(Ok(record))`.
- `TermId.fetch` gives `Ready(Err(error))` for an ID without a term, where its promise rejects today.

## The example

```ts
export const term = iso(`
  field Root.term(
    termId: TermId
    cache: ResponseCache @global
  ) to Async<Result<Option<Term>>> @disposable @description(
    "The demo ends with Nixon (37). Looking up 38 returns None."
  )
`)(({ parameters: { termId, cache } }) =>
  logLifetime(`Root.term(${termId})`, () => {
    const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
    return [latestRecord(loaded(wrapper)), cancel];
  }),
);
```

```tsx
export const Card = iso(`
  field Term.Card {
    president {
      match fetch {
        Pending => {}
        Ready => match {
          Err => {}
          Ok => {
            Portrait
            name
            luckyNumber
          }
        }
      }
    }
    id
    yearsInOffice
    luckyNumber
  }
`)(({ data }) => {
  return function CardComponent({ onSelect }: SelectProps) {
    const { president, id, yearsInOffice, luckyNumber } = useCell(data);
    const fetch = useCell(president.fetch);
    if (fetch.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    if (fetch.value.kind === 'Result.Err') {
      return <EmptyFrame>The president did not load.</EmptyFrame>;
    }
    const { Portrait, name } = fetch.value.value;
    …
  };
});
```

## What follows

- Each component that calls `readPromise` or renders `ReadPromiseWrapper` for one of these fields reads the `kind` after `useCell`: `Card.tsx`, `Nameplate.tsx`, `Lineage.tsx`, `Stepper.tsx`, `TimelineRow.tsx`, `GalleryPage.tsx`, `LineagePage.tsx` and `MountRushmorePage.tsx`.
- A selection `when Some { … }` below `term`, `neighbor` or `predecessor` becomes a `match` through `Async`, `Result` and `Option`.
- The `Suspense` elements and error boundaries around these reads have nothing to catch, and the PR removes them.
- `promisedRecord` goes away. `promisedRecords`, `ReadPromiseWrapper.tsx` and `FavoritesPage.tsx` stay as they are, because `Root.presidents` gives a list.

## Not decided

- `Root.presidents` waits for the decision about lists in [async-enum-prs.md](./async-enum-prs.md). Until then it gives a `PromiseWrapper`.
