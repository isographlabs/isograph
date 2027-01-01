import { expect, test } from 'vitest';
import { type InfalliblePromise, readAsync } from '../src/index';

test('readAsync returns the payload of Ready and throws the promise of Pending', () => {
  expect(readAsync({ kind: 'Async.Ready', value: 'Makayla' })).toBe('Makayla');

  const promise = Promise.resolve(null) as InfalliblePromise<null>;
  let thrown: unknown;
  try {
    readAsync({ kind: 'Async.Pending', value: promise });
  } catch (error) {
    thrown = error;
  }
  expect(thrown).toBe(promise);
});
