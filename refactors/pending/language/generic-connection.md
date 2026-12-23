# A list for every connection

Every connection has a field `List`. The caller selects what one row shows and renders a row. `List` loads the pages and shows the loading state, Retry and More.

## Use a connection

The All terms page selects `List` on the connection and `Card` on each row. `List` is a component, and its child is a function that renders one row.

```tsx
// from demos/presidents/src/application/pages/AllTermsPage.tsx, after
export const AllTermsPage = iso(`
  field Root.AllTermsPage(pageSize: PageSize) {
    termsConnection(pageSize) {
      List {
        Card
      }
    }
  }
`)(({ data }) => {
  const { List } = data.termsConnection;
  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">All terms</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <List>{({ Card }) => <Card onSelect={onSelect} />}</List>
        </Suspense>
      </main>
    );
  };
});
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
- When a later request fails, the terms stay and Retry appears under them. When the first request fails, `List` throws the error to the nearest error boundary and there is no Retry.
- After the last term, nothing appears under the list.

Another page can show other fields of the same list. TypeScript infers the type of the row from the selection, so this row has only `number` and `yearsInOffice`. This example is not in the PR.

```tsx
termsConnection(pageSize) {
  List {
    number
    yearsInOffice
  }
}

<List>
  {({ number, yearsInOffice }) => (
    <>
      {number}: {yearsInOffice}
    </>
  )}
</List>
```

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
export type Row<TRow> = { readonly cursor: string; readonly node: TRow };

export type Page<TRow> = {
  readonly edges: ReadonlyArray<Row<TRow>>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: string | null;
  };
};

export type LoadPage<TRow> = (
  args: UseConnectionSpecPaginationArgs<string | null>,
) => ItemCleanupPair<PromiseWrapper<Page<TRow>>>;

export type RowOf<TLoadPage> =
  TLoadPage extends LoadPage<infer TRow> ? TRow : never;

export type ConnectionValue<T> = {
  readonly loadPage: LoadPage<T>;
  readonly pageSize: number;
};

export const Connection = iso(`
  entity Connection<T>
  "A list that loads its pages."
`)<<T>() => ConnectionValue<T>>();
```

## `List`

`field<T> Connection<T>.List to T` exists on every connection. `construct` constructs the fields that all readers selected on a row, and `read` returns those of one reader.

```tsx
// from demos/presidents/src/data-layer/List.tsx, after
type Pages<TRow> = {
  readonly firstPage: PromiseWrapper<Page<TRow>>;
  readonly loadPage: LoadPage<TRow>;
};

/** Constructs `T` in each row of the pages that `loadPage` loads. */
const constructRows =
  <T, C>(
    loadPage: LoadPage<T>,
    construct: (row: T) => ItemCleanupPair<C>,
  ): LoadPage<C> =>
  (args) => {
    const [page, cancel] = loadPage(args);
    const [rows, dispose] = transpose(
      mapPromiseWrapper(page, ({ edges, pageInfo }) => {
        const [constructed, cleanup] = joinCleanups(
          ...edges.map(({ cursor, node }): ItemCleanupPair<Row<C>> => {
            const [row, disposeRow] = construct(node);
            return [{ cursor, node: row }, disposeRow];
          }),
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

export const List = iso(`
  field<T> Connection<T>.List to T
`)(({ self: { loadPage, pageSize } }) => ({
  noSelectionSet: () => null,
  mergedSelectionSet: <C,>(
    construct: (row: RowOf<typeof loadPage>) => ItemCleanupPair<C>,
  ): ItemCleanupPair<Pages<C>> => {
    const loadRows = constructRows(loadPage, construct);
    const [firstPage, cleanup] = loadRows({ first: pageSize, after: null });
    return [{ firstPage, loadPage: loadRows }, cleanup];
  },
  readerSelectionSet: <C, TRow extends object>(
    constructed: Pages<C>,
    read: (row: C) => TRow,
  ) => {
    const readPage = ({ edges, pageInfo }: Page<C>): Page<TRow> => ({
      edges: edges.map(({ cursor, node }) => ({ cursor, node: read(node) })),
      pageInfo,
    });
    const firstPage = mapPromiseWrapper(constructed.firstPage, readPage);
    const loadNextPage: LoadPage<TRow> = (args) => {
      const [page, cleanup] = constructed.loadPage(args);
      return [mapPromiseWrapper(page, readPage), cleanup];
    };

    return function ListComponent({
      children,
    }: {
      readonly children: (row: TRow) => ReactNode;
    }) {
      const { edges, pageInfo } = readPromise(firstPage);
      const { results, latest } = useConnectionSpecPagination(
        loadNextPage,
        pageInfo,
      );
      const state = getPromiseState(latest);
      return (
        <>
          <ol className="favorites">
            {[...edges, ...results].map(({ cursor, node }) => (
              <li key={cursor}>{children(node)}</li>
            ))}
          </ol>
          {state.kind === 'Pending' && <p>Loading…</p>}
          {state.kind === 'Err' && (
            <button onClick={state.error.retry}>Retry</button>
          )}
          {state.kind === 'Ok' && state.value.fetchMore != null && (
            <button onClick={() => state.value.fetchMore?.(pageSize)}>More</button>
          )}
        </>
      );
    };
  },
}));
```

- The first request starts when the page is constructed, before React renders. `List` suspends until it arrives, so the page puts a Suspense boundary around it.
- The later pages belong to the component, through [`useConnectionSpecPagination`](https://github.com/isographlabs/isograph/pull/1663). Unmounting the list disposes them.
- `List` owns its requests. Another field on the connection, such as a total count, would send its own.
- The demo loads the next page when the end of the list is near, in place of the button.
- A package cannot provide a field yet, so `Connection` and `List` are in the project.

## The PR

One PR replaces #1664: the types and `List` above, `termsConnection`, and the All terms page. The compiler and the runtime do not change. The PR does not use `loadable`.

A small project with this code and two pages that select different fields compiles and type checks. A test loads three pages, fails one and retries it, and checks that every row and every request is disposed, with and without StrictMode.
