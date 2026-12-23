# Pagination for every connection

Every connection has a field `usePagination`. A page selects what it needs of each row, calls the hook, and renders the rows itself. It calls `fetchMore` when it wants the next page.

## Use a connection

```tsx
// from demos/presidents/src/application/pages/AllTermsPage.tsx, after
export const AllTermsPage = iso(`
  field Root.AllTermsPage(pageSize: PageSize) {
    termsConnection(pageSize) {
      usePagination {
        number
        Card
      }
    }
  }
`)(({ data, parameters: [pageSize] }) => {
  const { usePagination } = data.termsConnection;

  function TermList({ onSelect }: SelectProps) {
    const { results, latest } = usePagination();
    return (
      <>
        <ol className="favorites">
          {results.map(({ number, Card }) => (
            <li key={number}>
              <Card onSelect={onSelect} />
            </li>
          ))}
        </ol>
        <NextPage latest={latest} pageSize={pageSize} />
      </>
    );
  }

  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">All terms</h2>
        <Suspense fallback={<p className="next-page">Loading…</p>}>
          <TermList onSelect={onSelect} />
        </Suspense>
      </main>
    );
  };
});
```

- `results` has the rows of every page, in order. TypeScript infers the type of a row from the selection, so a row here has `number` and `Card`.
- `latest` is the state of the latest request. Once it succeeds, it has `fetchMore`, which is `null` after the last page. Once it fails, it has `retry`.
- `usePagination` suspends until the first page arrives, so `TermList` is a component of its own inside the Suspense boundary.

`NextPage` is an ordinary component of the demo, and any page with a connection can use it. `NearEnd` calls `fetchMore(pageSize)` when the end of the list is near. It is copied from #1664 without a change, and so are the styles of `next-page`.

```tsx
// from demos/presidents/src/application/components/NextPage.tsx, after
export function NextPage({
  latest,
  pageSize,
}: {
  readonly latest: UsePaginationReturnValue<unknown>['latest'];
  readonly pageSize: PageSize;
}) {
  const state = getPromiseState(latest);
  switch (state.kind) {
    case 'Pending':
      return <p className="next-page">Loading…</p>;
    case 'Err':
      return (
        <div className="next-page">
          <p>The page did not load.</p>
          <button type="button" className="step" onClick={state.error.retry}>
            Retry
          </button>
        </div>
      );
    case 'Ok': {
      const { fetchMore } = state.value;
      return fetchMore == null ? null : (
        <NearEnd fetchMore={fetchMore} pageSize={pageSize} />
      );
    }
  }
}
```

`App` loads the page as it loads every other page. This call sends the request for the first ten terms.

```tsx
// from demos/presidents/src/application/App.tsx, in `load`, after
case 'AllTerms':
  return iso(`loadable AllTermsPage`)(brand<PageSize>(10));
```

What the user sees:

- Loading… appears under the heading until the first ten terms arrive.
- The next ten load when the end of the list is near, with Loading… under the list.
- When a later request fails, the terms stay and Retry appears under them. When the first request fails, `usePagination` throws the error to the nearest error boundary and there is no Retry.
- After the last term, nothing appears under the list.

## A new connection

A field returns a function that loads one page. `fetchTermsPage` sends the request and returns `{ edges, pageInfo }`.

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const termsConnection = iso(`
  field Root.termsConnection(pageSize: PageSize) to Connection<Term>
`)(({ parameters: [pageSize] }) => {
  const connection = { loadPage: fetchTermsPage, pageSize };
  return applyDirectly(connection, connection);
});
```

## `Connection<T>`

A `Connection<T>` is a whole list and not one page. Pages, edges and cursors are TypeScript types, so no iso literal mentions them.

```ts
// from demos/presidents/src/data-layer/connection.ts, after
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { UseConnectionSpecPaginationArgs } from '@isograph/react';
import type { PromiseWrapper } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export type Page<TEdge> = {
  readonly edges: ReadonlyArray<TEdge>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: string | null;
  };
};

export type LoadPage<TEdge> = (
  args: UseConnectionSpecPaginationArgs<string | null>,
) => ItemCleanupPair<PromiseWrapper<Page<TEdge>>>;

export type LoadNodes<T> = LoadPage<{ readonly node: T }>;

export type NodeOf<TLoadNodes> =
  TLoadNodes extends LoadNodes<infer T> ? T : never;

