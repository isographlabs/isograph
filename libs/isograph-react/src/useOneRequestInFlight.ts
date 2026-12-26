import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useDisposableArray } from '@isograph/react-disposable-state';
import {
  createReferenceCountedPointer,
  type ReferenceCountedPointer,
} from '@isograph/reference-counted-pointer';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
  wrapResolvedValue,
} from '@isograph/runtime';
import { useMemo, useReducer, useRef } from 'react';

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
  readonly cell: ReadonlyCell<PromiseWrapper<T>>;
};

/**
 * Makes requests one at a time and keeps their values, such as the pages of a
 * list. `fetchMore` makes the next request, and `retry` repeats a failed one.
 * Unmounting disposes all of them.
 */
export function useOneRequestInFlight<T, TArgs extends ReadonlyArray<unknown>>(
  load: (...args: TArgs) => ItemCleanupPair<ReadonlyCell<PromiseWrapper<T>>>,
): Requests<T, TArgs> {
  const { entries, setEntries } =
    useDisposableArray<ReferenceCountedPointer<Request<T, TArgs>>>();
  const lastRequestId = useRef(0);
  const [version, rerender] = useReducer((count: number) => count + 1, 0);
  const latestRequest = entries.at(-1)?.[0].getItemIfNotDisposed();

  return useMemo(() => {
    const values: Array<T> = [];
    for (const [pointer] of entries) {
      const result = pointer.getItemIfNotDisposed()?.cell.getUnsafe().result;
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
              latestRequest.cell.getUnsafe(),
              (value) => ({ value, fetchMore }),
              (error) => ({
                error,
                retry: () => start(entries.slice(0, -1), latestRequest.args),
              }),
            ),
    };
    // `version` changes when a request settles or a cell has another request.
  }, [entries, version, load]);

  function start(previous: typeof entries, args: TArgs): void {
    // The requests of an older render are all disposed.
    if (entries[0]?.[0].isDisposed() === true) return;
    const [cell, cleanup] = load(...args);
    const rerenderWhenSettled = ({ promise }: PromiseWrapper<T>) =>
      promise.then(rerender, rerender);
    const [wrapper, endSubscription] = cell.subscribe((next) => {
      rerender();
      rerenderWhenSettled(next);
    });
    const requestId = ++lastRequestId.current;
    setEntries([
      ...previous.map(([pointer]) => pointer.cloneIfNotDisposed()!),
      createReferenceCountedPointer([
        { requestId, args, cell },
        () => {
          endSubscription();
          cleanup();
        },
      ]),
    ]);
    rerenderWhenSettled(wrapper);
  }
}
