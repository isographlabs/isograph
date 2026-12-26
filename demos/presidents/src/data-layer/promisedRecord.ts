import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

/** The selected fields are not constructed if the cleanup runs first. */
export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(wrapper, construct),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});

export const promisedRecords = <R>(
  wrapper: PromiseWrapper<ReadonlyArray<R>>,
) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(wrapper, (rows) => joinCleanups(...rows.map(construct))),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<ReadonlyArray<C>>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, (rows) => rows.map(read)),
});
