import type { ItemCleanupPair } from '@isograph/disposable-types';
import { mapPromiseWrapper, type PromiseWrapper } from '@isograph/runtime';
import { useCallback, useMemo } from 'react';
import type { UsePaginationReturnValue } from './useConnectionSpecPagination';
import { useOneRequestInFlight } from './useOneRequestInFlight';

/**
 * Loads the pages after `firstPage`, which starts at the first item of the
 * list, and joins the items of all pages. The component loads the first page
 * itself.
 */
export function useSkipLimitPagination<TItem>(
  load: (
    skip: number,
    limit: number,
  ) => ItemCleanupPair<PromiseWrapper<ReadonlyArray<TItem>>>,
  firstPage: ReadonlyArray<TItem>,
): UsePaginationReturnValue<TItem> {
  const loadPage = useCallback(
    (skip: number, limit: number) => {
      const [wrapper, cleanup] = load(skip, limit);
      const page = mapPromiseWrapper(wrapper, (items) => ({
        items,
        end: skip + items.length,
      }));
      return [page, cleanup] as const;
    },
    [load],
  );
  const requests = useOneRequestInFlight(loadPage);
  return useMemo(() => {
    const { values, requestId, latest } = requests;
    const results = [...firstPage];
    for (const { items } of values) {
      for (const item of items) {
        results.push(item);
      }
    }
    return {
      results,
      requestId,
      latest: mapPromiseWrapper(latest, ({ value, fetchMore }) => ({
        fetchMore:
          value?.items.length === 0
            ? null
            : (count) => fetchMore(value?.end ?? firstPage.length, count),
      })),
    };
  }, [requests, firstPage]);
}
