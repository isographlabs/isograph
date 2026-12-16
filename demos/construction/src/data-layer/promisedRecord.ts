// What the pointer fields of this data layer return.
//
// A field declared with `to` leads from its record to records of another
// entity. Its function returns an object of three functions:
// - `noSelectionSet` returns what a reader gets that selected the field
//   without a selection set.
// - `mergedSelectionSet` is called once if any reader selected the field
//   with a selection set. It receives `constructRecord`, which constructs
//   the fields selected on one record and returns them with their cleanup,
//   and it calls `constructRecord` on each record that the field leads to.
// - `readerSelectionSet` is called once per reader that selected the field
//   with a selection set. It receives what `mergedSelectionSet` returned and
//   that reader's `read` function, and returns the same structure with each
//   record's constructed fields replaced by the reader's object.
//
// The runtime calls these functions and knows nothing else about the field.
// That a record arrives later, can be null, or is one of several is decided
// here: this layer leads to its records through PromiseWrapper.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';

/**
 * A wrapper that settles as `wrapper` does, with `f` of its value. A wrapper
 * that already resolved maps to a resolved wrapper, so reading it does not
 * suspend.
 */
function mapPromiseWrapper<T, U>(
  wrapper: PromiseWrapper<T>,
  f: (value: T) => U,
): PromiseWrapper<U> {
  const result = wrapper.result;
  if (result != null && result.kind === 'Ok') {
    return wrapResolvedValue<U>(f(result.value));
  }
  const mapped = wrapPromise<U>(wrapper.promise.then((value) => f(value)));
  if (result != null) {
    mapped.result = { kind: 'Err', error: result.error };
  }
  return mapped;
}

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

/** A wrapper of the reader's object, or of null when the record is null. */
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

/**
 * The three functions of a field that leads to several records, each through
 * a wrapper of its own. A reader gets a list with one entry per record, each
 * what `promisedRecord` gives for one record.
 */
export const promisedRecords = <R>(
  wrappers: ReadonlyArray<PromiseWrapper<R | null>>,
) => ({
  noSelectionSet: () => wrappers.map(isRecord),
  mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<ReadonlyArray<PromiseWrapper<C | null>>> =>
    joinCleanups(
      ...wrappers.map((wrapper) =>
        constructWhenArrived(wrapper)(constructRecord),
      ),
    ),
  readerSelectionSet: <C, T extends object>(
    constructed: ReadonlyArray<PromiseWrapper<C | null>>,
    read: (constructedRecord: C) => T,
  ): ReadonlyArray<PromiseWrapper<T | null>> =>
    constructed.map((wrapper) => readWhenArrived(wrapper, read)),
});
