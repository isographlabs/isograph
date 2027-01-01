# Pagination

`@isograph/react` has two hooks that load a list page by page:

- `useConnectionSpecPagination` is for a list that continues after a cursor. The names of its parts come from the [Relay connection specification](https://relay.dev/graphql/connections.htm).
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

### The field

```ts title="src/data/petsConnection.ts"
import { iso } from '../__isograph/iso';
import type { Connection, Pet } from '../__isograph/types';
import { latestRecord, loaded } from './latestRecord';
import { request } from './request';

export const petsConnection = iso(`
  field Root.petsConnection(
    first: Number
    after: Option<Cursor>
  ) to Async<Result<Connection<Pet>>> @disposable
`)(({ parameters: { first, after } }) => {
  const query = new URLSearchParams({ first: String(first) });
  if (after.value != null) {
    query.set('after', after.value);
  }
  const [wrapper, cancel] = request<Connection<Pet>>(
    `/api/pets/connection?${query}`,
  );
  return [latestRecord(loaded(wrapper)), cancel];
});
```

The type after `to` says that a page can still be loading and that its request can fail. `Async` and `Result` are [built-in enums](./fields.md). [Fetching data](./external-data-sources.md) contains `request`.

The value of this field is a cell, which holds `Async.Pending` until the request has succeeded or failed. Two functions create it. They are not part of the Isograph packages, so copy them:

```ts title="src/data/latestRecord.ts"
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  brand,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../__isograph/types';
import { createCell } from './createCell';

export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>> {
  const cell = createCell(asyncResult(wrapper));
  if (wrapper.result == null) {
    const update = () => cell.set(asyncResult(wrapper));
    wrapper.promise.then(update, update);
  }
  return cell;
}

function asyncResult<R>({ result }: PromiseWrapper<R>): Async<Result<R>> {
  if (result == null) {
    return brand<Async<Result<R>>>({ kind: 'Async.Pending', value: null });
  }
  return brand<Async<Result<R>>>({
    kind: 'Async.Ready',
    value: brand<Result<R>>(
      result.kind === 'Ok'
        ? { kind: 'Result.Ok', value: result.value }
        : { kind: 'Result.Err', value: null },
    ),
  });
}

export function latestRecord<R>(cell: ReadonlyCell<R>) {
  return {
    mergedSelectionSet<C>(
      construct: (record: R) => ItemCleanupPair<C>,
    ): ItemCleanupPair<ReadonlyCell<C>> {
      const [record, unsubscribe] = cell.subscribe((next) => {
        const disposePrevious = dispose;
        [value, dispose] = construct(next);
        constructed.set(value);
        disposePrevious();
      });
      let [value, dispose] = construct(record);
      const constructed = createCell(value);
      return [
        constructed,
        () => {
          unsubscribe();
          dispose();
        },
      ];
    },
    readerSelectionSet<C, T>(
      constructed: ReadonlyCell<C>,
      read: (record: C) => T,
    ): ReadonlyCell<T> {
      const [record] = constructed.subscribe((next) => result.set(read(next)));
      const result = createCell(read(record));
      return result;
    },
  };
}
```

- `loaded` turns a `PromiseWrapper` into a cell of an `Async<Result<R>>`.
- `latestRecord` constructs the selected fields on the value of a cell, and again on each later value. The component receives a cell of what it selected.

[Local updates](./local-updates.md) contains `createCell`.

### The component

```tsx title="src/pets/PetFeed.tsx"
import {
  useCell,
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from '@isograph/react';
import type { JSX } from 'react';
import { iso } from '../__isograph/iso';
import type { Cursor, Option } from '../__isograph/types';

export const PetFeed = iso(`
  field Root.PetFeed => {
    firstPage: match petsConnection(10, Option.None) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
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
    }
    loadMore: fn(first: Number, after: Option<Cursor>) => match petsConnection(
      first
      after
    ) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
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
    }
  }
