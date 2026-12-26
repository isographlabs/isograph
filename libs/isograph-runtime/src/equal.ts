import type { Equal } from './isoTypes';

/** Two lists are equal if their items are equal, in order. */
export const equalArray =
  <T>(equal: Equal<T>): Equal<ReadonlyArray<T>> =>
  (a, b) =>
    a.length === b.length && a.every((item, index) => equal(item, b[index]!));
