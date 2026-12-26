import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import { useMemo } from 'react';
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
  ) => ItemCleanupPair<ReadonlyCell<PromiseWrapper<ReadonlyArray<TItem>>>>,
  firstPage: ReadonlyArray<TItem>,
): UsePaginationReturnValue<TItem> {
  const requests = useOneRequestInFlight(load);
  return useMemo(() => {
    const { values, requestId, latest } = requests;
    const results = [...firstPage];
    for (const items of values) {
      for (const item of items) {
        results.push(item);
      }
    }
    return {
      results,
      requestId,
      latest: mapPromiseWrapper(latest, ({ value, fetchMore }) => {
        // A page that was pending when `results` was joined is not part of it.
        const end =
          value == null || value === values.at(-1)
            ? results.length
            : results.length + value.length;
        return {
          fetchMore:
            value?.length === 0 ? null : (count) => fetchMore(end, count),
        };
      }),
    };
  }, [requests, firstPage]);
}
