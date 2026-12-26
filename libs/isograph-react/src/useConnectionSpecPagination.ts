import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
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

export type UsePaginationReturnValue<TEdge> = {
  /** The items of every page, in order. */
  readonly results: ReadonlyArray<TEdge>;
  /**
   * The number of requests so far, including retries. As the `key` of the
   * error boundary around `latest`, it removes the error of an earlier request.
   */
  readonly requestId: number;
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
 * Loads the pages after `firstPage` and joins the edges of all pages. The
 * component loads the first page itself.
 */
export function useConnectionSpecPagination<TEdge, TCursor>(
  load: (
    first: number,
    after: TCursor,
  ) => ItemCleanupPair<
    ReadonlyCell<PromiseWrapper<Connection<TEdge, TCursor>>>
  >,
  firstPage: Connection<TEdge, TCursor>,
): UsePaginationReturnValue<TEdge> {
  const requests = useOneRequestInFlight(load);
  return useMemo(() => {
    const { values, requestId, latest } = requests;
    const results = [...firstPage.edges];
    for (const { edges } of values) {
      for (const edge of edges) {
        results.push(edge);
      }
    }
    return {
      results,
      requestId,
      latest: mapPromiseWrapper(latest, ({ value, fetchMore }) => {
        const { hasNextPage, endCursor }: PageInfo<TCursor> = (
          value ?? firstPage
        ).pageInfo;
        return {
          fetchMore: hasNextPage
            ? (count) => fetchMore(count, endCursor)
            : null,
        };
      }),
    };
  }, [requests, firstPage]);
}
