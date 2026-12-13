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
 * Invariant:
 * Before the promise is resolved, value becomes non-null.
 */
export type PromiseWrapper<T, E = unknown> = {
  readonly promise: Promise<T>;
  result: Result<T, E> | null;
};

export interface PromiseWrapperOk<T, E = unknown> extends PromiseWrapper<T, E> {
  result: {
    readonly kind: 'Ok';
    readonly value: T;
  };
}

export function wrapPromise<T>(
  promise: Promise<T>,
): PromiseWrapper<T, unknown> {
  const wrapper: PromiseWrapper<T, unknown> = { promise, result: null };
  promise
    .then((v) => {
      wrapper.result = { kind: 'Ok', value: v };
    })
    .catch((e: unknown) => {
      wrapper.result = { kind: 'Err', error: e };
    });
  return wrapper;
}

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
    const resultKind = result;
    if (resultKind.kind === 'Ok') {
      return resultKind.value;
    } else {
      throw resultKind.error;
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

type TransposeStatus =
  | { readonly kind: 'Waiting' }
  | { readonly kind: 'Arrived'; readonly cleanup: CleanupFn }
  /** The cleanup ran before the inner pair arrived, or after `wrapper` rejected. The inner
   * cleanup runs if the pair arrives. */
  | { readonly kind: 'ClearedBeforeArrival' }
  | { readonly kind: 'Cleared' };

/**
 * Converts a promised pair of an item and a cleanup into a pair of a promised item and a
 * cleanup. The returned wrapper resolves with the inner item when `wrapper` resolves, and
 * rejects with the same error when `wrapper` rejects. The returned cleanup runs the inner
 * cleanup once the inner pair exists.
 */
export function transpose<T>(
  wrapper: PromiseWrapper<ItemCleanupPair<T>, unknown>,
): ItemCleanupPair<PromiseWrapper<T, unknown>> {
  let status: TransposeStatus =
    wrapper.result != null && wrapper.result.kind === 'Ok'
      ? { kind: 'Arrived', cleanup: wrapper.result.value[1] }
      : { kind: 'Waiting' };
  const transposed = wrapPromise<T>(
    wrapper.promise.then(([item, cleanup]) => {
      switch (status.kind) {
        case 'Waiting':
          status = { kind: 'Arrived', cleanup };
          break;
        case 'ClearedBeforeArrival':
          status = { kind: 'Cleared' };
          cleanup();
          break;
        case 'Arrived':
        case 'Cleared':
          break;
      }
      return item;
    }),
  );
  if (wrapper.result != null) {
    transposed.result =
      wrapper.result.kind === 'Ok'
        ? { kind: 'Ok', value: wrapper.result.value[0] }
        : { kind: 'Err', error: wrapper.result.error };
  }
  return [
    transposed,
    () => {
      switch (status.kind) {
        case 'Waiting':
          status = { kind: 'ClearedBeforeArrival' };
          return;
        case 'Arrived': {
          const cleanup = status.cleanup;
          status = { kind: 'Cleared' };
          cleanup();
          return;
        }
        case 'ClearedBeforeArrival':
        case 'Cleared':
          throw new Error('A transposed cleanup should only be called once.');
      }
    },
  ];
}
