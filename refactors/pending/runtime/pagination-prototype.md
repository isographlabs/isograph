# Pagination in Presidents

[PR #1194](https://github.com/isographlabs/isograph/pull/1194) demonstrates pagination in Presidents on a separate branch. The snippets describe that prototype. The [cell API](cells.md) lets the list publish new rows to its readers.

The prototype needs a cleanup fix before use. A saved `fetchMore` or `retry` callback can start a request after disposal. Both callbacks must check that their list still owns the operation, and the list must discard late responses.

## Who owns pagination?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts#L204-L258) keeps page references in the pagination hook. In i2 each list should own its pages, cursor, pending requests, retries and row cleanups. A component owns the list if unmounting should reset it. A route owns it if navigating back should restore it.

Loading page three in Gallery should leave a picker on page one. A request cache could share a page fetch without sharing the scroll position. Sharing an edit between independently constructed rows would require a shared owner for that value.

[The prototype](https://github.com/isographlabs/isograph/pull/1194) constructs one controller per field. Two aliases can share that controller because the compiler merges identical calls. Independent lists need separate instances. Changing filters disposes the previous list. A late response must release its resources without appending rows. A retry uses the failed page’s cursor.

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
