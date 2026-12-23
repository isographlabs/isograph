import type { ReadonlyCell } from '@isograph/runtime';
import type { Page } from './paginated';
import type { Requests } from './requests';
import { type PendingOrFailed, usePages } from './usePages';

export type PageInfo = {
  readonly hasNextPage: boolean;
  readonly endCursor: string | null;
};

export type UseConnectionSpecPaginationArgs = {
  readonly first: number;
  readonly after: string | null;
};

type LoadedConnection<T> = { readonly results: ReadonlyArray<T> } & (
  | {
      readonly kind: 'HasMoreRecords';
      readonly fetchMore: (count: number) => void;
    }
  | { readonly kind: 'NoMoreRecords' }
);

export type UsePaginationReturnValue<T> =
  | PendingOrFailed<T>
  | LoadedConnection<T>;

export function useConnectionSpecPagination<T>(
  requests: ReadonlyCell<
    Requests<Page<T, PageInfo>, UseConnectionSpecPaginationArgs>
  >,
): UsePaginationReturnValue<T> {
  return usePages(requests, loadedConnection<T>);
}

function loadedConnection<T>(
  results: ReadonlyArray<T>,
  fetchMore: (args: UseConnectionSpecPaginationArgs) => void,
  lastPage: Page<T, PageInfo> | undefined,
): LoadedConnection<T> {
  const pageInfo = lastPage?.pageInfo;
  return pageInfo?.hasNextPage === true
    ? {
        kind: 'HasMoreRecords',
        results,
        fetchMore: (count) =>
          fetchMore({ first: count, after: pageInfo.endCursor }),
      }
    : { kind: 'NoMoreRecords', results };
}
