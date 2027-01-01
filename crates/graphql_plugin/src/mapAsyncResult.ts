import type { Async, Result } from '../../types';

export const mapAsyncResult = <T, U>(
  value: Async<Result<T>>,
  f: (value: T) => U,
) =>
  (value.kind === 'Async.Ready' && value.value.kind === 'Result.Ok'
    ? {
        kind: 'Async.Ready',
        value: { kind: 'Result.Ok', value: f(value.value.value) },
      }
    : value) as Async<Result<U>>;
