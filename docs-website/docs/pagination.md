# Pagination

`@isograph/react` has two hooks that load a list page by page:

- `useConnectionSpecPagination` is for a list that continues after a cursor. The names of its fields come from the [Relay connection specification](https://relay.dev/graphql/connections.htm).
- `useSkipLimitPagination` is for a list that continues after a number of items.

In both cases, the component selects the first page as a normal field and the following pages behind [`fn`](./loadable-fields.md). The hook calls that function and joins the items of all pages.

## With a cursor

### The types

You declare these types once for all lists:

```iso title="src/data/connection.iso"
struct Connection<T> {
  edges: Array<Edge<T>>
  pageInfo: PageInfo
}

struct Edge<T> {
  cursor: Cursor
  node: T
}

struct Cursor(String)

struct PageInfo {
  hasNextPage: Boolean
  endCursor: Option<Cursor>
}
```

`T` is a type parameter. `Connection<Pet>` is a page of pets.

```ts title="src/data/connection.ts"
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const edges = iso(`
  field<T> Connection<T>.edges to Edge<T>
`)(({ self }) => {
  type EdgeOfSelf = (typeof self.edges)[number];
  return {
    mergedSelectionSet: <C>(
      construct: (edge: EdgeOfSelf) => ItemCleanupPair<C>,
    ) => joinCleanups(...self.edges.map(construct)),
    readerSelectionSet: <C, R>(
      constructed: ReadonlyArray<C>,
      read: (edge: C) => R,
    ) => constructed.map((edge) => read(edge)),
  };
});

export const pageInfo = iso(`
  field<T> Connection<T>.pageInfo to PageInfo
`)(({ self }) => applyDirectly(self.pageInfo));

export const node = iso(`
  field<T> Edge<T>.node to T
`)(({ self }) => applyDirectly(self.node));

export const hasNextPage = iso(`
  field PageInfo.hasNextPage to Boolean
`)(({ self }) => applyDirectly(self.hasNextPage));

export const endCursor = iso(`
  field PageInfo.endCursor to Option<Cursor>
`)(({ self }) => applyDirectly(self.endCursor));
```

`edges` leads to a list, so it returns the two functions that [Fetching data](./external-data-sources.md#a-field-that-leads-to-a-record) describes, without a promise.

### The field

```ts title="src/data/petsConnection.ts"
import { iso } from '../__isograph/iso';
import type { Connection, Pet } from '../__isograph/types';
import { promisedRecord } from './promisedRecord';
import { request } from './request';

export const petsConnection = iso(`
  field Root.petsConnection(
    first: Number
    after: Option<Cursor>
  ) to Connection<Pet> @disposable
`)(({ parameters: [first, after] }) => {
  const query = new URLSearchParams({ first: String(first) });
  if (after.value != null) {
    query.set('after', after.value);
  }
  const [wrapper, cancel] = request<Connection<Pet>>(
    `/api/pets/connection?${query}`,
  );
  return [promisedRecord(wrapper), cancel];
});
```

### The component

```tsx title="src/pets/PetFeed.tsx"
import { useCell, useConnectionSpecPagination } from '@isograph/react';
import { getPromiseState, readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';

export const PetFeed = iso(`
  field Root.PetFeed {
    firstPage: petsConnection(10, Option.None) {
      edges {
        node {
          name
          Avatar
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
    loadMore: fn(first: Number, after: Option<Cursor>) => petsConnection(
      first
      after
    ) {
      edges {
        node {
          name
          Avatar
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`)(({ data }) => {
  function Pets() {
    const { firstPage, loadMore } = useCell(data);
    const { results, latest } = useConnectionSpecPagination(
      loadMore,
      readPromise(firstPage),
    );
    return (
      <>
        {results.map(({ node: { name, Avatar } }) => (
          <p key={name}>
            <Avatar /> {name}
          </p>
        ))}
        <NextPage latest={latest} />
      </>
    );
  }

  function NextPage({
    latest,
  }: Pick<ReturnType<typeof useConnectionSpecPagination>, 'latest'>) {
    const state = getPromiseState(latest);
    switch (state.kind) {
      case 'Pending':
        return <p>Loading…</p>;
      case 'Err':
        return (
          <button type="button" onClick={state.error.retry}>
            The page did not load. Try again.
          </button>
        );
      case 'Ok': {
        const { fetchMore } = state.value;
        return fetchMore == null ? (
          <p>These are all pets.</p>
        ) : (
          <button type="button" onClick={() => fetchMore(10)}>
            Show more
          </button>
        );
      }
    }
  }

  return function PetFeedComponent() {
    return (
      <Suspense fallback="Loading…">
        <Pets />
      </Suspense>
    );
  };
});
```

The hook takes the function that loads a page and the value of the first page. The component reads the first page with `readPromise`, so `Pets` is inside a `Suspense` boundary.

Both selections of `petsConnection` have the same braces, so the items of all pages have the same type.

### What the hook returns

- `results` holds the edges of all pages that have loaded, in order.
- `latest` is a `PromiseWrapper` for the latest request. Its value has `fetchMore`, a function that takes the number of items. `fetchMore` is `null` after the last page, which is the page whose `hasNextPage` is `false`. The hook takes the next cursor from `endCursor`.
- If the latest request failed, the error of `latest` has two properties: `error`, which is the error, and `retry`, a function that sends the same request again. The items that are already loaded stay in `results`.
- `requestId` is the number of requests so far. It is a suitable `key` for an error boundary around `latest`, because a new key removes the error of the request before.

There is one request at a time. `fetchMore` exists only while no request is running. When React removes the component, the hook cleans up all pages and cancels a request that is still running.

`getPromiseState` returns the state of a wrapper without throwing. You can also call `readPromise(latest)` inside a `Suspense` boundary and an error boundary. The [timeline of the demo](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/TimelinePage.tsx) does that and loads the next page when the user scrolls near the end.

## With skip and limit

The field takes the number of items to skip and the number of items to return, in this order, and leads to a list:

```ts title="src/data/petsAfter.ts"
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';
import { promisedRecords } from './promisedRecord';
import { request } from './request';

export const petsAfter = iso(`
  field Root.petsAfter(skip: Number, limit: Number) to Pet @disposable
`)(({ parameters: [skip, limit] }) => {
  const [wrapper, cancel] = request<ReadonlyArray<Pet>>(
    `/api/pets?skip=${skip}&limit=${limit}`,
  );
  return [promisedRecords(wrapper), cancel];
});
```

```tsx title="src/pets/PetTable.tsx"
import { useCell, useSkipLimitPagination } from '@isograph/react';
import { getPromiseState, readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';

export const PetTable = iso(`
  field Root.PetTable {
    firstPage: petsAfter(0, 20) {
      name
    }
    loadMore: fn(skip: Number, limit: Number) => petsAfter(skip, limit) {
      name
    }
  }
`)(({ data }) => {
  function Rows() {
    const { firstPage, loadMore } = useCell(data);
    const { results, latest } = useSkipLimitPagination(
      loadMore,
      readPromise(firstPage),
    );
    const state = getPromiseState(latest);
    const fetchMore = state.kind === 'Ok' ? state.value.fetchMore : null;
    return (
      <>
        {results.map(({ name }) => (
          <p key={name}>{name}</p>
        ))}
        <button
          type="button"
          disabled={fetchMore == null}
          onClick={() => fetchMore?.(20)}
        >
          Show more
        </button>
      </>
    );
  }

  return function PetTableComponent() {
    return (
      <Suspense fallback="Loading…">
        <Rows />
      </Suspense>
    );
  };
});
```

The first page has to start at the first item of the list. The hook returns the same properties as the other one. It does not know the length of the list, so `fetchMore` becomes `null` only after a page without items.
