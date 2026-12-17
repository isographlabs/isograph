# Mutable state

Status: agreed with the owner. The presidents demo's pagination, `Root.presidentsLink` (#1194), is the first use.

A value that changes after construction is a cell that a field returns. The runtime and the compiler do not know about cells. A component that reads a cell re-renders when the cell is written, and no other component re-renders.

Upstream paths are under `../isograph/libs/isograph-react/src`.

## Decisions

1. What a mutable value is. Upstream: a field selected with `@updatable` on a record of the runtime-owned store, written through the proxy setter of `startUpdate` (`core/startUpdate.ts:57-98`, setter `:209-219`). Held: a cell that a field returns. The runtime appends the value of every field to the plan's values without inspecting it (`libs/isograph-runtime/src/executionPlan.ts:225-283`), so a cell needs no runtime support. This deviates from upstream because the i2 runtime has no store, and the framework knows nothing about the values that fields return (mental-model.md, "Where entities and selectables come from").
2. How a component reads a cell. Upstream: `useReadAndSubscribe` keeps the read data in `useState` and `useRerenderOnChange` subscribes in an effect (`react/useReadAndSubscribe.ts:25-42`, `react/useRerenderOnChange.ts:10-38`); `callSubscriptions` re-reads every subscribed fragment that overlaps the written records (`core/subscribe.ts:63`). Held: `useCell(cell)`, a `useSyncExternalStore` over one cell. Only a component that calls `useCell` on the written cell re-renders. React requires a hook's name to start with `use`.
3. How a cell is written. Held: `writeCell(cell, value)`, which sets the value and calls the cell's listeners synchronously. A field that wants to constrain writes returns a function that writes the cell, next to the cell or instead of it.
4. The cell implementation. Upstream: isograph-react has no cells. Options: Puchi (`libs/puchi`); a cell in the app. Held: a cell in the app, `src/cell.ts`. The demo needs writable cells, read-only cells computed from one other cell (`mapCell`), and React readers. It needs no batching or glitch-free propagation over several sources, which are what Puchi adds. A cell whose value is derived from several cells uses Puchi.
5. Where a cell lives. Held: the field that creates it decides, and the framework does not know which choice the field made.
   - Per execution. The field creates the cell when it is constructed. The cell lives as long as the entrypoint's execution: navigating destroys the execution and the cell with it, and the next execution constructs a new cell with the default value. Every reader of the field in one execution shares the cell, because the runtime calls `mergedSelectionSet` once and each reader's `readerSelectionSet` maps that one cell with `mapCell`. The demo uses this.
   - In a store keyed by id. The field looks up the cell by the record's id, creates it on first use, and returns a cleanup that releases it. The cell outlives one execution while another execution holds it, and for a delay after the last release.
   - In `self`. The entity's backing type carries the cell, so whatever creates the record creates the cell, and the cell lives as long as the record. An entity that requires the cell makes it a required property of the backing type.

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

## The demo: pagination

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

## What does not change

- `libs/isograph-runtime`. A cell is a value like any other.
- The compiler and the shape of what it generates. `presidentsLink` is a field declared with `to`, and its cell is the value its `mergedSelectionSet` returns.

## Rejected

- A framework `update` or a `@mutable` directive that reconstructs the readers of a changed value. A reconstructed component field is a new component value. Its parent holds the old one in `data`, so the parent must be reconstructed too, and so on up to the entrypoint. React then sees a new component type at every level and remounts the page, which drops all component state. A cell keeps every component value's identity and re-renders only the components that read it.
- From the previous version of this doc: the record table of live records keyed by id, reconciling a list's item plans by key, and retargeting a link whose target changes. They are out of scope until a demo needs them.
- Refetching and pagination in the framework. Both are userland patterns on the same cells, above.

## Open

- The store keyed by id. `ParentCache` and `CacheItem` (`libs/isograph-disposable-types`) do not give the lifetime in decision 5 as written: a `CacheItem` leaves its `ParentCache` when its temporary retain count reaches 0, whatever its permanent retain count (`CacheItem.ts:330-348`), and every temporary retain ends after `temporaryRetainTime`, 5000 ms by default (`CacheItem.ts:3`, `:245-248`). A field that permanently retains the item therefore keeps the cell alive but not findable, and an execution constructed more than 5 s after the last lookup creates a new cell. The options are a map of ids to a cell, a holder count and a removal timer in the app, or a change to `ParentCache`. This is decided when a demo needs state that survives navigation.
- A `@mutable` field whose function returns an initial value and receives a getter and a setter from the framework, so a component reads the value without calling `useCell`. The runtime would own a cell for each such field, and the component wrapper would subscribe to each one it reads, which the invariant that the framework is dumb rules out today. Without record identity across plans, such a field gives the same per-execution state that a cell gives now, so it is designed together with opt-in normalization.
