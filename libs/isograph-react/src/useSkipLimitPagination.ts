import type { ReadonlyCell } from '@isograph/runtime';
import type { Page } from './paginated';
import type { Requests } from './requests';
import { type PendingOrFailed, usePages } from './usePages';

export type UseSkipLimitPaginationArgs = {
  readonly skip: number;
  readonly limit: number;
};

type LoadedRows<T> = {
  readonly kind: 'Complete';
  readonly results: ReadonlyArray<T>;
  readonly fetchMore: (count: number) => void;
};

export type UseSkipLimitReturnValue<T> = PendingOrFailed<T> | LoadedRows<T>;

/** The first request must skip no rows. */
export function useSkipLimitPagination<T>(
  requests: ReadonlyCell<
    Requests<Page<T, unknown>, UseSkipLimitPaginationArgs>
  >,
): UseSkipLimitReturnValue<T> {
  return usePages(requests, loadedRows<T>);
}

function loadedRows<T>(
  results: ReadonlyArray<T>,
  fetchMore: (args: UseSkipLimitPaginationArgs) => void,
): LoadedRows<T> {
  return {
    kind: 'Complete',
    results,
    fetchMore: (count) => fetchMore({ skip: results.length, limit: count }),
  };
}
