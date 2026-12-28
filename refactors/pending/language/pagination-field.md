# A pagination hook without a function on `self`

This doc answers a question. Nothing in it is approved. It replaces the rejected design in [generic-connection.md](../../past/language/generic-connection.md).

## How a page loads more

The hook returns `results`, the rows of every page so far, and `latest`, the state of the latest request. When that request has succeeded, `latest` holds `fetchMore`. A click on the button calls it:

```tsx
function TermList() {
  const { useAllTerms } = useCell(data);
  const { results, latest } = useAllTerms();
  const state = getPromiseState(latest);
  const fetchMore = state.kind === 'Ok' ? state.value.fetchMore : null;
  return (
    <>
      <ol>
        {results.map(({ number, Card }) => (
          <li key={number}>
            <Card />
          </li>
        ))}
      </ol>
      {state.kind === 'Pending' && <p>Loading…</p>}
      {state.kind === 'Err' && (
        <button onClick={state.error.retry}>Retry</button>
      )}
      {fetchMore != null && (
        <button onClick={() => fetchMore(10)}>Load more</button>
      )}
    </>
  );
}
```

- `fetchMore(10)` loads the next 10 rows. They appear at the end of `results`.
- While they load, `fetchMore` is `null` and the button is gone, so a second click cannot start a second request.
- After the last page, the button stays away.

This part is the same today. Only the first two lines differ, because the page passes both parts to the hook itself. `loadMoreTerms` takes only the cursor, so the page wraps it:

```tsx
const { loadMoreTerms, firstPage } = useCell(data);
const loadPage = useCallback(
  (_first: number, after: Option<Cursor>) => loadMoreTerms(after),
  [loadMoreTerms],
);
const { results, latest } = useConnectionSpecPagination(
  loadPage,
  readPromise(firstPage),
);
```

The rest of this doc is about those lines: how a field can give the page a ready hook.

## Summary

- For a list that loads over REST, nothing is missing. A field can give its reader a pagination hook today, with no change of the language and nothing on `self`. The code below ran in the demo before `fn` and before `data` was a cell. In the form below it compiles and typechecks there.
- A field that puts the caller's selection set into its own selection set would replace most of the TypeScript in that code. A GraphQL list cannot work without it.
- Neither gives one field that works for every list. For that, the field has to receive the function that loads a page. That also works today, but it makes each page longer.

## What works today

The page selects what it needs of each row, once:

```tsx
// from demos/presidents/src/application/pages/TimelinePage.tsx, after
export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number) {
    useAllTerms(pageSize) {
      number
      Card
    }
  }
`)(({ data }) => {
  function TermList({ onSelect }: SelectProps) {
    const { useAllTerms } = useCell(data);
    const { results, latest } = useAllTerms();
    // `results` has `{ number, Card }` for each row of every page
```

The list has one field, which says how to load a page:

```ts
// from demos/presidents/src/data-layer/useAllTerms.ts, after
import { brand } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Cursor, Option } from '../__isograph/types';
import { paginated } from './paginated';

const start = brand<Option<Cursor>>({ kind: 'Option.None', value: null });

export const useAllTerms = iso(`
  field Root.useAllTerms(pageSize: Number) to Term {
    loadPage: fn(first: Number, after: Option<Cursor>) => presidentsConnection(first, after) {
      edges {
        node
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`)(({ data, parameters: { pageSize } }) =>
  paginated(data.getUnsafe().loadPage, pageSize, start),
);
```

Two things make this work:

- The field is declared `to Term`, so the runtime gives it `construct`, a function that constructs the caller's selections on one `Term`. The field can call it whenever a page arrives.
- `loadPage` comes from the field's own selection set. In the rejected design it was on `self`, because the field was on `Connection<T>`, and one page of a list does not know how to load the next one. A field on `Root` can select it.

`paginated` is the same for every list, so it can be in `@isograph/react`:

```ts
// from demos/presidents/src/data-layer/paginated.ts, after
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { useConnectionSpecPagination } from '@isograph/react';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  readPromise,
  transpose,
} from '@isograph/runtime';

type Page<TEdge, TCursor> = {
  readonly edges: ReadonlyArray<TEdge>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: TCursor;
  };
};

type LoadPage<TEdge, TCursor> = (
  first: number,
  after: TCursor,
) => ItemCleanupPair<PromiseWrapper<Page<TEdge, TCursor>>>;

