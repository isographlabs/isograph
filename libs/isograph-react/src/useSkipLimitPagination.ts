import type { ItemCleanupPair } from '@isograph/disposable-types';
import { mapPromiseWrapper, type PromiseWrapper } from '@isograph/runtime';
import { useCallback, useMemo } from 'react';
import type { UsePaginationReturnValue } from './useConnectionSpecPagination';
import { useOneRequestInFlight } from './useOneRequestInFlight';

export type UseSkipLimitPaginationArgs = {
  readonly skip: number;
  readonly limit: number;
};

/**
 * Loads the later pages of a list and joins their items. The component loads
 * the first page itself and passes its length as `skip`.
 */
export function useSkipLimitPagination<TItem>(
  load: (
    args: UseSkipLimitPaginationArgs,
  ) => ItemCleanupPair<PromiseWrapper<ReadonlyArray<TItem>>>,
  { skip }: { readonly skip: number },
): UsePaginationReturnValue<TItem> {
  const loadPage = useCallback(
    (args: UseSkipLimitPaginationArgs) => {
      const [wrapper, cleanup] = load(args);
      const page = mapPromiseWrapper(wrapper, (items) => ({
        items,
        end: args.skip + items.length,
      }));
      return [page, cleanup] as const;
    },
    [load],
  );
  const requests = useOneRequestInFlight(loadPage);
  return useMemo(() => {
    const { values, latest } = requests;
    const results: Array<TItem> = [];
    for (const { items } of values) {
      for (const item of items) {
        results.push(item);
      }
    }
    return {
      results,
      latest: mapPromiseWrapper(latest, ({ value, fetchMore }) => ({
        fetchMore:
          value?.items.length === 0
            ? null
            : (count) => fetchMore({ skip: value?.end ?? skip, limit: count }),
      })),
    };
  }, [requests, skip]);
}
