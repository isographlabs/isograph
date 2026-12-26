import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';

type Construct<C> = (record: never) => ItemCleanupPair<C>;

type SingleRecord = {
  readonly mergedSelectionSet: <C>(
    construct: Construct<C>,
  ) => ItemCleanupPair<C>;
  readonly readerSelectionSet: <C, T>(
    constructed: C,
    read: (record: C) => T,
  ) => T;
};

type Records = {
  readonly mergedSelectionSet: <C>(
    construct: Construct<C>,
  ) => ItemCleanupPair<ReadonlyArray<C>>;
  readonly readerSelectionSet: <C, T>(
    constructed: ReadonlyArray<C>,
    read: (record: C) => T,
  ) => ReadonlyArray<T>;
};

/** The value is `null` if the server sent `null` for the list. */
type NullableRecords = {
  readonly mergedSelectionSet: <C>(
    construct: Construct<C>,
  ) => ItemCleanupPair<ReadonlyArray<C> | null>;
  readonly readerSelectionSet: <C, T>(
    constructed: ReadonlyArray<C> | null,
    read: (record: C) => T,
  ) => ReadonlyArray<T> | null;
};

type Request = {
  readonly mergedSelectionSet: <C>(
    construct: Construct<C>,
  ) => ItemCleanupPair<PromiseWrapper<C>>;
  readonly readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => PromiseWrapper<T>;
};

/** The function of `Root.query`. */
export const request = (): readonly [Request, CleanupFn] =>
  notImplemented('request');

/** The function of a field whose GraphQL type is not a list. */
export const readRecord = (): SingleRecord => notImplemented('readRecord');

/** The function of a field with a GraphQL type like `[Pet!]!`. */
export const readRecords = (): Records => notImplemented('readRecords');

/** The function of a field with a GraphQL type like `[Pet!]`. */
export const readNullableRecords = (): NullableRecords =>
  notImplemented('readNullableRecords');

function notImplemented(name: string): never {
  throw new Error(`\`${name}\` of @isograph/graphql is not implemented.`);
}
