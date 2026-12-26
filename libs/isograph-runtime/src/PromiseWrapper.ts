import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

export type Result<T, E> =
  | {
      readonly kind: 'Ok';
      readonly value: T;
    }
  | {
      readonly kind: 'Err';
      readonly error: E;
    };

/**
 * When `promise` settles, `result` records the value or error before any
 * callbacks attached after construction run.
 */
export type PromiseWrapper<T, E = unknown> = {
  readonly promise: Promise<T>;
  readonly result: Result<T, E> | null;
};

type MutablePromiseWrapper<T, E> = PromiseWrapper<T, E> & {
  result: Result<T, E> | null;
};

export interface PromiseWrapperOk<T, E = unknown> extends PromiseWrapper<T, E> {
  readonly result: {
    readonly kind: 'Ok';
    readonly value: T;
  };
}

export function wrapPromise<T>(
  promise: Promise<T>,
): PromiseWrapper<T, unknown> {
  return wrapPromiseWithResult(promise, null);
}

/** A wrapper that holds `result` until `promise` settles. */
function wrapPromiseWithResult<T, E>(
  promise: Promise<T>,
  result: Result<T, E> | null,
): PromiseWrapper<T, E> {
  const wrapper: MutablePromiseWrapper<T, E> = { promise, result };
  promise.then(
    (value) => {
      wrapper.result = { kind: 'Ok', value };
    },
    (error: unknown) => {
      wrapper.result = { kind: 'Err', error: error as E };
    },
  );
  return wrapper;
}

/**
 * The value must be non-thenable. A promise adopts a thenable's eventual
 * result, but a synchronous read returns the object itself.
 */
export function wrapResolvedValue<T>(value: T): PromiseWrapperOk<T, never> {
  return {
    promise: Promise.resolve(value),
    result: {
      kind: 'Ok',
      value,
    },
  };
}

export function readPromise<T, E>(p: PromiseWrapper<T, E>): T {
  const { result } = p;
  if (result != null) {
    if (result.kind === 'Ok') {
      return result.value;
    } else {
      throw result.error;
    }
  }

  throw p.promise;
}

export type PromiseState<T, E> =
  | {
      readonly kind: 'Pending';
      readonly promise: Promise<T>;
    }
  | Result<T, E>;

export function getPromiseState<T, E>(
  p: PromiseWrapper<T, E>,
): PromiseState<T, E> {
  if (p.result != null) {
    return p.result;
  }
  return {
    kind: 'Pending',
    promise: p.promise,
  };
}

/**
 * The mapper must return a non-thenable value. It runs synchronously when the
 * value is available, so a read does not suspend. A mapper exception escapes
 * immediately in that case and rejects the mapped promise in the pending case.
 * A rejected wrapper keeps its original error unless `mapError` maps it.
 */
export function mapPromiseWrapper<T, U, E, F = E>(
  wrapper: PromiseWrapper<T, E>,
  f: (value: T) => U,
  mapError: (error: E) => F = (error) => error as E & F,
): PromiseWrapper<U, NoInfer<F>> {
  const state = getPromiseState(wrapper);
  switch (state.kind) {
    case 'Ok':
      return wrapResolvedValue(f(state.value));
    case 'Err': {
      const error = mapError(state.error);
      return wrapPromiseWithResult<U, F>(Promise.reject(error), {
        kind: 'Err',
        error,
      });
    }
    case 'Pending':
      return wrapPromiseWithResult<U, F>(
        state.promise.then(f, (error: E) => {
          throw mapError(error);
        }),
        null,
      );
  }
}

type TransposeStatus =
  | { readonly kind: 'Waiting' }
  | { readonly kind: 'Arrived'; readonly cleanup: CleanupFn }
  | { readonly kind: 'Cleared' };

/**
 * Calls `construct` with the value of `wrapper` when it arrives. The returned
 * wrapper has the item that `construct` returns, and the returned cleanup runs
 * the cleanup of this item. If the returned cleanup runs before the value
 * arrives, `construct` is not called and the promise never resolves. The
 * returned wrapper rejects with the same error when `wrapper` rejects.
 */
export function transpose<T, U>(
  wrapper: PromiseWrapper<T>,
  construct: (value: T) => ItemCleanupPair<U>,
): ItemCleanupPair<PromiseWrapper<U>> {
  let status: TransposeStatus = { kind: 'Waiting' };
  const isCleared = () => status.kind === 'Cleared';
  const constructItem = (value: T): U => {
    const [item, cleanup] = construct(value);
    if (isCleared()) {
      cleanup();
    } else {
      status = { kind: 'Arrived', cleanup };
    }
    return item;
  };
  const state = getPromiseState(wrapper);
  const transposed =
    state.kind === 'Pending'
      ? wrapPromise(
          state.promise.then((value) =>
            isCleared() ? new Promise<never>(() => {}) : constructItem(value),
          ),
        )
      : mapPromiseWrapper(wrapper, constructItem);
  return [
    transposed,
    () => {
      const previous = status;
      status = { kind: 'Cleared' };
      switch (previous.kind) {
        case 'Waiting':
          return;
        case 'Arrived':
          previous.cleanup();
          return;
        case 'Cleared':
          throw new Error('A transposed cleanup should only be called once.');
      }
    },
  ];
}
