# Pagination

A field makes one request at a time and gives its readers a cell with the separate results. `useOneRequestInFlight` reads that cell. The pagination hooks call `useOneRequestInFlight`, join the results into one list and work out the arguments of the next request.

## All terms in Presidents

The All terms tab (`#/terms`) lists all 37 terms in order. Cleveland appears twice, at 22 and 24. Each [Card](../../../demos/presidents/src/application/components/Card.tsx) opens that term in the Gallery. Favorites still lists each person once.

[App](../../../demos/presidents/src/application/App.tsx) calls the entrypoint with `brand<PageSize>(10)`, which starts the first request for ten terms. When the end of the list is within 600 pixels of the visible part of the page, the next ten load. A failed request leaves the earlier cards visible and shows the error with Retry. After the last seven cards arrive, scrolling sends no more requests. Leaving the route disposes the list. Reopening it starts at the first page.

```tsx
// from demos/presidents/src/application/pages/AllTermsPage.tsx
export const AllTermsPage = iso(`
  field Root.AllTermsPage(pageSize: PageSize)
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    allTerms(pageSize) {
      number
      Card
    }
  }
`)(({ data, parameters: [pageSize] }) => {
  log('constructing', `Root.AllTermsPage(${pageSize})`);
  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    const page = useConnectionSpecPagination(data.allTerms);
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
            <p>{String(page.error)}</p>
            <button type="button" className="step" onClick={page.retry}>
              Retry
            </button>
          </div>
        )}
        {page.kind === 'HasMoreRecords' && (
          <NearEnd fetchMore={page.fetchMore} pageSize={pageSize} />
        )}
      </main>
    );
  };
});

/** Fetches more when the end of the list is within 600px of the screen. */
function NearEnd({
  fetchMore,
  pageSize,
}: {
  readonly fetchMore: (count: number) => void;
  readonly pageSize: PageSize;
}) {
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const element = end.current;
    if (element == null) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) fetchMore(pageSize);
      },
      // The margin extends only the root, so the root must be the element
      // that scrolls.
      { root: element.closest('.page'), rootMargin: '0px 0px 600px 0px' },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [fetchMore, pageSize]);
  return <div ref={end} className="next-page" />;
}
```

```ts
// from demos/presidents/src/data-layer/fields.ts
export const allTerms = iso(`
  field Root.allTerms(pageSize: PageSize) to Term
  "Each request returns the terms after the previous page."
`)(({ parameters: [pageSize] }) => {
  log('constructing', `Root.allTerms(${pageSize})`);
  return paginated(
    (args: UseConnectionSpecPaginationArgs) => {
      const [wrapper, cancel] = fetchPage(args);
      return [
        mapPromiseWrapper(wrapper, ({ edges, pageInfo }) => ({
          edges: edges.map(termFromResponse),
          pageInfo,
        })),
        cancel,
      ];
    },
    { first: pageSize, after: null },
  );
});
```

## One request at a time

`createRequests` keeps the list in memory with [createCell](../../../libs/isograph-runtime/src/cell.ts). It knows nothing about pages. After each success it offers `fetchMore`, and each request’s value stays separate.