export type ConnectionValue<T> = {
  readonly loadPage: LoadNodes<T>;
  readonly pageSize: number;
};

export const Connection = iso(`
  entity Connection<T>
  "A list that loads its pages."
`)<<T>() => ConnectionValue<T>>();
```

## `usePagination`

`field<T> Connection<T>.usePagination to T` exists on every connection. `construct` constructs the fields that all readers selected on a node, and `read` returns those of one reader.

```ts
// from demos/presidents/src/data-layer/usePagination.ts, after
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from '@isograph/react';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  readPromise,
  transpose,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { LoadNodes, LoadPage, NodeOf, Page } from './connection';

type Pages<TRow> = {
  readonly firstPage: PromiseWrapper<Page<TRow>>;
  readonly loadPage: LoadPage<TRow>;
};

/** Constructs each node of the pages that `loadPage` loads. */
const constructNodes =
  <T, C>(
    loadPage: LoadNodes<T>,
    construct: (node: T) => ItemCleanupPair<C>,
  ): LoadPage<C> =>
  (args) => {
    const [page, cancel] = loadPage(args);
    const [rows, dispose] = transpose(
      mapPromiseWrapper(page, ({ edges, pageInfo }) => {
        const [constructed, cleanup] = joinCleanups(
          ...edges.map(({ node }) => construct(node)),
        );
        return [{ edges: constructed, pageInfo }, cleanup] as const;
      }),
    );
    return [
      rows,
      () => {
        dispose();
        cancel();
      },
    ];
  };

const paginationHook = <C, TRow>(
  constructed: Pages<C>,
  read: (row: C) => TRow,
) => {
  const readPage = ({ edges, pageInfo }: Page<C>): Page<TRow> => ({
    edges: edges.map(read),
    pageInfo,
  });
  const firstPage = mapPromiseWrapper(constructed.firstPage, readPage);
  const loadNextPage: LoadPage<TRow> = (args) => {
    const [page, cleanup] = constructed.loadPage(args);
    return [mapPromiseWrapper(page, readPage), cleanup];
  };

  return function usePagination(): UsePaginationReturnValue<TRow> {
    const { edges, pageInfo } = readPromise(firstPage);
    const { results, latest } = useConnectionSpecPagination(
      loadNextPage,
      pageInfo,
    );
    return { results: [...edges, ...results], latest };
  };
};

export const usePagination = iso(`
  field<T> Connection<T>.usePagination to T
`)(({ self: { loadPage, pageSize } }) => {
  type Node = NodeOf<typeof loadPage>;
  const loadPages = <C>(
    construct: (node: Node) => ItemCleanupPair<C>,
  ): ItemCleanupPair<Pages<C>> => {
    const loadRows = constructNodes(loadPage, construct);
    const [firstPage, cleanup] = loadRows({ first: pageSize, after: null });
    return [{ firstPage, loadPage: loadRows }, cleanup];
  };

  return {
    noSelectionSet: () => {
      const [pages, cleanup] = loadPages<Node>((node) => [node, () => {}]);
      return [paginationHook(pages, (node) => node), cleanup];
    },
    mergedSelectionSet: loadPages,
    readerSelectionSet: <C, TRow extends object>(
      constructed: Pages<C>,
      read: (row: C) => TRow,
    ) => paginationHook(constructed, read),
  };
});
```

- The first request starts when the page is constructed, before React renders.
- The later pages belong to the component that calls the hook, through [`useConnectionSpecPagination`](https://github.com/isographlabs/isograph/pull/1663). Unmounting the component disposes them.
- `usePagination` owns its requests. Another field on the connection, such as a total count, would send its own.
- `usePagination` without braces gives whole rows, such as each `Term` with all its data. It needs [a cleanup from `noSelectionSet`](../runtime/no-selection-set-cleanup.md), which cancels its requests.
- A page that selects it both with and without braces sends two requests.
- A package cannot provide a field yet, so `Connection` and `usePagination` are in the project.

## The PR

One PR replaces #1664: the types and `usePagination` above, `termsConnection`, `NextPage`, and the All terms page. It builds on [the cleanup from `noSelectionSet`](../runtime/no-selection-set-cleanup.md) and changes nothing else in the compiler or the runtime. The PR does not use `loadable`.

A small project with this code and two pages that select different fields compiles and type checks. A test loads three pages, fails one and retries it, and checks that every row and every request is disposed, with and without StrictMode. Another test uses it without braces.
