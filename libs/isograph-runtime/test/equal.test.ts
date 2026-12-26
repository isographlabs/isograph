import { expect, test } from 'vitest';
import { equalArray } from '../src/index';

test.each([
  { a: [], b: [], equal: true },
  { a: [1, NaN], b: [1, NaN], equal: true },
  { a: [1, 2], b: [2, 1], equal: false },
  { a: [1], b: [1, 2], equal: false },
  { a: [1, 2], b: [1], equal: false },
])('the lists $a and $b are equal: $equal', ({ a, b, equal }) => {
  expect(equalArray<number>(Object.is)(a, b)).toBe(equal);
});
