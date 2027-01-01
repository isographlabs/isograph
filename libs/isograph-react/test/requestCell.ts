import type { Cell } from '@isograph/runtime';
import { assert } from 'vitest';
import type { AsyncResult } from '../src/index';

export function requestCell<T>(promise: Promise<T>): Cell<AsyncResult<T>> {
  let state: AsyncResult<T> = { kind: 'Async.Pending', value: null };
  const listeners = new Set<(state: AsyncResult<T>) => void>();
  const cell: Cell<AsyncResult<T>> = {
    getUnsafe: () => state,
    set(next) {
      state = next;
      listeners.forEach((onChange) => onChange(next));
    },
    subscribe(onChange) {
      listeners.add(onChange);
      return [state, () => listeners.delete(onChange)];
    },
  };
  promise.then(
    (value) => cell.set(ok(value)),
    () =>
      cell.set({
        kind: 'Async.Ready',
        value: { kind: 'Result.Err', value: null },
      }),
  );
  return cell;
}

export const ok = <T>(value: T): AsyncResult<T, never> => ({
  kind: 'Async.Ready',
  value: { kind: 'Result.Ok', value },
});

export function readOk<T>(state: AsyncResult<T>): T {
  assert(state.kind === 'Async.Ready' && state.value.kind === 'Result.Ok');
  return state.value.value;
}

export function readErr<E>(state: AsyncResult<unknown, E>): E {
  assert(state.kind === 'Async.Ready' && state.value.kind === 'Result.Err');
  return state.value.value;
}
