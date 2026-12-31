import {
  type Cell,
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
  type Result,
  wrapResolvedValue,
} from '@isograph/runtime';
import type { Option } from '../../types';

/** The value is pending until the first `write`. */
type StoreCell = ReadonlyCell<PromiseWrapper<unknown>> & {
  readonly write: (value: unknown) => void;
};

export type GraphQLStore = {
  /**
   * The value of a field of the query type. `args` has the arguments of the
   * field in the order of the schema. The value is the one in a response.
   */
  readonly cell: (
    field: string,
    args: { readonly [argument: string]: unknown },
  ) => StoreCell;
};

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

function createStoreCell(): StoreCell {
  let resolve: (value: unknown) => void = () => {};
  const first: {
    readonly promise: Promise<unknown>;
    result: Result<unknown, never> | null;
  } = {
    promise: new Promise((resolvePromise) => {
      resolve = resolvePromise;
    }),
    result: null,
  };
  const { getUnsafe, set, subscribe } =
    createCell<PromiseWrapper<unknown>>(first);
  return {
    getUnsafe,
    subscribe,
    write: (value) => {
      if (first.result == null) {
        // The promise tells the readers, so the cell keeps this wrapper.
        first.result = { kind: 'Ok', value };
        resolve(value);
      } else {
        const next = wrapResolvedValue(value);
        const { result } = getUnsafe();
        if (JSON.stringify(next.result) !== JSON.stringify(result)) {
          set(next);
        }
      }
    },
  };
}

export function createGraphQLStore(): GraphQLStore {
  const cells = new Map<string, StoreCell>();
  return {
    cell: (field, args) => {
      const key = JSON.stringify([field, args]);
      const cell = cells.get(key) ?? createStoreCell();
      cells.set(key, cell);
      return cell;
    },
  };
}

type Input = {
  readonly parameters: {
    readonly graphqlStore: GraphQLStore;
    readonly [argument: string]: unknown;
  };
};

/** Makes the value that a reader receives from the one in the store. */
type Convert<T> = (value: unknown) => T;

export const value = <T>(value: unknown) => value as T;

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

/** The function of a field that contains no object. */
export const readScalar =
  <T>(field: string, convert: Convert<T>) =>
  ({ parameters: { graphqlStore, ...args } }: Input) =>
    mapCell(graphqlStore.cell(field, args), convert);