`)(({ data }) => {
  function Pets({ firstPage }: PetsProps) {
    const { loadMore } = useCell(data);
    const { results, latest } = useConnectionSpecPagination(
      loadMore,
      firstPage,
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

  return function PetFeedComponent() {
    const firstPage = useCell(useCell(data).firstPage);
    if (firstPage.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (firstPage.value.kind === 'Result.Err') {
      return <p>The pets did not load.</p>;
    }
    return <Pets firstPage={firstPage.value.value} />;
  };
});

type PetsProps = {
  readonly firstPage: {
    readonly edges: ReadonlyArray<{
      readonly node: {
        readonly name: string;
        readonly Avatar: () => JSX.Element;
      };
    }>;
    readonly pageInfo: {
      readonly hasNextPage: boolean;
      readonly endCursor: Option<Cursor>;
    };
  };
};

function NextPage({
  latest,
}: Pick<UsePaginationReturnValue<unknown>, 'latest'>) {
  if (latest.kind === 'Async.Pending') {
    return <p>Loading…</p>;
  }
  if (latest.value.kind === 'Result.Err') {
    return (
      <button type="button" onClick={latest.value.value.retry}>
        The page did not load. Try again.
      </button>
    );
  }
  const { fetchMore } = latest.value.value;
  return fetchMore == null ? (
    <p>These are all pets.</p>
  ) : (
    <button type="button" onClick={() => fetchMore(10)}>
      Show more
    </button>
  );
}
```

The hook takes the function that loads a page and the value of the first page. The function takes the number of items and the cursor, in this order. It returns a cell of an `Async<Result<…>>` value, and the hook renders the component again when this value changes. `PetFeedComponent` renders `Pets` only after the first page has loaded, because the hook needs its value.

Both selections of `petsConnection` have the same arms, so the items of all pages have the same type.

### What the hook returns

- `results` holds the edges of all pages that have loaded, in order.
- `latest` is the state of the latest request. Its `kind` is `Async.Pending` while the request is running, and `Async.Ready` afterwards. Its `value` is then a `Result.Ok` or a `Result.Err`. Before the first request, it is a `Result.Ok`.
- The value of `Result.Ok` has `fetchMore`, a function that takes the number of items. `fetchMore` is `null` after the last page, which is the page whose `hasNextPage` is `false`. The hook takes the next cursor from `endCursor`.
- The value of `Result.Err` has `retry`, a function that sends the same request again. The items that are already loaded stay in `results`.
- `requestId` is the number of requests so far, including the ones that `retry` sent.

The hook keeps the loaded pages when it receives another first page. If the list has a filter, give the component a React `key` that contains the filter, such as `<Pets key={kind} />`, so that another filter starts a new list.

There is one request at a time. While a request is running, `latest` is `Async.Pending`, so the component has no `fetchMore` to call. When React removes the component, the hook runs the cleanup of every page, which cancels a request that is still running.

The [timeline of the demo](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/TimelinePage.tsx) loads the next page when the user scrolls near the end.

## With skip and limit

The function that loads a page takes the number of items to skip and the number of items to return, in this order. The field leads to an `Async<Result<Array<Pet>>>`:

```ts title="src/data/petsAfter.ts"
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';
import { latestRecord, loaded } from './latestRecord';
import { request } from './request';

export const petsAfter = iso(`
  field Root.petsAfter(
    skip: Number
    limit: Number
  ) to Async<Result<Array<Pet>>> @disposable
`)(({ parameters: { skip, limit } }) => {
  const [wrapper, cancel] = request<ReadonlyArray<Pet>>(
    `/api/pets?skip=${skip}&limit=${limit}`,
  );
  return [latestRecord(loaded(wrapper)), cancel];
});
```

```tsx title="src/pets/PetTable.tsx"
import { useCell, useSkipLimitPagination } from '@isograph/react';
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';

export const PetTable = iso(`
  field Root.PetTable => {
    firstPage: petsAfter(0, 20)
    loadMore: fn(skip: Number, limit: Number) => petsAfter(skip, limit)
  }
`)(({ data }) => {
  function Rows({ firstPage }: { readonly firstPage: ReadonlyArray<Pet> }) {
    const { loadMore } = useCell(data);
    const { results, latest } = useSkipLimitPagination(loadMore, firstPage);
    const fetchMore =
      latest.kind === 'Async.Ready' && latest.value.kind === 'Result.Ok'
        ? latest.value.value.fetchMore
        : null;
    return (
      <>
        {results.map(({ id, name }) => (
          <p key={id}>{name}</p>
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
    const firstPage = useCell(useCell(data).firstPage);
    if (firstPage.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (firstPage.value.kind === 'Result.Err') {
      return <p>The pets did not load.</p>;
    }
    return <Rows firstPage={firstPage.value.value} />;
  };
});
```

A selection set cannot select from the items of a list that is inside an enum. `petsAfter` therefore has no selection set, and each item is a whole `Pet`.

The first page has to start at the first item of the list. The hook returns the same properties as the other one. It does not know the length of the list, so `fetchMore` becomes `null` only after a page without items.
