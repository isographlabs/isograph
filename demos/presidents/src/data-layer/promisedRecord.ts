import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});
