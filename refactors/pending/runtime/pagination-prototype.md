# Pagination in Presidents

## All terms

The proposed All terms tab (`#/terms`) lists all 37 terms in order. Cleveland appears twice, at 22 and 24. Each [Card](../../../demos/presidents/src/application/components/Card.tsx) opens that term in the Gallery. Favorites still lists each person once.

The entrypoint starts the first request for ten terms. When the end of the list comes within a screen, the next ten load. A failed request leaves the earlier cards visible and shows Retry in place of the next page. After the last seven cards arrive, scrolling sends no more requests. Leaving the route disposes the list. Reopening it starts at the first page.

## What the component selects

[Upstream’s connection hook](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts#L257-L363) reads completed fragments while the latest request is pending. In i2 the field owns the list. The component reads one value for the whole list, including the first page.

```tsx
// from demos/presidents/src/application/pages/AllTermsPage.tsx
export const AllTermsPage = iso(`
  field Root.AllTermsPage
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    allTerms(10) {
      number
      Card
    }
  }
`)(({ data }) => {
  log('constructing', 'Root.AllTermsPage');
  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    const page = useValue(data.allTerms);
    return (
      <main>
        <h2 className="headline">All terms</h2>
        {page.results.length > 0 && (
          <ol className="favorites">
            {page.results.map(({ number, Card }) => (
              <li key={number}>
                <Card onSelect={onSelect} />
              </li>
            ))}
          </ol>
        )}
        {page.kind === 'Pending' && <p className="next-page">Loading…</p>}
        {page.kind === 'Failed' && (
          <div className="next-page">
            <p>The page did not load.</p>
            <button type="button" className="step" onClick={page.retry}>
              Retry
            </button>
          </div>
        )}
        {page.kind === 'Loaded' && page.fetchMore != null && (
          <NearEnd onNear={page.fetchMore} />
        )}
      </main>
    );
  };
});
```

`NearEnd` observes an element after the list and calls `onNear` when that element is within 600 pixels of the visible part of the page. Only a loaded page with another cursor mounts it.

## How does `@isograph/react` make the requests?

`createRequests` makes one request at a time and keeps the results in memory with [createValue](../../../libs/isograph-runtime/src/value.ts). It knows nothing about pages. Each request’s value stays separate.

```ts
// from libs/isograph-react/src/requests.ts
/** Each call starts a new request. */
type StartRequest<T> = () => ItemCleanupPair<PromiseWrapper<T>>;

/**
 * Requests made one after another. `values` holds the value of each request
 * that succeeded, oldest first. `latest` is the request that is still in
 * flight or that failed.
 */
export type Requests<T> = { readonly values: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending'; readonly latest: PromiseWrapper<T> }
  | {
      readonly kind: 'Loaded';
      readonly fetchMore: (startRequest: StartRequest<T>) => void;
    }
  | {
      readonly kind: 'Failed';
      readonly latest: PromiseWrapper<T>;
      readonly retry: () => void;
    }
);

/**
 * Starts the first request. A `fetchMore` or `retry` from an earlier state
 * does nothing. The cleanup disposes every request.
 */
export function createRequests<T>(
  startFirst: StartRequest<T>,
): ItemCleanupPair<Pick<Value<Requests<T>>, 'get' | 'subscribe'>> {
  // ...
}
```

- The value is `Pending` from the start. `latest` is the wrapper of the request in flight.
- A request that succeeds adds its value to `values` and publishes `Loaded`. `fetchMore` takes the function that starts the next request.
- A request that fails publishes `Failed` with the earlier values. `retry` starts the same request again and disposes the failed one.

[PromiseWrapper](../../../libs/isograph-runtime/src/PromiseWrapper.ts) updates its own result when the promise settles, but that write cannot notify [useValue](../../../libs/isograph-react/src/index.ts). `createRequests` publishes a new state when the promise settles, so the reader shows the page without another click or scroll.

The list owns the cleanup of every request that succeeded and of the latest one. The cleanup of the list runs them in reverse order. A `fetchMore` or `retry` from an earlier state does nothing, and neither does any callback after the cleanup.

## How do requests become pages?

`paginated` concatenates the values and looks at the cursor of the last page. A field returns it.

```ts
// from libs/isograph-react/src/paginated.ts
export type Page<T> = {
  readonly items: ReadonlyArray<T>;
  /** The cursor of the next page. Null on the last page. */
  readonly next: string | null;
};

export type Pagination<T> = { readonly results: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending' }
  | {
      readonly kind: 'Loaded';
      /** Null after the last page. */
      readonly fetchMore: (() => void) | null;
    }
  | { readonly kind: 'Failed'; readonly retry: () => void }
);
```

```ts
// from demos/presidents/src/data-layer/fields.ts
export const allTerms = iso(`
  field Root.allTerms(first: Number) to Term
  "Each request returns the terms after the previous page."
`)(({ parameters: [first] }) => {
  log('constructing', `Root.allTerms(${first})`);
  return paginated((after) => {
    const [wrapper, cancel] = fetchPage(first, after);
    return [
      mapPromiseWrapper(wrapper, ({ items, next }) => ({
        items: items.map(termFromResponse),
        next,
      })),
      cancel,
    ];
  });
});
```

- `noSelectionSet` returns `null`. A bare selection needs no rows.
- `mergedSelectionSet` starts the first request. Each page constructs only its own rows, with [transpose](../../../libs/isograph-runtime/src/PromiseWrapper.ts), and the page’s cleanup disposes those rows and cancels its request.
- `readerSelectionSet` maps the rows to the reader’s object. It returns the same object until the list changes, which [useSyncExternalStore](https://react.dev/reference/react/useSyncExternalStore) requires.

Two aliases of the same merged call share one cursor and one request. Independent lists need separate field instances. A change of filters replaces the list.

The [endpoint](../../../demos/presidents/src/data-layer/fakeEndpoint.ts) answers `/presidents?first=10` and then `/presidents?after=10&first=10`. One page request in ten fails. A null cursor in the request starts the list, and a null cursor in the response ends it.
