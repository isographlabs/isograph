export type AnyError = any;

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
 * When `result` is non-null, `promise` settles with it. When a callback that is
 * attached to `promise` after the wrapper exists runs, `result` is non-null.
 */
export type PromiseWrapper<T, E = any> = {
  readonly promise: Promise<T>;
  readonly result: Result<T, E> | null;
};

type MutablePromiseWrapper<T, E> = PromiseWrapper<T, E> & {
  result: Result<T, E> | null;
};

export interface PromiseWrapperOk<T, E = any> extends PromiseWrapper<T, E> {
  readonly result: {
    readonly kind: 'Ok';
    readonly value: T;
  };
}

export function wrapPromise<T>(
  promise: Promise<T>,
): PromiseWrapper<T, unknown> {
  // TODO confirm suspense works if the promise is already resolved.
  const wrapper: MutablePromiseWrapper<T, unknown> = { promise, result: null };
  promise.then(
    (value) => {
      wrapper.result = { kind: 'Ok', value };
    },
    (error: unknown) => {
      wrapper.result = { kind: 'Err', error };
    },
  );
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
