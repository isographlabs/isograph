import { joinCleanupsOfArray } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import type { Option } from '../../types';
import type { ConvertInput } from './input';

/**
 * The ID of an object. It is `__ROOT` for the query type. Any other object
 * whose `id` is not a string has a generated one, such as `Pet:3.stats`.
 */
export type DataId = string;

/** The type and the ID of an object. */
export type StoreLink = {
  readonly __link: DataId;
  readonly __typename: string;
};

/**
 * A value for each field with its arguments, such as `pet____id___"3"`. It is
 * the one in the response, but an object is a `StoreLink`.
 */
type StoreRecord = { [parentRecordKey: string]: unknown };

export type GraphQLStore = {
  readonly data: { [typename: string]: { [id: DataId]: StoreRecord } };
  /** The fields that wait for a value of a record. */
  readonly subscriptions: Set<{
    readonly link: StoreLink;
    readonly callback: () => void;
  }>;
  /**
   * The requests of the plans that run now. The last one is the innermost. A
   * field that waits fails with it.
   */
  readonly requests: Array<Promise<void>>;
};

/** The IDs of the records that a response has, for each type. */
export type EncounteredIds = Map<string, Set<DataId>>;

export const ROOT_ID = '__ROOT';

// An ID comes from the server and can be `constructor` or `__proto__`. An
// object without a prototype has no value for them.
export const createGraphQLStore = (): GraphQLStore => ({
  data: Object.create(null),
  subscriptions: new Set(),
  requests: [],
});

export function getOrInsertRecord(
  mutableStore: GraphQLStore,
  { __link, __typename }: StoreLink,
): StoreRecord {
  const recordsById = (mutableStore.data[__typename] ??= Object.create(null));
  return (recordsById[__link] ??= Object.create(null));
}

function subscribeToAnyChangesToRecord(
  { subscriptions: mutableSubscriptions }: GraphQLStore,
  link: StoreLink,
  callback: () => void,
): () => void {
  const subscription = { link, callback };
  mutableSubscriptions.add(subscription);
  return () => {
    mutableSubscriptions.delete(subscription);
  };
}

export function callSubscriptions(
  { subscriptions }: GraphQLStore,
  encounteredIds: EncounteredIds,
): void {
  subscriptions.forEach(({ link, callback }) => {
    if (encounteredIds.get(link.__typename)?.has(link.__link) === true) {
      callback();
    }
  });
}

/**
 * `args` are in the order of the schema, with the values that the server
 * receives. An argument that is left out counts as `null`.
 */
export const getParentRecordKey = (
  field: string,
  args: ReadonlyArray<readonly [name: string, value: unknown]>,
): string =>
  args.reduce(
    (key, [name, value]) =>
      `${key}____${name}___${JSON.stringify(value ?? null)}`,
    field,
  );

/** The value of an object. If its type is a struct, the value has `id`. */
export type ObjectValue = DataId | { readonly id: DataId };

/** `self` is an object of the type `type`, or `null` for the query type. */
const linkOf = (type: string, self: ObjectValue | null): StoreLink => ({
  __link:
    self != null && typeof self === 'object' ? self.id : (self ?? ROOT_ID),
  __typename: type,
});

type Input = {
  readonly self: DataId | null;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: string]: unknown;
  };
};

/** The arguments of a field, in the order of the schema. */
type Arguments = ReadonlyArray<readonly [name: string, convert: ConvertInput]>;

/**
 * The value of a field in the store. If there is none, the promise waits until
 * a response has it, and rejects if the innermost request fails.
 */
function read<V>(
  type: string,
  field: string,
  args: Arguments,
  { self, parameters }: Input,
): PromiseWrapper<V> {
  const { graphqlStore: mutableStore } = parameters;
  const link = linkOf(type, self);
  const key = getParentRecordKey(
    field,
    args.map(([name, convert]) => [name, convert(parameters[name])]),
  );
  const lookUp = () =>
    mutableStore.data[link.__typename]?.[link.__link]?.[key] as V | undefined;
  const value = lookUp();
  if (value !== undefined) {
    return wrapResolvedValue(value);
  }
  return wrapPromise(
    new Promise<V>((resolve, reject) => {
      const unsubscribe = subscribeToAnyChangesToRecord(
        mutableStore,
        link,
        () => {
          const value = lookUp();
          if (value !== undefined) {
            unsubscribe();
            resolve(value);
          }
        },
      );
      mutableStore.requests.at(-1)?.catch((error: unknown) => {
        unsubscribe();
        reject(error);
      });
    }),
  );
}

