import type { InfalliblePromise } from './InfalliblePromise';

export type Async<T> =
  | { readonly kind: 'Async.Pending'; readonly value: InfalliblePromise<null> }
  | { readonly kind: 'Async.Ready'; readonly value: T };

export function readAsync<T>(value: Async<T>): T {
  if (value.kind === 'Async.Pending') {
    throw value.value;
  }
  return value.value;
}
