export type AsyncResult<T, E = unknown> =
  | { readonly kind: 'Async.Pending'; readonly value: unknown }
  | {
      readonly kind: 'Async.Ready';
      readonly value:
        | { readonly kind: 'Result.Err'; readonly value: E }
        | { readonly kind: 'Result.Ok'; readonly value: T };
    };

export function mapAsyncResult<T, U, E, F>(
  state: AsyncResult<T, E>,
  f: (value: T) => U,
  mapError: (error: E) => F,
): AsyncResult<U, F> {
  if (state.kind === 'Async.Pending') return state;
  const result = state.value;
  return {
    kind: 'Async.Ready',
    value:
      result.kind === 'Result.Ok'
        ? { kind: 'Result.Ok', value: f(result.value) }
        : { kind: 'Result.Err', value: mapError(result.value) },
  };
}
