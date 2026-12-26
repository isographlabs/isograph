import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useDisposableArray } from '@isograph/react-disposable-state';
import {
  createReferenceCountedPointer,
  type ReferenceCountedPointer,
} from '@isograph/reference-counted-pointer';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  wrapResolvedValue,
} from '@isograph/runtime';
import { useInsertionEffect, useMemo, useReducer, useRef } from 'react';

export type Requests<T, TArgs extends ReadonlyArray<unknown>> = {
  /** The value of each request that succeeded, oldest first. */
  readonly values: ReadonlyArray<T>;
  /** The number of requests so far, including retries. */
  readonly requestId: number;
  /** The state of the latest request. */
  readonly latest: PromiseWrapper<
    {
      /** `null` before the first request. */
      readonly value: T | null;
      readonly fetchMore: (...args: TArgs) => void;
    },
    { readonly error: unknown; readonly retry: () => void }
  >;
};

type Request<T, TArgs> = {
  readonly requestId: number;
  readonly args: TArgs;
  readonly wrapper: PromiseWrapper<T>;
};

/**
 * Makes requests one at a time and keeps their values, such as the pages of a
 * list. `fetchMore` makes the next request, and `retry` repeats a failed one.
 * Unmounting disposes all of them.
 */
export function useOneRequestInFlight<T, TArgs extends ReadonlyArray<unknown>>(
  load: (...args: TArgs) => ItemCleanupPair<PromiseWrapper<T>>,
): Requests<T, TArgs> {
  const { entries, setEntries } =
    useDisposableArray<ReferenceCountedPointer<Request<T, TArgs>>>();
  const committedEntries = useRef<typeof entries | null>(entries);
  // An insertion effect runs before every layout effect, and a layout effect
  // of a child can call `fetchMore`.
  useInsertionEffect(() => {
    committedEntries.current = entries;
    return () => {
      committedEntries.current = null;
    };
  }, [entries]);
  const lastRequestId = useRef(0);
  const [, rerender] = useReducer((count: number) => count + 1, 0);
  const latestRequest = entries.at(-1)?.[0].getItemIfNotDisposed();

  return useMemo(() => {
    const values: Array<T> = [];
    for (const [pointer] of entries) {
      const result = pointer.getItemIfNotDisposed()?.wrapper.result;
      if (result?.kind === 'Ok') {
        values.push(result.value);
      }
    }
    const fetchMore = (...args: TArgs) => start(entries, args);
    return {
      values,
      requestId: latestRequest?.requestId ?? 0,
      latest:
        latestRequest == null
          ? wrapResolvedValue({ value: null, fetchMore })
          : mapPromiseWrapper(
              latestRequest.wrapper,
              (value) => ({ value, fetchMore }),
              (error) => ({
                error,
                retry: () => start(entries.slice(0, -1), latestRequest.args),
              }),
            ),
    };
    // A wrapper changes in place, so its result has to be a dependency.
  }, [entries, latestRequest?.wrapper.result, load]);

  function start(previous: typeof entries, args: TArgs): void {
    // An older render does not have the requests that came after it.
    if (entries !== committedEntries.current) return;
    // The requests of a hidden component are disposed.
    if (entries[0]?.[0].isDisposed() === true) return;
    const [wrapper, cleanup] = load(...args);
    const requestId = ++lastRequestId.current;
    setEntries([
      ...previous.map(([pointer]) => pointer.cloneIfNotDisposed()!),
      createReferenceCountedPointer([{ requestId, args, wrapper }, cleanup]),
    ]);
    wrapper.promise.then(rerender, rerender);
  }
}
