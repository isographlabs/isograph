import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useDisposableArray } from '@isograph/react-disposable-state';
import {
  createReferenceCountedPointer,
  type ReferenceCountedPointer,
} from '@isograph/reference-counted-pointer';
import type { ReadonlyCell } from '@isograph/runtime';
import { useMemo, useReducer, useRef } from 'react';
import { type AsyncResult, mapAsyncResult } from './asyncResult';

export type Requests<T, TArgs extends ReadonlyArray<unknown>> = {
  /** The value of each request that succeeded, oldest first. */
  readonly values: ReadonlyArray<T>;
  /** The number of requests so far, including retries. */
  readonly requestId: number;
  /** The state of the latest request. */
  readonly latest: AsyncResult<
    {
      /** `null` before the first request. */
      readonly value: T | null;
      readonly fetchMore: (...args: TArgs) => void;
    },
    { readonly retry: () => void }
  >;
};

type Request<T, TArgs> = {
  readonly requestId: number;
  readonly args: TArgs;
  readonly cell: ReadonlyCell<AsyncResult<T>>;
};

/**
 * Makes requests one at a time and keeps their values, such as the pages of a
 * list. `fetchMore` makes the next request, and `retry` repeats a failed one.
 * Unmounting disposes all of them.
 */
export function useOneRequestInFlight<T, TArgs extends ReadonlyArray<unknown>>(
  load: (...args: TArgs) => ItemCleanupPair<ReadonlyCell<AsyncResult<T>>>,
): Requests<T, TArgs> {
  const { entries, setEntries } =
    useDisposableArray<ReferenceCountedPointer<Request<T, TArgs>>>();
  const lastRequestId = useRef(0);
  const [changeCount, rerender] = useReducer((count: number) => count + 1, 0);
  const latestRequest = entries.at(-1)?.[0].getItemIfNotDisposed();

  return useMemo(() => {
    const values: Array<T> = [];
    for (const [pointer] of entries) {
      const state = pointer.getItemIfNotDisposed()?.cell.getUnsafe();
      if (state?.kind === 'Async.Ready' && state.value.kind === 'Result.Ok') {
        values.push(state.value.value);
      }
    }
    const fetchMore = (...args: TArgs) => start(entries, args);
    return {
      values,
      requestId: latestRequest?.requestId ?? 0,
      latest:
        latestRequest == null
          ? {
              kind: 'Async.Ready',
              value: { kind: 'Result.Ok', value: { value: null, fetchMore } },
            }
          : mapAsyncResult(
              latestRequest.cell.getUnsafe(),
              (value) => ({ value, fetchMore }),
              () => ({
                retry: () => start(entries.slice(0, -1), latestRequest.args),
              }),
            ),
    };
    // A cell changes in place, so the number of changes has to be a dependency.
  }, [entries, latestRequest, changeCount, load]);

  function start(previous: typeof entries, args: TArgs): void {
    // The requests of an older render are all disposed.
    if (entries[0]?.[0].isDisposed() === true) return;
    const [cell, cleanup] = load(...args);
    const [, unsubscribe] = cell.subscribe(rerender);
    const requestId = ++lastRequestId.current;
    setEntries([
      ...previous.map(([pointer]) => pointer.cloneIfNotDisposed()!),
      createReferenceCountedPointer([
        { requestId, args, cell },
        () => {
          unsubscribe();
          cleanup();
        },
      ]),
    ]);
  }
}
