import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import {
  getPromiseState,
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import {
  type Cell,
  createCell,
  mapCell,
  readCell,
  type ReadonlyCell,
  writeCell,
} from '../cell';
import type { Cursor } from './fakeEndpoint';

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

/** A wrapper that resolves with `onOk` or `onErr` of how `wrapper` settles. */
function settle<T, U>(
  wrapper: PromiseWrapper<T>,
  onOk: (value: T) => U,
  onErr: (error: unknown) => U,
): PromiseWrapper<U> {
  const state = getPromiseState(wrapper);
  switch (state.kind) {
    case 'Ok':
      return wrapResolvedValue(onOk(state.value));
    case 'Err':
      return wrapResolvedValue(onErr(state.error));
    case 'Pending':
      return wrapPromise(state.promise.then(onOk, onErr));
  }
}

/**
 * Constructs the fields selected on each record of the page when the page
 * arrives. The cleanup disposes them, on arrival if it ran before the page
 * arrived.
 */
const constructWhenArrived = <R, C>(
  wrapper: PromiseWrapper<Page<R>>,
  constructRecord: (record: R) => ItemCleanupPair<C>,
): ItemCleanupPair<PromiseWrapper<Page<C>>> =>
  transpose(
    mapPromiseWrapper(
      wrapper,
      ({ items, pageInfo }): ItemCleanupPair<Page<C>> => {
        const constructed = items.map(constructRecord);
        return [
          { items: constructed.map(([item]) => item), pageInfo },
          () => constructed.forEach(([, cleanup]) => cleanup()),
        ];
      },
    ),
  );

/**
 * The three functions of a field that leads to the first page of a list. A
 * reader with a selection set gets a wrapper of the page with its object for
 * each record. A reader without one gets a wrapper of the page without its
 * items. Neither wrapper rejects.
 */
export const promisedFirstPage = <R>(wrapper: PromiseWrapper<Page<R>>) => ({
  noSelectionSet: () =>
    settle(
      wrapper,
      ({ pageInfo }): FirstPageWithoutItems => ({ kind: 'Loaded', pageInfo }),
      (error): FirstPageWithoutItems => ({ kind: 'Failed', error }),
    ),
  mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<PromiseWrapper<FirstPage<C>>> => {
    const [constructed, dispose] = constructWhenArrived(
      wrapper,
      constructRecord,
    );
    return [
      settle(
        constructed,
        ({ items, pageInfo }): FirstPage<C> => ({
          kind: 'Loaded',
          items,
          pageInfo,
        }),
        (error): FirstPage<C> => ({ kind: 'Failed', error }),
      ),
      dispose,
    ];
  },
  readerSelectionSet: <C, T extends object>(
    constructed: PromiseWrapper<FirstPage<C>>,
    read: (constructedRecord: C) => T,
  ): PromiseWrapper<FirstPage<T>> =>
    mapPromiseWrapper(constructed, (page): FirstPage<T> => {
      switch (page.kind) {
        case 'Loaded':
          return { ...page, items: page.items.map(read) };
        case 'Failed':
          return page;
      }
    }),
});

/**
 * The list starts with the first page that `firstPage` holds, whose items
 * are not in the list. A failed first page is requested again with
 * `requestFirstPage`, and its items are then in the list. The cleanup
 * disposes the fields constructed on every page, and cancels every request.
 */
const constructPages =
  <R>(
    firstPage: PromiseWrapper<FirstPageWithoutItems>,
    requestFirstPage: RequestPage<R>,
    loadPageAfter: LoadPageAfter<R>,
  ) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<Cell<Pagination<C>>> => {
    const mutableCleanups: Array<CleanupFn> = [];

    const requestNextPage = ({
      endCursor,
      hasNextPage,
    }: PageInfo): RequestPage<R> | null =>
      hasNextPage ? () => loadPageAfter(endCursor) : null;

    const request = (
      current: PromiseWrapper<PageResult<C>>,
      appended: ReadonlyArray<C>,
      requestPage: RequestPage<R>,
    ): void => {
      const { data, mostRecentRequest } = readCell(state);
      if (mostRecentRequest !== current) {
        return;
      }
      const [next, cancel] = requestPage();
      mutableCleanups.push(cancel);
      writeCell(state, {
        data: [...data, ...appended],
        mostRecentRequest: construct(next, requestPage),
      });
    };

    const construct = (
      wrapper: PromiseWrapper<Page<R>>,
      requestPage: RequestPage<R>,
    ): PromiseWrapper<PageResult<C>> => {
      const [constructed, dispose] = constructWhenArrived(
        wrapper,
        constructRecord,
      );
      mutableCleanups.push(dispose);
      const result = settle(
        constructed,
        ({ items, pageInfo }): PageResult<C> => {
          const requestNext = requestNextPage(pageInfo);
          return {
            kind: 'Loaded',
            items,
            fetchMore:
              requestNext == null
                ? null
                : () => request(result, items, requestNext),
          };
        },
        (error): PageResult<C> => ({
          kind: 'Failed',
          error,
          retry: () => request(result, [], requestPage),
        }),
      );
      return result;
    };

    const start = mapPromiseWrapper(firstPage, (page): PageResult<C> => {
      switch (page.kind) {
        case 'Loaded': {
          const requestNext = requestNextPage(page.pageInfo);
          return {
            kind: 'Loaded',
            items: [],
            fetchMore:
              requestNext == null
                ? null
                : () => request(start, [], requestNext),
          };
        }
        case 'Failed':
          return {
            kind: 'Failed',
            error: page.error,
            retry: () => request(start, [], requestFirstPage),
          };
      }
    });

    const state = createCell<Pagination<C>>({
      data: [],
      mostRecentRequest: start,
    });

    return [state, () => mutableCleanups.forEach((cleanup) => cleanup())];
  };

const readPages = <C, T extends object>(
  constructed: ReadonlyCell<Pagination<C>>,
  read: (constructedRecord: C) => T,
): ReadonlyCell<Pagination<T>> =>
  mapCell(constructed, ({ data, mostRecentRequest }) => ({
    data: data.map(read),
    mostRecentRequest: mapPromiseWrapper(
      mostRecentRequest,
      (result): PageResult<T> => {
        switch (result.kind) {
          case 'Loaded':
            return { ...result, items: result.items.map(read) };
          case 'Failed':
            return result;
        }
      },
    ),
  }));

/**
 * The three functions of a field that leads to the pages of a list after
 * its first page, one request for each page. A reader with a selection set
 * gets a cell of the pages requested so far. A reader without one gets null.
 */
export const paginated = <R>(
  firstPage: PromiseWrapper<FirstPageWithoutItems>,
  requestFirstPage: RequestPage<R>,
  loadPageAfter: LoadPageAfter<R>,
) => ({
  noSelectionSet: () => null,
  mergedSelectionSet: constructPages(
    firstPage,
    requestFirstPage,
    loadPageAfter,
  ),
  readerSelectionSet: readPages,
});
