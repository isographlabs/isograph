import { wrapPromise } from '@isograph/runtime';
import { expect, test } from 'vitest';
import { paginated } from '../src/index';

test('two readers get their own objects for each record they load', async () => {
  const field = paginated((letter: string) => [
    wrapPromise(Promise.resolve(letter)),
    () => {},
  ]);
  const [loadConstructed] = field.mergedSelectionSet((letter: string) => [
    letter.toUpperCase(),
    () => {},
  ]);
  const loadUpper = field.readerSelectionSet(loadConstructed, (letter) => ({
    upper: letter,
  }));
  const loadLength = field.readerSelectionSet(loadConstructed, (letter) => ({
    length: letter.length,
  }));

  expect(await loadUpper('a')[0].promise).toEqual({ upper: 'A' });
  expect(await loadUpper('b')[0].promise).toEqual({ upper: 'B' });
  expect(await loadLength('a')[0].promise).toEqual({ length: 1 });
});

test('the cleanup of a loaded record disposes its fields and its request', async () => {
  const disposed: string[] = [];
  const field = paginated((letter: string) => [
    wrapPromise(Promise.resolve(letter)),
    () => disposed.push(`request ${letter}`),
  ]);
  const [loadConstructed, disposeField] = field.mergedSelectionSet(
    (letter: string) => [letter, () => disposed.push(`fields ${letter}`)],
  );
  const load = field.readerSelectionSet(loadConstructed, (letter) => ({
    letter,
  }));
  const [wrapper, cleanup] = load('a');
  await wrapper.promise;

  disposeField();
  expect(disposed).toEqual([]);
  cleanup();
  expect(disposed).toEqual(['fields a', 'request a']);
});
