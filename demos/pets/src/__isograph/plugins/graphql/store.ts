import { joinCleanupsOfArray } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import type { Option } from '../../types';

/** The value is pending until the first write. */
type StoreEntry = {
  readonly read: () => PromiseWrapper<unknown>;
  /** A reader that has a value which is not pending keeps it. */
  readonly write: (value: unknown) => void;
  /**
   * Only for a pending value. Its readers get the error, and later ones wait
   * for the next write.
   */
  readonly writeError: (error: unknown) => void;
};

/**
 * The ID of an object. It is `__ROOT` for the query type. Any other object
 * without the field `id: ID!` has a generated one, such as `Pet:3.stats`.
 */
export type DataId = string;

/** The type and the ID of an object. */
export type StoreLink = {
  readonly __link: DataId;
  readonly __typename: string;
};

/** An entry for each field with its arguments, such as `pet____id___"3"`. */
type StoreRecord = { [parentRecordKey: string]: StoreEntry };

/**
 * The value of an entry is the one in a response, but an object is a
 * `StoreLink`.
 */
export type GraphQLStore = {
  [typename: string]: { [id: DataId]: StoreRecord };
};

/** The ID of the query type. */
export const ROOT_ID = '__ROOT';

function createStoreEntry(): StoreEntry {
  let resolve: (value: unknown) => void;
  let reject: (error: unknown) => void;
  const createPending = () =>
    wrapPromise(
      new Promise<unknown>((resolvePromise, rejectPromise) => {
        resolve = resolvePromise;
        reject = rejectPromise;
      }),
    );
  let wrapper: PromiseWrapper<unknown> = createPending();
  return {
    read: () => wrapper,
    write: (value) => {
      resolve(value);
      wrapper = wrapResolvedValue(value);
    },
    writeError: (error) => {
      reject(error);
      wrapper = createPending();
    },
  };
}

// Without a prototype, `constructor` is an ID like any other.
export const createGraphQLStore = (): GraphQLStore => Object.create(null);

/** GraphQL has `null` or the value itself where iso has an `Option`. */
export function graphqlValue(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(graphqlValue);
  }
  return typeof value === 'object' && value != null && 'value' in value
    ? graphqlValue(value.value)
    : value;
}

/** The arguments of a field, in the order of the schema. */
type Arguments = { readonly [argument: string]: unknown };

export const getParentRecordKey = (field: string, args: Arguments) =>
  Object.entries(args).reduce(
    (key, [name, value]) =>
      `${key}____${name}___${JSON.stringify(graphqlValue(value))}`,
    field,
  );

export function getOrCreateEntry(
  mutableStore: GraphQLStore,
  { __link, __typename }: StoreLink,
  field: string,
  args: Arguments,
): StoreEntry {
  const records = (mutableStore[__typename] ??= Object.create(null));
  const entries = (records[__link] ??= Object.create(null));
  return (entries[getParentRecordKey(field, args)] ??= createStoreEntry());
}

type Input = {
  readonly self: string | null;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: string]: unknown;
  };
};

const read = (
  type: string,
  field: string,
  { self, parameters: { graphqlStore, ...args } }: Input,
) =>
  getOrCreateEntry(
    graphqlStore,
    { __link: self ?? ROOT_ID, __typename: type },
    field,
    args,
  ).read();

/** Makes the value that a reader receives from the one in the store. */
type Convert<T> = (value: unknown) => T;

export const value = <T>(value: unknown) => value as T;

/** The record of an object without the field `id: ID!`. */
export const dataId = (link: unknown): DataId => (link as StoreLink).__link;

export const record = <R extends { readonly id: DataId }>(link: unknown) =>
  ({ id: dataId(link) }) as R;

export const list =
  <T>(convert: Convert<T>): Convert<ReadonlyArray<T>> =>
  (value) =>
    (value as ReadonlyArray<unknown>).map(convert);

export const option =
  <T>(convert: Convert<T>): Convert<Option<T>> =>
  (value) =>
    (value == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: convert(value) }) as Option<T>;

/** The function of a field that contains no object. */
export const readScalar =
  <T>(type: string, field: string, convert: Convert<T>) =>
  (input: Input) =>
    mapPromiseWrapper(read(type, field, input), convert);

/** The function of a field that is one object. */
export const readLink =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      transpose(
        mapPromiseWrapper(read(type, field, input), (link) =>
          construct(convert(link)),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<C>,
      readRecord: (record: C) => T,
    ) => mapPromiseWrapper(constructed, readRecord),
  });

/** The function of a field that is a list of objects. */
export const readLinks =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      transpose(
        mapPromiseWrapper(read(type, field, input), (links) =>
          joinCleanupsOfArray(list(convert)(links).map(construct)),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<ReadonlyArray<C>>,
      readRecord: (record: C) => T,
    ) => mapPromiseWrapper(constructed, (records) => records.map(readRecord)),
  });
