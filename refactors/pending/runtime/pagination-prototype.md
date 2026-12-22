# Pagination in Presidents

## All terms

The proposed All terms tab (`#/terms`) lists all 37 terms in order. Cleveland appears twice, at 22 and 24. Each [Card](../../../demos/presidents/src/application/components/Card.tsx) opens that term in the Gallery. Favorites still lists each person once.

The entrypoint starts the first request for ten terms. When the end of the list comes within a screen, the next ten load. A failed request leaves the earlier cards visible and shows Retry in place of the next page. After the last seven cards arrive, scrolling sends no more requests. Leaving the route disposes the list. Reopening it starts at the first page.

## What the component selects

[Upstream’s connection hook](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts#L257-L363) reads completed fragments while the latest request is pending. In i2 the field owns the list. The component reads one value for the whole list, including the first page.

```tsx
// from demos/presidents/src/application/pages/AllTermsPage.tsx
export const AllTermsPage = iso(`
  field Root.AllTermsPage {
    allTerms(10) {
      number
      Card
    }
  }
`)(({ data }) => {
  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    const page = useValue(data.allTerms);
    return (
      <main>
        <h2>All terms</h2>
        <ol>
          {page.results.map(({ number, Card }) => (
            <li key={number}>
              <Card onSelect={onSelect} />
            </li>
          ))}
        </ol>
        {page.kind === 'Pending' && <p>Loading…</p>}
        {page.kind === 'Failed' && (
          <p>
            The page did not load. <button onClick={page.retry}>Retry</button>
          </p>
        )}
        {page.kind === 'Loaded' && page.fetchMore != null && (
          <NearEnd onNear={page.fetchMore} />
        )}
      </main>
    );
  };
});
```

[App](../../../demos/presidents/src/application/App.tsx) calls ``iso(`entrypoint Root.AllTermsPage`)(null)``. [NearEnd](https://github.com/isographlabs/isograph/blob/879ee3c0c/demos/presidents/src/application/pages/PresidentsPage.tsx#L110-L129) observes the element after the list and disconnects on unmount. Only a loaded page with another cursor mounts the observer.

## What the field publishes

```ts
// from demos/presidents/src/data-layer/paginated.ts
type Pagination<T> = { readonly results: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending' }
  | { readonly kind: 'Loaded'; readonly fetchMore: (() => void) | null }
  | { readonly kind: 'Failed'; readonly error: unknown; readonly retry: () => void }
);

declare const cursorBrand: unique symbol;
type Cursor = string & { readonly [cursorBrand]: true };

type Page<R> = {
  readonly items: ReadonlyArray<R>;
  readonly next: Cursor | null;
};

type LoadPage<R> = (
  after: Cursor | null,
) => ItemCleanupPair<PromiseWrapper<Page<R>>>;
```

The fake endpoint keeps [the prototype’s opaque cursor](https://github.com/isographlabs/isograph/blob/879ee3c0c/demos/presidents/src/data-layer/fakeEndpoint.ts#L317-L347). It answers `/presidents?first=10` and then `/presidents?after=C&first=10`. Each page request has a 10% chance of failure. A null input cursor starts the list. A null output cursor ends it. The endpoint advances the cursor on every nonfinal page.

```ts
// from demos/presidents/src/data-layer/fields.ts
export const allTerms = iso(`
  field Root.allTerms(first: Number) to Term
`)(({ parameters: [first] }) =>
  paginated((after) => fetchTermsPage(first, after)),
);
```

`fetchTermsPage(first: number, after: Cursor | null)` returns an `ItemCleanupPair<PromiseWrapper<Page<Term>>>`. It converts each row with [termFromResponse](../../../demos/presidents/src/data-layer/fields.ts). The list stores its snapshot in memory with [createValue](../../../libs/isograph-runtime/src/value.ts#L7-L26). In addition to the array of resolved rows it holds one current request pair, the page’s `PromiseWrapper` and its cleanup. The wrapper stays private to the list.

- The first snapshot is `{ kind: 'Pending', results: [] }`. Starting another page publishes `Pending` with the same results array.
- Success constructs only the new rows. The field appends them immediately and publishes `Loaded` with a callback for the next cursor, or `fetchMore: null` at the end.
- Failure publishes `Failed` with the same results, the error and a callback that retries the same cursor. This also handles a failed first page.

The list attaches both settlement handlers to `wrapper.promise`. Each calls `set` with a new snapshot. [PromiseWrapper](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L31-L54) updates its own result when the promise settles. That write alone cannot notify [useValue](../../../libs/isograph-react/src/index.ts#L4-L6). The user sees the last page as soon as it arrives, even if there is never another click or scroll.

## Who owns each page?

The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L336-L350) runs `mergedSelectionSet` once and `readerSelectionSet` once per reader. The proposed `paginated<R>(load: LoadPage<R>)` follows [promisedRecords](../../../demos/presidents/src/data-layer/promisedRecord.ts) with these changes.

- `noSelectionSet()` returns `null`, as in [the prototype](https://github.com/isographlabs/isograph/blob/879ee3c0c/demos/presidents/src/data-layer/paginated.ts#L290-L310). A bare selection needs no rows.
- `mergedSelectionSet<C>(construct: (row: R) => ItemCleanupPair<C>)` starts the first request and returns `ItemCleanupPair<Value<Pagination<C>>>`. The list registers each constructed row’s cleanup before publishing that page. The executor owns the returned list cleanup.
- `readerSelectionSet<C, T extends object>(source: Value<Pagination<C>>, read: (row: C) => T)` returns `Pick<Value<Pagination<T>>, 'get' | 'subscribe'>`. It shares the source subscription and caches the projection by snapshot identity so repeated reads return the same object. It applies `read` only to rows added since its last read. The [React hook](../../../libs/isograph-react/src/index.ts) can accept `Pick<Value<T>, 'get' | 'subscribe'>` in place of `Value<T>`. Its body stays unchanged. Only the list writes the value.

Two aliases of the same merged call share one cursor and one request. Independent lists need separate field instances. A change of filters replaces the list. A request cache could share a fetch without sharing pagination progress.

[PR #1194](https://github.com/isographlabs/isograph/pull/1194) splits the first page from later pages. Its [request guard](https://github.com/isographlabs/isograph/blob/879ee3c0c/demos/presidents/src/data-layer/paginated.ts#L196-L211) compares the captured request with the current one. Its [cleanup](https://github.com/isographlabs/isograph/blob/879ee3c0c/demos/presidents/src/data-layer/paginated.ts#L266-L272) leaves that request current. A queued observer callback can therefore start a request after disposal.

Each callback and both settlement handlers check that the captured request pair is still current before doing work. Each request returns a fresh pair. Starting a new page replaces the pair and releases the previous request before notifying subscribers. The list keeps the previous rows and their cleanups. Disposal clears the current pair first, then cancels the request and releases the constructed rows in reverse order. A late response constructs no rows. Calling an old `fetchMore` or `retry` after a new request starts or after disposal sends no request.

## Does this need a reducer?

Version one appends each successful page with `results.concat(items)`. Across four pages the app copies 10 + 20 + 30 earlier row references. It never reconstructs the corresponding cards. Failures and retries append nothing. If another list needs grouping or deduplication, it could supply `append(previous: A, page: ReadonlyArray<T>): A` and an initial `A`. That reducer would process each successful page once. It would leave request ownership and cleanup with the list.
