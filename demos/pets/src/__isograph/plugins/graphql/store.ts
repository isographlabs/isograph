import { joinCleanupsOfArray } from '@isograph/disposable-types';
import {
  type Cell,
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
  type Result,
  transpose,
  wrapResolvedValue,
} from '@isograph/runtime';
import type { Option } from '../../types';

/** The value is pending until the first write. */
type StoreCell = ReadonlyCell<PromiseWrapper<unknown>> & {
  readonly write: (value: unknown) => void;
  /**
   * If the value is pending, each reader throws `error` until the next `write`
   * or `clearError`.
   */
  readonly writeError: (error: unknown) => void;
  /** The value is pending again if the cell has an error. */
  readonly clearError: () => void;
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

/** A cell for each field with its arguments, such as `pet____id___"3"`. */
type StoreRecord = { [parentRecordKey: string]: StoreCell };

/**
 * The value of a cell is the one in a response, but an object is a `StoreLink`.
 */
export type GraphQLStore = {
  [typename: string]: { [id: DataId]: StoreRecord };
};

/** The ID of the query type. */
export const ROOT_ID = '__ROOT';

function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<(value: T) => void>();
  return {
    getUnsafe: () => current,
    set: (next) => {
      current = next;
      listeners.forEach((onChange) => onChange(next));
    },
    subscribe: (onChange) => {
      listeners.add(onChange);
      return [current, () => listeners.delete(onChange)];
    },
  };
}

function createPending() {
  let resolve: (value: unknown) => void = () => {};
  let reject: (error: unknown) => void = () => {};
  const wrapper: {
    readonly promise: Promise<unknown>;
    result: Result<unknown, unknown> | null;
  } = {
    promise: new Promise((resolvePromise, rejectPromise) => {
      resolve = resolvePromise;
      reject = rejectPromise;
    }),
    result: null,
  };
  // An error that nobody reads is not an unhandled rejection.
  wrapper.promise.catch(() => {});
  return { wrapper, resolve, reject };
}

function createStoreCell(): StoreCell {
  let last = createPending();
  const { getUnsafe, set, subscribe } = createCell<PromiseWrapper<unknown>>(
    last.wrapper,
  );
  return {
    getUnsafe,
    subscribe,
    write: (value) => {
      const { wrapper, resolve } = last;
      if (wrapper.result == null) {
        // The promise tells the readers, so the cell keeps this wrapper.
        wrapper.result = { kind: 'Ok', value };
        resolve(value);
      } else {
        const next = wrapResolvedValue(value);
        const { result } = getUnsafe();
        if (JSON.stringify(next.result) !== JSON.stringify(result)) {
          set(next);
        }
      }
    },
    writeError: (error) => {
      const { wrapper, reject } = last;
      if (wrapper.result == null) {
        wrapper.result = { kind: 'Err', error };
        reject(error);
      }
    },
    clearError: () => {
      if (getUnsafe().result?.kind === 'Err') {
        last = createPending();
        set(last.wrapper);
      }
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

export function getOrCreateCell(
  mutableStore: GraphQLStore,
  { __link, __typename }: StoreLink,
  field: string,
  args: Arguments,
): StoreCell {
  const records = (mutableStore[__typename] ??= Object.create(null));
  const cells = (records[__link] ??= Object.create(null));
  return (cells[getParentRecordKey(field, args)] ??= createStoreCell());
}

type Input = {
  readonly self: string | null;
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: string]: unknown;
  };
};

const cellOf = (
  type: string,
  field: string,
  { self, parameters: { graphqlStore, ...args } }: Input,
) =>
  getOrCreateCell(
    graphqlStore,
    { __link: self ?? ROOT_ID, __typename: type },
    field,
    args,
  );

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

/**
 * `getUnsafe` returns the same result until `cell` changes, as React requires.
 */
function mapCell<T, U>(
  cell: ReadonlyCell<PromiseWrapper<T>>,
  f: (value: T) => U,
): ReadonlyCell<PromiseWrapper<U>> {
  let last: readonly [PromiseWrapper<T>, PromiseWrapper<U>] | null = null;
  const map = (wrapper: PromiseWrapper<T>) => {
    if (last?.[0] !== wrapper) {
      last = [wrapper, mapPromiseWrapper(wrapper, f)];
    }
    return last[1];
  };
  return {
    getUnsafe: () => map(cell.getUnsafe()),
    subscribe: (onChange) => {
      const [current, cleanup] = cell.subscribe((next) => onChange(map(next)));
      return [map(current), cleanup];
    },
  };
}

/**
 * The cell holds what `construct` returned for the latest value of `cell`. Each
 * later value is constructed before the previous one is disposed.
 */
function constructLatest<C>(
  cell: StoreCell,
  construct: (value: unknown) => readonly [C, () => void],
) {
  const constructWrapper = (value: PromiseWrapper<unknown>) =>
    transpose(mapPromiseWrapper(value, construct));
  const [value, unsubscribe] = cell.subscribe((value) => {
    const disposePrevious = dispose;
    [current, dispose] = constructWrapper(value);
    constructed.set(current);
    disposePrevious();
  });
  let [current, dispose] = constructWrapper(value);
  const constructed = createCell(current);
  return [
    constructed,
    () => {
      unsubscribe();
      dispose();
    },
  ] as const;
}

/** The function of a field that contains no object. */
export const readScalar =
  <T>(type: string, field: string, convert: Convert<T>) =>
  (input: Input) =>
    mapCell(cellOf(type, field, input), convert);

/** The function of a field that is one object. */
export const readLink =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      constructLatest(cellOf(type, field, input), (link) =>
        construct(convert(link)),
      ),
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<PromiseWrapper<C>>,
      read: (record: C) => T,
    ) => mapCell(constructed, read),
  });

/** The function of a field that is a list of objects. */
export const readLinks =
  <R>(type: string, field: string, convert: Convert<R>) =>
  (input: Input) => ({
    mergedSelectionSet: <C>(
      construct: (record: R) => readonly [C, () => void],
    ) =>
      constructLatest(cellOf(type, field, input), (links) =>
        joinCleanupsOfArray(list(convert)(links).map(construct)),
      ),
    readerSelectionSet: <C, T>(
      constructed: ReadonlyCell<PromiseWrapper<ReadonlyArray<C>>>,
      read: (record: C) => T,
    ) => mapCell(constructed, (records) => records.map(read)),
  });
