# The pagination hooks take a cell of an `Async<Result<…>>`

This PR changes the three pagination hooks of `@isograph/react` so that `load` returns a cell of an `Async<Result<T>>` value in place of a `PromiseWrapper<T>`, and `latest` is such a value. It also changes `Root.presidentsConnection` and the timeline page of the presidents demo, which are the only callers. The hooks are a core library, so the owner approves every change.

## The signatures

```ts
// libs/isograph-react/src/useOneRequestInFlight.ts
export type AsyncResult<T, E = unknown> =
  | { readonly kind: 'Async.Pending'; readonly value: unknown }
  | {
      readonly kind: 'Async.Ready';
      readonly value:
        | { readonly kind: 'Result.Err'; readonly value: E }
        | { readonly kind: 'Result.Ok'; readonly value: T };
    };

export type Requests<T, TArgs extends ReadonlyArray<unknown>> = {
  readonly values: ReadonlyArray<T>;
  readonly requestId: number;
  readonly latest: AsyncResult<
    { readonly value: T | null; readonly fetchMore: (...args: TArgs) => void },
    { readonly error: unknown; readonly retry: () => void }
  >;
};

export function useOneRequestInFlight<T, TArgs extends ReadonlyArray<unknown>>(
  load: (...args: TArgs) => ItemCleanupPair<ReadonlyCell<AsyncResult<T>>>,
): Requests<T, TArgs>;
```

```ts
// libs/isograph-react/src/useConnectionSpecPagination.ts
export type UsePaginationReturnValue<TEdge> = {
  readonly results: ReadonlyArray<TEdge>;
  readonly requestId: number;
  readonly latest: AsyncResult<
    { readonly fetchMore: ((count: number) => void) | null },
    { readonly error: unknown; readonly retry: () => void }
  >;
};

export function useConnectionSpecPagination<TEdge, TCursor>(
  load: (
    first: number,
    after: TCursor,
  ) => ItemCleanupPair<ReadonlyCell<AsyncResult<Connection<TEdge, TCursor>>>>,
  firstPage: Connection<TEdge, TCursor>,
): UsePaginationReturnValue<TEdge>;
```

```ts
// libs/isograph-react/src/useSkipLimitPagination.ts
export function useSkipLimitPagination<TItem>(
  load: (
    skip: number,
    limit: number,
  ) => ItemCleanupPair<ReadonlyCell<AsyncResult<ReadonlyArray<TItem>>>>,
  firstPage: ReadonlyArray<TItem>,
): UsePaginationReturnValue<TItem>;
```

- `AsyncResult` is a type of the library, because the library cannot import the `Async` and the `Result` of a project's `types.ts`. A value of the project's `Async<Result<T>>` and the value of a `match` through both enums are assignable to it.
- A hook subscribes to the cell of its latest request, where it waits for `wrapper.promise` today ([useOneRequestInFlight.ts](../../../libs/isograph-react/src/useOneRequestInFlight.ts#L86)).
- `latest` is a plain value. The hook renders its component again when the value changes.

## The example

```tsx
export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number) {
    firstPage: match presidentsConnection(pageSize, Option.None) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          edges { node { id, TimelineRow } }
          pageInfo { hasNextPage, endCursor }
        }
      }
    }
    loadMoreTerms: fn(after: Option<Cursor>) => match presidentsConnection(
      pageSize
      after
    ) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          edges { node { id, TimelineRow } }
          pageInfo { hasNextPage, endCursor }
        }
      }
    }
  }
`)(({ data, parameters: { pageSize } }) => {
  function TermList({ firstPage, onSelect }: TermListProps) {
    const { loadMoreTerms } = useCell(data);
    const loadPage = useCallback(
      (_first: number, after: Option<Cursor>) => loadMoreTerms(after),
      [loadMoreTerms],
    );
    const { results, latest } = useConnectionSpecPagination(loadPage, firstPage);
    …
    if (latest.kind === 'Async.Pending') {
      return <p className="next-page">Loading…</p>;
    }
    if (latest.value.kind === 'Result.Err') {
      return (
        <button type="button" onClick={latest.value.value.retry}>
          Retry
        </button>
      );
    }
    const { fetchMore } = latest.value.value;
    …
  }

  return function TimelinePageComponent({ onSelect }: SelectProps) {
    const firstPage = useCell(useCell(data).firstPage);
    if (firstPage.kind === 'Async.Pending') {
      return <p className="next-page">Loading…</p>;
    }
    if (firstPage.value.kind === 'Result.Err') {
      return <p>The page did not load.</p>;
    }
    return <TermList firstPage={firstPage.value.value} onSelect={onSelect} />;
  };
});
```

`Root.presidentsConnection` gets the type `to Async<Result<Connection<Term>>>` and returns `latestRecord(loaded(wrapper))`, as the fields in [presidents-fields-as-async-result.md](./presidents-fields-as-async-result.md) do.

## The files

- `libs/isograph-react/src/useOneRequestInFlight.ts`, `useConnectionSpecPagination.ts`, `useSkipLimitPagination.ts` and `index.ts`, and their three tests in `libs/isograph-react/test`.
- `demos/presidents/src/data-layer/fields.ts` and `demos/presidents/src/application/pages/TimelinePage.tsx`.
- `demos/presidents/test/connection.test.ts` and `demos/presidents/test/generatedPlan.test.ts`, which await the promise of a page today.
- `docs-website/docs/pagination.md`.

## Not decided

- The arm `Err => {}` gives `{}`, so the timeline page no longer shows the text of the error, which it shows today ([TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L76)). To keep the text, the demo declares a field on every type that returns its record, such as `field<T> T.itself`, and the arm is `Err => { error: itself }`.
- The name `AsyncResult` and its place in `@isograph/react` are a proposal.
