import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  createCell,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import { useCell } from './useCell';

/**
 * Requests made one after another. `values` holds the value of each request
 * that succeeded, oldest first. `latest` is the request that is still in
 * flight or that failed.
 */
export type Requests<T, TArgs> = { readonly values: ReadonlyArray<T> } & (
  | { readonly kind: 'Pending'; readonly latest: PromiseWrapper<T> }
  | { readonly kind: 'Loaded'; readonly fetchMore: (args: TArgs) => void }
  | {
      readonly kind: 'Failed';
      readonly latest: PromiseWrapper<T>;
      readonly error: unknown;
      readonly retry: () => void;
    }
);

/**
 * Starts the first request. A `fetchMore` or `retry` from an earlier state
 * does nothing. The cleanup disposes every request.
 */
export function createRequests<T, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<T>>,
  firstArgs: NoInfer<TArgs>,
): ItemCleanupPair<ReadonlyCell<Requests<T, TArgs>>> {
  let owned: ReadonlyArray<ItemCleanupPair<PromiseWrapper<T>>> = [];

  function start(
    previous: typeof owned,
    values: ReadonlyArray<T>,
    args: TArgs,
  ): Requests<T, TArgs> {
    const request = load(args);
    const [latest, cleanup] = request;
    owned = [...previous, request];
    const isCurrent = () => owned.at(-1) === request;

    latest.promise.then(
      (value) => {
        if (!isCurrent()) return;
        const loaded = [...values, value];
        state.set({
          kind: 'Loaded',
          values: loaded,
          fetchMore(nextArgs) {
            if (!isCurrent()) return;
            state.set(start(owned, loaded, nextArgs));
          },
        });
      },
      (error: unknown) => {
        if (!isCurrent()) return;
        state.set({
          kind: 'Failed',
          values,
          latest,
          error,
          retry() {
            if (!isCurrent()) return;
            const pending = start(previous, values, args);
            cleanup();
            state.set(pending);
          },
        });
      },
    );
    return { kind: 'Pending', values, latest };
  }

  const state = createCell(start([], [], firstArgs));
  return [
    state,
    () => {
      const [, cleanup] = joinCleanups(...owned);
      owned = [];
      cleanup();
    },
  ];
}

export function useOneRequestInFlight<T, TArgs>(
  requests: ReadonlyCell<Requests<T, TArgs>>,
): Requests<T, TArgs> {
  return useCell(requests);
}