export const value = <T>(value: T) => value;

/** The store has the name of an enum value in the schema. */
export const enumValue =
  <T extends { readonly kind: string }>(type: string) =>
  (value: string) =>
    ({ kind: `${type}.${value}`, value: null }) as unknown as T;

/** The record of an object without the field `id: ID!`. */
export const dataId = (link: StoreLink) => link.__link;

export const record = <R extends { readonly id: DataId }>(link: StoreLink) =>
  ({ id: link.__link }) as R;

export const list =
  <V, T>(convert: (value: V) => T) =>
  (values: ReadonlyArray<V>): ReadonlyArray<T> =>
    values.map(convert);

export const option =
  <V, T>(convert: (value: V) => T) =>
  (value: V | null): Option<T> =>
    (value == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: convert(value) }) as Option<T>;

/**
 * The function of a field that contains no object. `convert` makes the value
 * that a reader receives from the one in the store.
 */
export const readScalar =
  <V, T>(
    type: string,
    field: string,
    args: Arguments,
    convert: (value: V) => T,
  ) =>
  (input: Input) =>
    mapPromiseWrapper(read<V>(type, field, args, input), convert);

/**
 * `construct` with the request that is the innermost one now. The value of a
 * link can come from another request after the plan ended, and the fields below
 * the link fail with the request of their own plan. If `construct` throws, the
 * requests that it added are removed too.
 */
function withInnermostRequest<V, C>(
  { requests: mutableRequests }: GraphQLStore,
  construct: (value: V) => C,
): (value: V) => C {
  const request = mutableRequests.at(-1);
  if (request === undefined) {
    return construct;
  }
  return (value) => {
    const { length } = mutableRequests;
    mutableRequests.push(request);
    try {
      return construct(value);
    } finally {
      mutableRequests.length = length;
    }
  };
}

/** The function of a field that is one object. */
export const readLink =
  <L extends StoreLink | null, R>(
    type: string,
    field: string,
    args: Arguments,
    convert: (link: L) => R,
  ) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      transpose(
        mapPromiseWrapper(
          read<L>(type, field, args, input),
          withInnermostRequest(input.parameters.graphqlStore, (link) =>
            construct(convert(link)),
          ),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<C>,
      readRecord: (record: C) => T,
    ) => mapPromiseWrapper(constructed, readRecord),
  });

/** `Option` is for a list that can be `null`. */
type Links<N extends boolean, T> = N extends true
  ? Option<ReadonlyArray<T>>
  : ReadonlyArray<T>;

/** The function of a field that is a list of objects. */
export const readLinks =
  <L extends StoreLink | null, R, N extends boolean>(
    type: string,
    field: string,
    args: Arguments,
    convert: (link: L) => R,
    isNullable: N,
  ) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      transpose(
        mapPromiseWrapper(
          read<ReadonlyArray<L> | null>(type, field, args, input),
          withInnermostRequest(
            input.parameters.graphqlStore,
            (links): readonly [ReadonlyArray<C> | null, () => void] =>
              links == null
                ? [null, () => {}]
                : joinCleanupsOfArray(
                    links.map((link) => construct(convert(link))),
                  ),
          ),
        ),
      ),
    readerSelectionSet: <C, T>(
      constructed: PromiseWrapper<ReadonlyArray<C> | null>,
      readRecord: (record: C) => T,
    ) =>
      mapPromiseWrapper(
        constructed,
        (records) =>
          (isNullable
            ? option(list(readRecord))(records)
            : list(readRecord)(records!)) as Links<N, T>,
      ),
  });