/** A field that returns this gives its reader a hook. */
export const paginated = <TNode, TCursor>(
  loadPage: LoadPage<{ readonly node: TNode }, TCursor>,
  pageSize: number,
  start: TCursor,
) => ({
  mergedSelectionSet: <C>(construct: (node: TNode) => ItemCleanupPair<C>) => {
    const loadRows: LoadPage<C, TCursor> = (first, after) => {
      const [page, cancel] = loadPage(first, after);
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
    const [firstPage, cleanup] = loadRows(pageSize, start);
    return [{ firstPage, loadRows }, cleanup] as const;
  },
  readerSelectionSet: <C, TRow>(
    constructed: {
      readonly firstPage: PromiseWrapper<Page<C, TCursor>>;
      readonly loadRows: LoadPage<C, TCursor>;
    },
    read: (row: C) => TRow,
  ) => {
    const readPage = ({
      edges,
      pageInfo,
    }: Page<C, TCursor>): Page<TRow, TCursor> => ({
      edges: edges.map(read),
      pageInfo,
    });
    const firstPage = mapPromiseWrapper(constructed.firstPage, readPage);
    const load: LoadPage<TRow, TCursor> = (first, after) => {
      const [page, cleanup] = constructed.loadRows(first, after);
      return [mapPromiseWrapper(page, readPage), cleanup];
    };
    return function usePages() {
      return useConnectionSpecPagination(load, readPromise(firstPage));
    };
  },
});
```

In the browser, the page loads 10, 20, 30 and then 37 rows. Each page is constructed once and disposed once, also when the user leaves while a page loads. Two readers of `useAllTerms(10)` share the first page, and each component loads its own later pages.

The cost is one field for each list.

## One field for every list

`usePages<T>(load: LoadPage<T>, pageSize: Number) to T` receives the function as an argument. This ran too, in its form before `fn`. An iso literal cannot write a function as an argument, so the page has to select both parts, connect them in TypeScript and own the cleanup:

```tsx
field Root.TimelinePage(pageSize: Number) @disposable {
  loadTerms: fn(first: Number, after: Option<Cursor>) => presidentsConnection(first, after) {
    edges { node }
    pageInfo { hasNextPage, endCursor }
  }
  usePages: fn(load: LoadPage<Term>) => usePages<Term>(load, pageSize) {
    number
    Card
  }
}

const { loadTerms, usePages } = data.getUnsafe();
const [useTerms, cleanup] = usePages(loadTerms);
```

If a `fn` could be an argument, the last two lines would go away, but every page would still write the selection of `edges` and `pageInfo`. A field for each list writes it once for all pages. So this is not worth a change of the language.

## The caller's selection set inside the field

`paginated` constructs the rows by hand, because the field cannot say in its literal where the caller's selections belong. With a placeholder for them, it could. Here `...` stands for the selection set that the caller wrote:

```text
field Root.useAllTerms(pageSize: Number) to Term {
  firstPage: presidentsConnection(pageSize, Option.None) {
    edges { node { ... } }
    pageInfo { hasNextPage, endCursor }
  }
  loadPage: fn(first: Number, after: Option<Cursor>) => presidentsConnection(first, after) {
    edges { node { ... } }
    pageInfo { hasNextPage, endCursor }
  }
}
```

```ts
({ data }) => {
  const { firstPage, loadPage } = data.getUnsafe();
  return function useAllTerms() {
    return useConnectionSpecPagination(loadPage, readPromise(firstPage));
  };
};
```

The page does not change. `paginated` is gone, because the compiler constructs the rows.

### Why GraphQL needs it

A GraphQL plugin prints the query from the selections under a field. In the version of today, `edges { node }` selects no field of the node. The query would not ask for `number` or for what `Card` needs, and the compiler does not know that the rows of `useAllTerms` are these nodes. [graphql-store.md](../graphql-store.md#the-step-that-the-plugin-adds-needs-approval) has the same limit: the plugin reports an error for "a field of the plugin on a record that an author's field supplied, which the check does not reach." The placeholder states the connection, so the plugin finds `number` under `node`.

### What it takes

- Grammar: `...` is an item of a selection set. It is allowed in a `field` with `to T`, on a record of type `T`, any number of times.
- Plan: where the caller selects the field, the planner puts the caller's selections in place of each `...`, with the caller's arguments. It already does this for arguments and type arguments. Such a field has no `construct`, so its step is the one of a field without `to`.
- Types: the function of the field becomes generic in the type of a row, and `data` has that type at each `...`. The caller already passes this type: `Root__useAllTerms__read<{ number, Card }>`. I have not checked that TypeScript infers the type of such a function from an `iso` call. This is the first thing to try, because the design fails without it.
- Errors: a mistake in the caller's selections is reported once, at the caller. A field that selects itself with a larger set each time has an endless plan, and needs the error that growing arguments have today.
- Editor: hover on `...` shows the type `T`.

### What it costs

Two callers with different selections no longer share one construction of `useAllTerms`, because each has its own rows. They still share the request for the first page, since both select `presidentsConnection` on `Root` with the same arguments.

## Questions

1. Should the demo use the version of today, with `paginated` in `@isograph/react`? It is one PR, and the page no longer writes its row twice.
2. Should the placeholder wait for GraphQL? Only GraphQL needs it. For REST it saves the 70 lines of `paginated`, which exist once.
3. Is `...` the right syntax? A named parameter, as in `field Root.useAllTerms<selection S>`, would allow two sets in one field. No example needs two.
