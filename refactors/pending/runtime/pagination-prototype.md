# Cells in the pagination prototype

[PR #1194](https://github.com/isographlabs/isograph/pull/1194) demonstrates pagination in Presidents on a separate branch. The snippets describe that prototype. The [mutable state proposal](mutable-state.md#who-owns-pagination) describes the lifetime of an independent list.

The prototype needs a cleanup fix before use. A saved `fetchMore` or `retry` callback can start a request after disposal. Both callbacks must check that their list still owns the operation, and the list must discard late responses.

## The cell

```tsx
// from demos/presidents/src/cell.ts
import { useCallback, useSyncExternalStore } from 'react';

/** A value that changes, and the listeners to call when it changes. */
class Cell<T> {
  #value: T;
  readonly #listeners = new Set<() => void>();

  constructor(initial: T) {
    this.#value = initial;
  }

  static read<T>(cell: Cell<T>): T {
    return cell.#value;
  }

  static write<T>(cell: Cell<T>, value: T): void {
    cell.#value = value;
    cell.#listeners.forEach((listener) => listener());
  }

  static subscribe<T>(cell: Cell<T>, listener: () => void): () => void {
    cell.#listeners.add(listener);
    return () => {
      cell.#listeners.delete(listener);
    };
  }
}

/** A value computed from another cell. It cannot be written. */
class MappedCell<T> {
  readonly #read: () => T;
  readonly #subscribe: (listener: () => void) => () => void;

  constructor(read: () => T, subscribe: (listener: () => void) => () => void) {
    this.#read = read;
    this.#subscribe = subscribe;
  }

  static read<T>(cell: MappedCell<T>): T {
    return cell.#read();
  }

  static subscribe<T>(cell: MappedCell<T>, listener: () => void): () => void {
    return cell.#subscribe(listener);
  }
}

export type { Cell };

export type ReadonlyCell<T> = Cell<T> | MappedCell<T>;

export const createCell = <T>(initial: T): Cell<T> => new Cell(initial);

export const writeCell = Cell.write;

export const readCell = <T>(cell: ReadonlyCell<T>): T =>
  cell instanceof Cell ? Cell.read(cell) : MappedCell.read(cell);

export const subscribeCell = <T>(
  cell: ReadonlyCell<T>,
  listener: () => void,
): (() => void) =>
  cell instanceof Cell
    ? Cell.subscribe(cell, listener)
    : MappedCell.subscribe(cell, listener);

/**
 * A cell whose value is `f` of the value of `source`. Subscribing to it
 * subscribes to `source`. `f` runs again only when the value of `source` is
 * another value, so two reads with no write in between return the same value.
 */
export function mapCell<S, T>(
  source: ReadonlyCell<S>,
  f: (value: S) => T,
): ReadonlyCell<T> {
  let last: { readonly source: S; readonly value: T } | null = null;
  return new MappedCell(
    () => {
      const value = readCell(source);
      if (last == null || last.source !== value) {
        last = { source: value, value: f(value) };
      }
      return last.value;
    },
    (listener) => subscribeCell(source, listener),
  );
}

/**
 * Reads `cell` during render. The component re-renders when the cell's value
 * changes.
 */
export function useCell<T>(cell: ReadonlyCell<T>): T {
  const subscribe = useCallback(
    (onChange: () => void) => subscribeCell(cell, onChange),
    [cell],
  );
  return useSyncExternalStore(subscribe, () => readCell(cell));
}
```

`Cell` and `MappedCell` are not exported as values, so `createCell`, `readCell`, `writeCell`, `subscribeCell`, `mapCell` and `useCell` are the only operations. `writeCell` takes only a `Cell`, so a reader that receives a `ReadonlyCell` cannot write it.

## How the pagination prototype works

The All presidents view (`#/presidents`) lists the presidents ten at a time. The first page is requested when the entrypoint executes. Each later page is its own request, sent when the end of the list comes within a screen. The fake endpoint answers `/presidents?first=N` and `/presidents?after=C&first=N` with a `Page`, and one page request in ten fails.

```ts
// from demos/presidents/src/data-layer/paginated.ts
type PageInfo = {
  readonly endCursor: Cursor;
  readonly hasNextPage: boolean;
};

/** A page as the endpoint answers it. */
export type Page<R> = {
  readonly items: ReadonlyArray<R>;
  readonly pageInfo: PageInfo;
};

/** Requests a page. The cleanup cancels the request. */
type RequestPage<R> = () => ItemCleanupPair<PromiseWrapper<Page<R>>>;

/** Requests the page after `after`. The cleanup cancels the request. */
export type LoadPageAfter<R> = (
  after: Cursor,
) => ItemCleanupPair<PromiseWrapper<Page<R>>>;

/** The first page once its request settles. */
type FirstPage<T> =
  | {
      readonly kind: 'Loaded';
      readonly items: ReadonlyArray<T>;
      readonly pageInfo: PageInfo;
    }
  | {
      readonly kind: 'Failed';
      readonly error: unknown;
    };

type FirstPageWithoutItems =
  | {
      readonly kind: 'Loaded';
      readonly pageInfo: PageInfo;
    }
  | {
      readonly kind: 'Failed';
      readonly error: unknown;
    };

/**
 * The most recent page once its request settles. `fetchMore` requests the
 * next page and is null on the last page. `retry` requests a failed page
 * again. Each does nothing once a later request has replaced this page.
 */
type PageResult<T> =
  | {
      readonly kind: 'Loaded';
      readonly items: ReadonlyArray<T>;
      readonly fetchMore: (() => void) | null;
    }
  | {
      readonly kind: 'Failed';
      readonly error: unknown;
      readonly retry: () => void;
    };

/**
 * `data` holds the items of the pages before the most recent one, except the
 * items of a first page that loaded.
 */
type Pagination<T> = {
  readonly data: ReadonlyArray<T>;
  readonly mostRecentRequest: PromiseWrapper<PageResult<T>>;
};
```

`Root.presidents(first)` is the first page. `Root.presidentsLink(first)` is the pagination: it selects `presidents(first)` without a selection set, so it starts from the first page's `pageInfo`, and the planner merges that selection with the page's `presidents(10)` into one step and one request. It sends no request of its own until `fetchMore` or `retry` is called.

```ts
// from demos/presidents/src/data-layer/fields.ts
const requestFirstPresidents = (first: number) =>
  fetchDisposable<Page<typeof President>>(`/presidents?first=${first}`);

const requestPresidentsAfter = (first: number) => (after: Cursor) =>
  fetchDisposable<Page<typeof President>>(
    `/presidents?after=${after}&first=${first}`,
  );

export const presidents = iso(`
  field Root.presidents(first: Int) to President @disposable
`)(({ parameters: [first] }) => {
  const [wrapper, cancel] = requestFirstPresidents(first);
  return [
    promisedFirstPage(wrapper),
    function cleanup() {
      log('destroying', 'Root.presidents');
      cancel();
    },
  ];
});

export const presidentsLink = iso(`
  field Root.presidentsLink(first: Int) to President @disposable {
    presidents(first)
  }
`)(({ data, parameters: [first] }) => [
  paginated(
    data.presidents,
    () => requestFirstPresidents(first),
    requestPresidentsAfter(first),
  ),
  function cleanup() {
    log('destroying', 'Root.presidentsLink');
  },
]);
```

A reader of `presidentsLink { Nameplate }` receives a `ReadonlyCell<Pagination<T>>`. `fetchMore` exists only on a settled `Loaded` page and is null on the last page, so a request before the most recent one settles, or past the end, cannot be written. `fetchMore` and `retry` do nothing once a later request has replaced their page. A failed first page is retried through the link, and its items then appear in `data`.

`PresidentsPage` renders the first page's rows, then `useCell(data.presidentsLink)`'s `data` rows, then `mostRecentRequest` inside `Suspense` with a ten-row fallback: a `Loaded` page's rows and, when `fetchMore` is not null, a sentinel whose `IntersectionObserver` calls `fetchMore`; a `Failed` page's message and Retry button in the same space.

## Refetch and pagination

Both use the same cells and need no runtime change. A field declared with `to` holds the `constructRecord` that `mergedSelectionSet` receives, which constructs the record's whole merged record plan (mental-model.md, "Subscriptions and refetching").

- Refetch. `mergedSelectionSet` returns a cell of the constructed fields instead of the constructed fields. The field puts a `refetch: () => void` on the record it passes to `constructRecord`, because `self` is arbitrary. `refetch` fetches the record again, calls `constructRecord` on the response, writes the new constructed fields into the cell, and runs the cleanup of the previous ones. `readerSelectionSet` gives each reader the cell mapped through `read`, and a component reads it with `useCell`. A field on the record that reads `self.refetch` gives any component on that record a refetch function.
- Pagination. The first page is a field that requests it when the entrypoint executes. The pagination is a second field that selects the first one without a selection set and holds a cell of `{ data, mostRecentRequest }`. Each later page is one request with its own cleanup; on arrival the field calls `constructRecord` on each item. Moving to the next page appends the most recent page's items to `data` and writes the new request as `mostRecentRequest`. The field's cleanup cancels a pending request and disposes every page. Upstream selects one field twice, eagerly and with `@loadable` (`../isograph/demos/github-demo/src/isograph-components/UserRepositoryList.tsx:13-26`), because its compiler generates the query for a later page. In i2 the field's function sends the request itself, so two fields and no compiler feature do the same.

Upstream's `__refetch` refetches every field selected on its record (`../isograph/docs-website/docs/refetching.md:9-11`), and so does this pattern, because `constructRecord` constructs the merged record plan.
