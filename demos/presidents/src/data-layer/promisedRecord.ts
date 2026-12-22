import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

/** Early cleanup disposes the selected fields as soon as they arrive. */
export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  noSelectionSet: () => wrapper,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T extends object>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});

export const promisedRecords = <R>(
  wrapper: PromiseWrapper<ReadonlyArray<R>>,
) => ({
  noSelectionSet: () => wrapper,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(
      mapPromiseWrapper(wrapper, (rows) =>
        joinCleanups(...rows.map(construct)),
      ),
    ),
  readerSelectionSet: <C, T extends object>(
    constructed: PromiseWrapper<ReadonlyArray<C>>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, (rows) => rows.map(read)),
});
