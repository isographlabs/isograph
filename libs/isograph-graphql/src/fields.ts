import {
  type ItemCleanupPair,
  joinCleanupsOfArray,
} from '@isograph/disposable-types';
import {
  type Cell,
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';
import { keyOfSelf } from './records';
import type { GraphQLStore } from './store';

type FieldInput = {
  readonly self: unknown;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [parameter: string]: unknown;
  };
};

/**
 * The function of a field without a selection set under it. `name` is the
 * name of the field in the schema, which can differ from its iso name. The
 * cell is pending while the store has no value, and each write of the field
 * sets it.
 */
export const readScalar =
  (name: string) =>
  ({
    self,
    parameters: { graphqlStore, ...args },
  }: FieldInput): Cell<PromiseWrapper<unknown>> =>
    graphqlStore.cell(keyOfSelf(self), name, args);

/**
 * The store has no static type for a record, so `constructRecord` may take a
 * record of any type.
 */
type ConstructRecord<C> = (record: never) => ItemCleanupPair<C>;

const readLinkAs =
  (recordOf: (linked: unknown) => unknown) =>
  (name: string) =>
  (input: FieldInput) => {
    // The promise of a pending cell settles with the first value of the cell,
    // and a later value does not change this wrapper.
    const linked = readScalar(name)(input).getUnsafe();
    return {
      mergedSelectionSet: <C>(
        constructRecord: ConstructRecord<C>,
      ): ItemCleanupPair<PromiseWrapper<C>> =>
        transpose(
          mapPromiseWrapper(linked, (value) =>
            constructRecord(recordOf(value) as never),
          ),
        ),
      readerSelectionSet: <C, T>(
        constructed: PromiseWrapper<C>,
        read: (constructedRecord: C) => T,
      ): PromiseWrapper<T> => mapPromiseWrapper(constructed, read),
    };
  };

/**
 * The function of a field whose value is one record. The selection set under
 * the field is applied when the field has its first value. A later value of
 * the field is not followed.
 */
export const readLink = readLinkAs((linked) => linked);

/**
 * The function of a field whose value is a record or `null`. Its record is an
 * `Option`.
 */
export const readOptionalLink = readLinkAs((linked) =>
  linked == null
    ? { kind: 'Option.None', value: null }
    : { kind: 'Option.Some', value: linked },
);

function listOfRecords(linked: unknown): ReadonlyArray<unknown> {
  if (!Array.isArray(linked)) {
    throw new Error('A value of a linked field in the store is not a list.');
  }
  return linked;
}

/**
 * The function of a field whose value is a list of records. The selection set
 * under the field is applied to each record of the first value of the field.
 */
export const readLinks = (name: string) => (input: FieldInput) => {
  const linked = readScalar(name)(input).getUnsafe();
  return {
    mergedSelectionSet: <C>(
      constructRecord: ConstructRecord<C>,
    ): ItemCleanupPair<PromiseWrapper<ReadonlyArray<C>>> =>
      transpose(
        mapPromiseWrapper(linked, (value) =>
          joinCleanupsOfArray(
            listOfRecords(value).map((record) =>
              constructRecord(record as never),
            ),
          ),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<ReadonlyArray<C>>,
      read: (constructedRecord: C) => T,
    ): PromiseWrapper<ReadonlyArray<T>> =>
      mapPromiseWrapper(constructed, (items) => items.map(read)),
  };
};
