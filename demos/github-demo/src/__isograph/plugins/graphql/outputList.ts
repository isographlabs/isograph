import type { Convert } from './store';

export const outputList =
  <T>(convert: Convert<T>): Convert<ReadonlyArray<T>> =>
  (value) =>
    (value as ReadonlyArray<unknown>).map(convert);
