import type { ItemCleanupPair } from '@isograph/disposable-types';
import { describe, expect, test, vi } from 'vitest';
import {
  getPromiseState,
  mapPromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '../src/index';

/** A promise and the functions that settle it. */
function deferred<T>(): {
  readonly promise: Promise<T>;
  readonly resolve: (value: T) => void;
  readonly reject: (error: unknown) => void;
} {
  let resolve: (value: T) => void = () => {};
  let reject: (error: unknown) => void = () => {};
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const item = { name: 'item' };
const message = 'A transposed cleanup should only be called once.';

describe('transpose', () => {
  /** A `transpose` of a pending value, and what its `construct` uses. */
  function pending() {
    const value = deferred<string>();
    const innerCleanup = vi.fn();
    const construct = vi.fn(
      (_value: string): ItemCleanupPair<typeof item> => [item, innerCleanup],
    );
    const [transposed, cleanup] = transpose(
      wrapPromise(value.promise),
      construct,
    );
    return { value, construct, innerCleanup, transposed, cleanup };
  }

  test('resolve, then cleanup', async () => {
    const { value, construct, innerCleanup, transposed, cleanup } = pending();
    expect(getPromiseState(transposed).kind).toBe('Pending');

    value.resolve('value');
    await expect(transposed.promise).resolves.toBe(item);
    expect(getPromiseState(transposed)).toEqual({ kind: 'Ok', value: item });
    expect(construct.mock.calls).toEqual([['value']]);
    expect(innerCleanup).not.toHaveBeenCalled();

    cleanup();
    expect(innerCleanup).toHaveBeenCalledTimes(1);
  });

  test('cleanup, then resolve', async () => {
    const { value, construct, transposed, cleanup } = pending();

    cleanup();
    const [later] = transpose(wrapPromise(value.promise), () => [
      item,
      () => {},
    ]);
    value.resolve('value');
    await later.promise;
    expect(construct).not.toHaveBeenCalled();
    expect(getPromiseState(transposed).kind).toBe('Pending');
  });

  test('a cleanup during `construct` cleans up the item', async () => {
    const { value, construct, innerCleanup, transposed, cleanup } = pending();
    construct.mockImplementation(() => {
      cleanup();
      return [item, innerCleanup];
    });

    value.resolve('value');
    await transposed.promise;
    expect(innerCleanup).toHaveBeenCalledTimes(1);
  });

  test('reject, then cleanup', async () => {
    const { value, transposed, cleanup } = pending();
    const error = new Error('rejected');

    value.reject(error);
    await expect(transposed.promise).rejects.toBe(error);
    expect(getPromiseState(transposed)).toEqual({ kind: 'Err', error });
    expect(() => cleanup()).not.toThrow();
  });

  test('cleanup, then reject', async () => {
    const { value, transposed, cleanup } = pending();
    const error = new Error('rejected');

    expect(() => cleanup()).not.toThrow();
    value.reject(error);
    await expect(transposed.promise).rejects.toBe(error);
    expect(getPromiseState(transposed)).toEqual({ kind: 'Err', error });
  });

  test('an error of `construct` rejects a pending wrapper', async () => {
    const value = deferred<string>();
    const error = new Error('constructing');
    const [transposed] = transpose(wrapPromise(value.promise), () => {
      throw error;
    });

    value.resolve('value');
    await expect(transposed.promise).rejects.toBe(error);
  });

  test('a second cleanup before the resolve throws', () => {
    const { cleanup } = pending();

    cleanup();
    expect(() => cleanup()).toThrow(message);
  });

  test('a second cleanup after the resolve throws', async () => {
    const { value, innerCleanup, transposed, cleanup } = pending();

    value.resolve('value');
    await transposed.promise;
    cleanup();
    expect(() => cleanup()).toThrow(message);
    expect(innerCleanup).toHaveBeenCalledTimes(1);
  });

  test('an already-resolved wrapper transposes synchronously', () => {
    const innerCleanup = vi.fn();
    const [transposed, cleanup] = transpose(
      wrapResolvedValue('value'),
      (): ItemCleanupPair<typeof item> => [item, innerCleanup],
    );
    expect(transposed.result).toEqual({ kind: 'Ok', value: item });

    cleanup();
    expect(innerCleanup).toHaveBeenCalledTimes(1);
  });
});

test('mapError maps the error of a pending and of a rejected wrapper', async () => {
  const wrapper = wrapPromise(Promise.reject('offline'));
  const map = () =>
    mapPromiseWrapper(
      wrapper,
      () => {},
      (error) => ({ error }),
    );
  const failure = { kind: 'Err', error: { error: 'offline' } };

  const pending = map();
  expect(pending.result).toBeNull();
  await expect(pending.promise).rejects.toEqual(failure.error);
  expect(pending.result).toEqual(failure);

  const rejected = map();
  expect(rejected.result).toEqual(failure);
  await expect(rejected.promise).rejects.toEqual(failure.error);
});

describe('wrapPromise', () => {
  test('a rejection callback on the promise reads the error', async () => {
    const pending = deferred<typeof item>();
    const wrapper = wrapPromise(pending.promise);
    const error = new Error('rejected');
    const state = wrapper.promise.catch(() => getPromiseState(wrapper));

    pending.reject(error);
    expect(await state).toEqual({ kind: 'Err', error });
  });
});