```ts
// from libs/isograph-react/src/requests.ts
/**
 * Requests made one after another. `values` holds the value of each request
 * that succeeded, oldest first. `latest` is the request that is still in
 * flight or that failed.
 */
export type Requests<T, TArgs> = { readonly values: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending'; readonly latest: PromiseWrapper<T> }
  | { readonly kind: 'Loaded'; readonly fetchMore: (args: TArgs) => void }
  | {
      readonly kind: 'Failed';
      readonly latest: PromiseWrapper<T>;
      readonly error: unknown;
      readonly retry: () => void;
    }
);

/**
 * Starts the first request. A `fetchMore` or `retry` from an earlier state
 * does nothing. The cleanup disposes every request.
 */
export function createRequests<T, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<T>>,
  firstArgs: NoInfer<TArgs>,
): ItemCleanupPair<ReadonlyCell<Requests<T, TArgs>>> {
  let owned: ReadonlyArray<ItemCleanupPair<PromiseWrapper<T>>> = [];

  function start(
    previous: typeof owned,
    values: ReadonlyArray<T>,
    args: TArgs,
  ): Requests<T, TArgs> {
    const request = load(args);
    const [latest, cleanup] = request;
    owned = [...previous, request];
    const isCurrent = () => owned.at(-1) === request;

    latest.promise.then(
      (value) => {
        if (!isCurrent()) return;
        const loaded = [...values, value];
        state.set({
          kind: 'Loaded',
          values: loaded,
          fetchMore(nextArgs) {
            if (!isCurrent()) return;
            state.set(start(owned, loaded, nextArgs));
          },
        });
      },
      (error: unknown) => {
        if (!isCurrent()) return;
        state.set({
          kind: 'Failed',
          values,
          latest,
          error,
          retry() {
            if (!isCurrent()) return;
            const pending = start(previous, values, args);
            cleanup();
            state.set(pending);
          },
        });
      },
    );
    return { kind: 'Pending', values, latest };
  }

  const state = createCell(start([], [], firstArgs));
  return [
    state,
    () => {
      const [, cleanup] = joinCleanups(...owned);
      owned = [];
      cleanup();
    },
  ];
}

export function useOneRequestInFlight<T, TArgs>(
  requests: ReadonlyCell<Requests<T, TArgs>>,
): Requests<T, TArgs> {
  return useCell(requests);
}
```

- The cell starts as `Pending`. `latest` is the wrapper of the request in flight.
- A request that succeeds adds its value to `values` and publishes `Loaded`. `fetchMore` takes the arguments of the next request.
- A request that fails publishes `Failed` with the earlier values and the error. `retry` calls `load` with the same arguments and disposes the failed request.

[PromiseWrapper](../../../libs/isograph-runtime/src/PromiseWrapper.ts) updates its own result when the promise settles, but that write cannot notify [useCell](../../../libs/isograph-react/src/useCell.ts). `createRequests` publishes a new state when the promise settles, so the reader shows the page without another click or scroll.

The list owns the cleanup of every request that succeeded and of the latest one. The cleanup of the list runs them in reverse order. A `fetchMore` or `retry` from an earlier state does nothing, and a request that settles after the cleanup changes nothing.

## From requests to one list

Both pagination hooks call `usePages`, which the package does not export. It joins the rows of every page into `results` and returns the `Pending` and `Failed` states. Each hook supplies a function for the state after a success, because only that state depends on the kind of pagination.

```ts
// from libs/isograph-react/src/usePages.ts
export type PendingOrFailed<T> = { readonly results: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending' }
  | {
      readonly kind: 'Failed';
      readonly error: unknown;
      readonly retry: () => void;
    }
);

/**
 * Joins the pages into one list. `whenLoaded` must be the same function on
 * every render. The result stays the same object until the requests change.
 */
export function usePages<T, TPageInfo, TArgs, TLoaded>(
  requests: ReadonlyCell<Requests<Page<T, TPageInfo>, TArgs>>,
  whenLoaded: (
    results: ReadonlyArray<T>,
    fetchMore: (args: TArgs) => void,
    lastPage: Page<T, TPageInfo> | undefined,
  ) => TLoaded,
): PendingOrFailed<T> | TLoaded {
  const state = useOneRequestInFlight(requests);
  const { values } = state;
  const results = useMemo(() => values.flatMap(({ edges }) => edges), [values]);
  return useMemo(() => {
    switch (state.kind) {
      case 'Pending':
        return { kind: 'Pending', results };
      case 'Failed':
        return {
          kind: 'Failed',
          results,
          error: state.error,
          retry: state.retry,
        };
      case 'Loaded':
        return whenLoaded(results, state.fetchMore, state.values.at(-1));
    }
  }, [state, results, whenLoaded]);
}
```

