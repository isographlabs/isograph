import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

const noop = (): void => {};

/**
 * Constructs the fields selected on the record when it arrives. The cleanup
 * disposes them, on arrival if it ran before the record arrived.
 */
const constructWhenArrived =
  <R>(wrapper: PromiseWrapper<R | null>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<PromiseWrapper<C | null>> =>
    transpose(
      mapPromiseWrapper(
        wrapper,
        (record): ItemCleanupPair<C | null> =>
          record == null ? [null, noop] : constructRecord(record),
      ),
    );

const readWhenArrived = <C, T extends object>(
  constructed: PromiseWrapper<C | null>,
  read: (constructedRecord: C) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(constructed, (constructedRecord) =>
    constructedRecord == null ? null : read(constructedRecord),
  );

const isRecord = <R>(wrapper: PromiseWrapper<R | null>) =>
  mapPromiseWrapper(wrapper, (record) => record != null);

/**
 * The three functions of a field that leads to one record, which arrives
 * later and can be null. A reader with a selection set gets a wrapper of its
 * object, or of null. A reader without one gets a wrapper of whether there
 * is a record.
 */
export const promisedRecord = <R>(wrapper: PromiseWrapper<R | null>) => ({
  noSelectionSet: () => isRecord(wrapper),
  mergedSelectionSet: constructWhenArrived(wrapper),
  readerSelectionSet: readWhenArrived,
});
