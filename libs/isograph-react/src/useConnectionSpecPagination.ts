import type { ItemCleanupPair } from '@isograph/disposable-types';
import { mapPromiseWrapper, type PromiseWrapper } from '@isograph/runtime';
import { useMemo } from 'react';
import { useOneRequestInFlight } from './useOneRequestInFlight';

type PageInfo<TCursor> = {
  readonly hasNextPage: boolean;
  readonly endCursor: TCursor;
};

type Connection<TEdge, TCursor> = {
  readonly edges: ReadonlyArray<TEdge>;
  readonly pageInfo: PageInfo<TCursor>;
};

export type UseConnectionSpecPaginationArgs<TCursor> = {
  readonly first: number;
  readonly after: TCursor;
};

export type UsePaginationReturnValue<TEdge> = {
  /** The items of every page that the hook loaded, in order. */
  readonly results: ReadonlyArray<TEdge>;
  /** The state of the latest request. */
  readonly latest: PromiseWrapper<
    {
      /** `null` when there are no more records. */
      readonly fetchMore: ((count: number) => void) | null;
    },
    { readonly error: unknown; readonly retry: () => void }
  >;
};

/**
 * Loads the later pages of a connection and joins their edges. The component
 * loads the first page itself and passes its `pageInfo` as `initialState`.
 */
export function useConnectionSpecPagination<TEdge, TCursor>(
  load: (
    args: UseConnectionSpecPaginationArgs<TCursor>,
  ) => ItemCleanupPair<PromiseWrapper<Connection<TEdge, TCursor>>>,
  initialState: PageInfo<TCursor>,
): UsePaginationReturnValue<TEdge> {
  const requests = useOneRequestInFlight(load);
  return useMemo(() => {
    const { values, latest } = requests;
    const results: Array<TEdge> = [];
    for (const { edges } of values) {
      for (const edge of edges) {
        results.push(edge);
      }
    }
    return {
      results,
      latest: mapPromiseWrapper(latest, ({ value, fetchMore }) => {
        const { hasNextPage, endCursor }: PageInfo<TCursor> =
          value?.pageInfo ?? initialState;
        return {
          fetchMore: hasNextPage
            ? (count) => fetchMore({ first: count, after: endCursor })
            : null,
        };
      }),
    };
  }, [requests, initialState]);
}