The hooks return the same object, with the same `fetchMore`, until the requests change. An effect that depends on `fetchMore` does not run again when the parent renders.

## Pages with a cursor

```ts
// from libs/isograph-react/src/useConnectionSpecPagination.ts
export type PageInfo = {
  readonly hasNextPage: boolean;
  readonly endCursor: string | null;
};

export type UseConnectionSpecPaginationArgs = {
  readonly first: number;
  readonly after: string | null;
};

type LoadedConnection<T> = { readonly results: ReadonlyArray<T> } & (
  | {
      readonly kind: 'HasMoreRecords';
      readonly fetchMore: (count: number) => void;
    }
  | { readonly kind: 'NoMoreRecords' }
);

export type UsePaginationReturnValue<T> =
  | PendingOrFailed<T>
  | LoadedConnection<T>;

export function useConnectionSpecPagination<T>(
  requests: ReadonlyCell<
    Requests<Page<T, PageInfo>, UseConnectionSpecPaginationArgs>
  >,
): UsePaginationReturnValue<T> {
  return usePages(requests, loadedConnection<T>);
}

function loadedConnection<T>(
  results: ReadonlyArray<T>,
  fetchMore: (args: UseConnectionSpecPaginationArgs) => void,
  lastPage: Page<T, PageInfo> | undefined,
): LoadedConnection<T> {
  const pageInfo = lastPage?.pageInfo;
  return pageInfo?.hasNextPage === true
    ? {
        kind: 'HasMoreRecords',
        results,
        fetchMore: (count) =>
          fetchMore({ first: count, after: pageInfo.endCursor }),
      }
    : { kind: 'NoMoreRecords', results };
}
```

After a success the hook looks at `pageInfo` on the last page. If there is a next page, `fetchMore(count)` requests `{ first: count, after: endCursor }`.

## Pages with skip and limit

```ts
// from libs/isograph-react/src/useSkipLimitPagination.ts
export type UseSkipLimitPaginationArgs = {
  readonly skip: number;
  readonly limit: number;
};

type LoadedRows<T> = {
  readonly kind: 'Complete';
  readonly results: ReadonlyArray<T>;
  readonly fetchMore: (count: number) => void;
};

export type UseSkipLimitReturnValue<T> = PendingOrFailed<T> | LoadedRows<T>;

/** The first request must skip no rows. */
export function useSkipLimitPagination<T>(
  requests: ReadonlyCell<
    Requests<Page<T, unknown>, UseSkipLimitPaginationArgs>
  >,
): UseSkipLimitReturnValue<T> {
  return usePages(requests, loadedRows<T>);
}

function loadedRows<T>(
  results: ReadonlyArray<T>,
  fetchMore: (args: UseSkipLimitPaginationArgs) => void,
): LoadedRows<T> {
  return {
    kind: 'Complete',
    results,
    fetchMore: (count) => fetchMore({ skip: results.length, limit: count }),
  };
}
```

`fetchMore(count)` requests `{ skip: results.length, limit: count }`. The hook ignores `pageInfo` and cannot tell which page is the last, so it always offers `fetchMore` after a success.

## What does the field return?

`paginated` constructs the selected fields on each row and returns the cell to the readers. The pages stay separate.

