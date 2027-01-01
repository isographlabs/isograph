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
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Connection, Pet } from '../__isograph/types';
import { loaded } from './latestRecord';
import { request } from './request';

export const petsConnection = iso(`
  field Root.petsConnection(
    first: Number
    after: Option<Cursor>
  ) to Cell<Async<Result<Connection<Pet>>>> @disposable
`)(({ parameters: { first, after } }) => {
  const query = new URLSearchParams({ first: String(first) });
  if (after.value != null) {
    query.set('after', after.value);
  }
  const [wrapper, cancel] = request<Connection<Pet>>(
    `/api/pets/connection?${query}`,
  );
  return [applyDirectly(loaded(wrapper)), cancel];
});
```

The type after `to` says that the value is a cell, that a page can still be loading and that its request can fail. `Cell`, `Async` and `Result` are [built-in types](./fields.md). [Fetching data](./external-data-sources.md) contains `request`.

The value of this field is a cell, which holds `Async.Pending` until the request has succeeded or failed. The function `loaded` creates it from a `PromiseWrapper`. It is not part of the Isograph packages, so copy it:

```ts title="src/data/latestRecord.ts"
import {
  brand,
  createCell,
  mapCell,
  type NextChange,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../__isograph/types';

export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>> {
  const result = createCell(wrapper.result);
  if (wrapper.result == null) {
    const update = () => result.set(wrapper.result);
    wrapper.promise.then(update, update);
  }
  return mapCell(result, asyncResult);
}

function asyncResult<R>(
  result: PromiseWrapper<R>['result'],
  nextChange: NextChange,
): Async<Result<R>> {
  if (result == null) {
    return brand<Async<Result<R>>>({
      kind: 'Async.Pending',
      value: nextChange(),
    });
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
```

`Async.Pending` holds a promise. `mapCell` passes `nextChange` to the function, and `nextChange()` returns a promise that resolves when `result` gets another value. It never rejects.

Isograph constructs the selected fields on the value of the cell, and again on each later value. The component receives a cell of what it selected.

### The component

```tsx title="src/pets/PetFeed.tsx"
import {
  useCell,
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import type { Root__PetFeed__param } from '../__isograph/entities/Root/fields/PetFeed/param_type';
import { iso } from '../__isograph/iso';

export const PetFeed = iso(`
  field Root.PetFeed => Cell* Result* Async* {
    petsConnection(10, Option.None) {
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
    loadMore: fn(
      first: Number
      after: Option<Cursor>
    ) => Cell* match petsConnection(first, after) {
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
  function Pets({ page: { petsConnection, loadMore } }: PetsProps) {
    const { results, latest } = useConnectionSpecPagination(
      loadMore,
      petsConnection,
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

  function FirstPage() {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <p>The pets did not load.</p>;
    }
    return <Pets page={readAsync(page.value)} />;
  }

  return function PetFeedComponent() {
    return (
      <Suspense fallback={<p>Loading…</p>}>
        <FirstPage />
      </Suspense>
    );
  };
});

type PetsProps = {
  readonly page: Extract<
    Extract<
      ReturnType<Root__PetFeed__param['data']['getUnsafe']>,
      { readonly kind: 'Result.Ok' }
    >['value'],
    { readonly kind: 'Async.Ready' }
  >['value'];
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

The hook takes the function that loads a page and the value of the first page. The function takes the number of items and the cursor, in this order. It returns a cell of an `Async<Result<…>>` value, and the hook renders the component again when this value changes. `loadMore` has these parameters and returns this cell, because `Cell*` stands before the `match`. `FirstPage` renders `Pets` only after the first page has loaded, because the hook needs its value. Until then, `readAsync` suspends `FirstPage`, and React shows the fallback of the `Suspense`.

The [unwraps](./unwrapping.md) `Result*` and `Async*` of `PetFeed` remove the `Result` and the `Async` of the first page, so its selection has no `match`. The hook handles these two layers of each later page, so the selection in `loadMore` keeps them and has a `match`. Both select the same fields, so the items of all pages have the same type.

### What the hook returns

- `results` holds the edges of all pages that have loaded, in order.
- `latest` is the state of the latest request. Its `kind` is `Async.Pending` while the request is running, and `Async.Ready` afterwards. Its `value` is then a `Result.Ok` or a `Result.Err`. Before the first request, it is a `Result.Ok`.
- The value of `Result.Ok` has `fetchMore`, a function that takes the number of items. `fetchMore` is `null` after the last page, which is the page whose `hasNextPage` is `false`. The hook takes the next cursor from `endCursor`.
- The value of `Result.Err` has `retry`, a function that sends the same request again. The items that are already loaded stay in `results`.
- `requestId` is the number of requests so far, including the ones that `retry` sent.

The hook keeps the loaded pages when it receives another first page. If the list has a filter, give the component a React `key` that contains the filter, such as `<Pets key={kind} />`, so that another filter starts a new list.

There is one request at a time. While a request is running, `latest` is `Async.Pending`, so the component has no `fetchMore` to call. `NextPage` checks the `kind`, because `latest` has no promise that `readAsync` accepts. When React removes the component, the hook runs the cleanup of every page, which cancels a request that is still running.

The [timeline of the demo](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/src/application/pages/TimelinePage.tsx) loads the next page when the user scrolls near the end.

## With skip and limit

The function that loads a page takes the number of items to skip and the number of items to return, in this order. The field has the type `Cell<Async<Result<Array<Pet>>>>`:

```ts title="src/data/petsAfter.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';
import { loaded } from './latestRecord';
import { request } from './request';

export const petsAfter = iso(`
  field Root.petsAfter(
    skip: Number
    limit: Number
  ) to Cell<Async<Result<Array<Pet>>>> @disposable
`)(({ parameters: { skip, limit } }) => {
  const [wrapper, cancel] = request<ReadonlyArray<Pet>>(
    `/api/pets?skip=${skip}&limit=${limit}`,
  );
  return [applyDirectly(loaded(wrapper)), cancel];
});
```

```tsx title="src/pets/PetTable.tsx"
import { useCell, useSkipLimitPagination } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';

export const PetTable = iso(`
  field Root.PetTable => {
    firstPage: petsAfter(0, 20)
    loadMore: fn(skip: Number, limit: Number) => petsAfter(skip, limit)
  }
`)(({ data }) => {
  function Rows({ firstPage }: { readonly firstPage: ReadonlyArray<Pet> }) {
    const { results, latest } = useSkipLimitPagination(
      data.loadMore,
      firstPage,
    );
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

  function FirstPage() {
    const firstPage = readAsync(useCell(data.firstPage));
    if (firstPage.kind === 'Result.Err') {
      return <p>The pets did not load.</p>;
    }
    return <Rows firstPage={firstPage.value} />;
  }

  return function PetTableComponent() {
    return (
      <Suspense fallback={<p>Loading…</p>}>
        <FirstPage />
      </Suspense>
    );
  };
});
```

A selection set cannot select from the items of a list that is inside an enum. `petsAfter` therefore has no selection set, and each item is a whole `Pet`.

The first page has to start at the first item of the list. The hook returns the same properties as the other one. It does not know the length of the list, so `fetchMore` becomes `null` only after a page without items.
