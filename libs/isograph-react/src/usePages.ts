import type { ReadonlyCell } from '@isograph/runtime';
import { useMemo } from 'react';
import type { Page } from './paginated';
import { type Requests, useOneRequestInFlight } from './requests';

export type PendingOrFailed<T> = { readonly results: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending' }
  | {
      readonly kind: 'Failed';
      readonly error: unknown;
      readonly retry: () => void;
    }
);

/**
 * Joins the pages into one list. `whenLoaded` must be the same function on
 * every render. The result stays the same object until the requests change.
 */
export function usePages<T, TPageInfo, TArgs, TLoaded>(
  requests: ReadonlyCell<Requests<Page<T, TPageInfo>, TArgs>>,
  whenLoaded: (
    results: ReadonlyArray<T>,
    fetchMore: (args: TArgs) => void,
    lastPage: Page<T, TPageInfo> | undefined,
  ) => TLoaded,
): PendingOrFailed<T> | TLoaded {
  const state = useOneRequestInFlight(requests);
  const { values } = state;
  const results = useMemo(() => values.flatMap(({ edges }) => edges), [values]);
  return useMemo(() => {
    switch (state.kind) {
      case 'Pending':
        return { kind: 'Pending', results };
      case 'Failed':
        return {
          kind: 'Failed',
          results,
          error: state.error,
          retry: state.retry,
        };
      case 'Loaded':
        return whenLoaded(results, state.fetchMore, state.values.at(-1));
    }
  }, [state, results, whenLoaded]);
}