```ts
// from libs/isograph-react/src/paginated.ts
export type Page<T, TPageInfo> = {
  readonly edges: ReadonlyArray<T>;
  readonly pageInfo: TPageInfo;
};

/** What a field returns to give its readers a list of pages. */
export const paginated = <R, TPageInfo, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<Page<R, TPageInfo>>>,
  firstArgs: NoInfer<TArgs>,
) => ({
  noSelectionSet: () => null,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    createRequests(
      (args: TArgs): ItemCleanupPair<PromiseWrapper<Page<C, TPageInfo>>> => {
        const [wrapper, cancel] = load(args);
        const [page, dispose] = transpose(
          mapPromiseWrapper(wrapper, ({ edges, pageInfo }) => {
            const [constructed, cleanup] = joinCleanups(
              ...edges.map(construct),
            );
            return [{ edges: constructed, pageInfo }, cleanup] as const;
          }),
        );
        const [, cleanup] = joinCleanups([null, cancel], [null, dispose]);
        return [page, cleanup];
      },
      firstArgs,
    ),
  readerSelectionSet: <C, T extends object>(
    constructed: ReadonlyCell<Requests<Page<C, TPageInfo>, TArgs>>,
    read: (record: C) => T,
  ): ReadonlyCell<Requests<Page<T, TPageInfo>, TArgs>> => {
    const pages = new WeakMap<Page<C, TPageInfo>, Page<T, TPageInfo>>();
    function readPage(page: Page<C, TPageInfo>): Page<T, TPageInfo> {
      const existing = pages.get(page);
      if (existing != null) return existing;
      const created = {
        edges: page.edges.map((record) => read(record)),
        pageInfo: page.pageInfo,
      };
      pages.set(page, created);
      return created;
    }

    let values: ReadonlyArray<Page<T, TPageInfo>> = [];
    return mapCell(constructed, (state) => {
      if (state.values.length > values.length) {
        values = state.values.map(readPage);
      }
      switch (state.kind) {
        case 'Loaded':
          return { ...state, values };
        case 'Pending':
        case 'Failed':
          return {
            ...state,
            values,
            latest: mapPromiseWrapper(state.latest, readPage),
          };
      }
    });
  },
});

/** `get` returns the same object until `source` changes. */
function mapCell<T, U>(
  source: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U> {
  let last: { readonly from: T; readonly to: U } | null = null;
  return {
    subscribe: source.subscribe,
    get() {
      const from = source.get();
      if (last == null || !Object.is(last.from, from)) {
        last = { from, to: f(from) };
      }
      return last.to;
    },
  };
}
```

- `noSelectionSet` returns `null`. A bare selection needs no rows.
- `mergedSelectionSet` calls `createRequests`. Each page constructs only its own rows, with [transpose](../../../libs/isograph-runtime/src/PromiseWrapper.ts), and the page’s cleanup disposes those rows and cancels its request.
- `readerSelectionSet` calls `read` once per row. The page and row objects stay the same when another page arrives, and `latest` resolves to the page object that `values` receives. The cell returns the same object until the list changes, which [useSyncExternalStore](https://react.dev/reference/react/useSyncExternalStore) requires. A component gets a `ReadonlyCell`, so it cannot replace the rows.

Two aliases of the same merged call share one list. Independent lists need separate field instances. A change of filters replaces the list.

## How does this differ from upstream?

[useConnectionSpecPagination](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts) and [useSkipLimitPagination](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/loadable-hooks/useSkipLimitPagination.ts) each contain a copy of the code that makes requests, keeps their results and subscribes to them. They differ in the arguments and in how they find the next page. The hooks in i2 keep the names, the arguments, the kinds other than `Failed`, and `fetchMore(count)`.

- Both hooks read their requests through `useOneRequestInFlight` and share `usePages`. A caller can use `useOneRequestInFlight` directly for requests that are not pages.
- Upstream keeps the list in the component’s state. In i2 the field owns the list in a cell.
- Upstream starts with no request and accepts an initial state. In i2 the field starts the first request.
- Upstream throws the error of a failed request. In i2 the hooks return `Failed` with the earlier results, the error and `retry`.
- Upstream’s `Pending` contains the pending fragment. In i2 the promise wrapper of the request in flight is on the result of `useOneRequestInFlight`.
- Upstream’s skip and limit hook accepts an array of rows for each page. In i2 both hooks accept `{ edges, pageInfo }`, so `paginated` works for both.
