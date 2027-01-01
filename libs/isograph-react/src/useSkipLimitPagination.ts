import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import { useCallback, useMemo } from 'react';
import { type AsyncResult, mapAsyncResult } from './asyncResult';
import {
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from './useConnectionSpecPagination';

/**
 * Loads the pages after `firstPage`, which starts at the first item of the
 * list, and joins the items of all pages. The component loads the first page
 * itself. An empty page is the end of the list.
 *
 * The hook keeps the loaded pages when it receives another `firstPage`. If the
 * list has a filter, the component needs a React `key` that contains the
 * filter, so that another filter starts a new list:
 *
 * ```tsx
 * <PresidentList key={party} party={party} />
 * ```
 */
export function useSkipLimitPagination<TItem>(
  load: (
    skip: number,
    limit: number,
  ) => ItemCleanupPair<ReadonlyCell<AsyncResult<ReadonlyArray<TItem>>>>,
  firstPage: ReadonlyArray<TItem>,
): UsePaginationReturnValue<TItem> {
  const loadConnection = useCallback(
    (limit: number, skip: number) => {
      const [cell, cleanup] = load(skip, limit);
      const connection = (page: AsyncResult<ReadonlyArray<TItem>>) =>
        mapAsyncResult(
          page,
          (items) => toConnection(skip, items),
          (error) => error,
        );
      const connectionCell: ReadonlyCell<ReturnType<typeof connection>> = {
        getUnsafe: () => connection(cell.getUnsafe()),
        subscribe(onChange) {
          const [page, unsubscribe] = cell.subscribe((next) =>
            onChange(connection(next)),
          );
          return [connection(page), unsubscribe];
        },
      };
      return [connectionCell, cleanup] as const;
    },
    [load],
  );
  const firstConnection = useMemo(
    () => toConnection(0, firstPage),
    [firstPage],
  );
  return useConnectionSpecPagination(loadConnection, firstConnection);
}

function toConnection<TItem>(skip: number, items: ReadonlyArray<TItem>) {
  return {
    edges: items,
    pageInfo: {
      hasNextPage: items.length > 0,
      endCursor: skip + items.length,
    },
  };
}
