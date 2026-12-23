import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import {
  createReferenceCountedPointer,
  type ReferenceCountedPointer,
} from '@isograph/reference-counted-pointer';
import {
  type PromiseWrapper,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import {
  useEffect,
  useInsertionEffect,
  useMemo,
  useRef,
  useState,
} from 'react';

/** Requests made one after another. */
export type Requests<T, TArgs> = {
  /** The value of each request that succeeded, oldest first. */
  readonly values: ReadonlyArray<T>;
  /** Pending or failed as the latest request is. */
  readonly latest: PromiseWrapper<
    { readonly fetchMore: ((args: TArgs) => void) | null },
    { readonly error: unknown; readonly retry: () => void }
  >;
};

type Request<T, TArgs> = {
  readonly args: TArgs;
  readonly wrapper: PromiseWrapper<T>;
};

/** Oldest first. Only the last request can be pending or failed. */
type Pointers<T, TArgs> = ReadonlyArray<
  ReferenceCountedPointer<Request<T, TArgs>>
>;

/**
 * Makes no request until `fetchMore` is called. While a request is in flight,
 * and after one failed, an earlier `fetchMore` does nothing. Every request is
 * disposed and the list is empty again when the component unmounts or React
 * runs its effects again.
 *
 * The result stays the same object until a request starts or settles. When
 * `load` changes, the list stays, and the next request calls the new function.
 * Give the component another `key` to start another list.
 */
export function useOneRequestInFlight<T, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<T>>,
): Requests<T, TArgs> {
  const { state, setState } = useUpdatableDisposableState<Pointers<T, TArgs>>();
  const [, rerender] = useState({});
  const committedLoad = useRef<typeof load | null>(null);
  // Differs from `state` once a request has started from `state`.
  const newestState = useRef<typeof state>(UNASSIGNED_STATE);

  useInsertionEffect(() => {
    committedLoad.current = load;
  }, [load]);

  useEffect(
    () => () => {
      newestState.current = UNASSIGNED_STATE;
    },
    [],
  );

  const pointers = state === UNASSIGNED_STATE ? [] : state;
  const requests = pointers.map((pointer) =>
    assertNotDisposed(pointer.getItemIfNotDisposed()),
  );
  const latestRequest = requests.at(-1);
  // A wrapper changes in place, so its result has to be a dependency.
  const latestResult = latestRequest?.wrapper.result;

  return useMemo((): Requests<T, TArgs> => {
    const values = requests.flatMap(({ wrapper: { result } }) =>
      result?.kind === 'Ok' ? [result.value] : [],
    );
    const next = { fetchMore: (args: TArgs) => start(pointers, args) };
    if (latestRequest == null || latestResult?.kind === 'Ok') {
      return { values, latest: wrapResolvedValue(next) };
    }

    const { args, wrapper } = latestRequest;
    const failure = (error: unknown) => ({
      error,
      retry: () => start(pointers.slice(0, -1), args),
    });
    const promise = wrapper.promise.then(
      () => next,
      (error: unknown) => {
        throw failure(error);
      },
    );
    // `promise` rejects only with a `failure`.
    const latest = wrapPromise(promise) as Requests<T, TArgs>['latest'];
    return {
      values,
      latest:
        latestResult == null
          ? latest
          : {
              promise,
              result: { kind: 'Err', error: failure(latestResult.error) },
            },
    };
  }, [state, latestResult]);

  function start(previous: Pointers<T, TArgs>, args: TArgs): void {
    if (committedLoad.current == null) {
      throw new Error('fetchMore was called before the component mounted.');
    }
    if (newestState.current !== state) return;
    const [wrapper, cleanup] = committedLoad.current(args);
    const [nextState, dispose] = joinCleanups(
      ...previous.map((pointer) =>
        assertNotDisposed(pointer.cloneIfNotDisposed()),
      ),
      createReferenceCountedPointer([{ args, wrapper }, cleanup]),
    );
    newestState.current = nextState;
    setState([nextState, dispose]);
    const showResult = () => rerender({});
    wrapper.promise.then(showResult, showResult);
  }
}

function assertNotDisposed<T>(value: T | null): T {
  if (value == null) {
    throw new Error('A request was disposed while its list was in use.');
  }
  return value;
}
