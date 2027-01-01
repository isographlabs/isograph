import {
  type PromiseWrapper,
  type ReadonlyCell,
  type Result,
  wrapResolvedValue,
} from '@isograph/runtime';
import { createWritableCell } from './createWritableCell';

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

export type GraphQLStore = {
  /**
   * The value of `field` on the object of `type` with this ID, or on the query
   * type when `id` is `null`. `args` has the arguments of the field in the
   * order of the schema. The value is the one in a response, but an object is
   * its ID.
   */
  readonly cell: (
    type: string,
    id: string | null,
    field: string,
    args: { readonly [argument: string]: unknown },
  ) => StoreCell;
};

/** Makes the value that a reader receives from the one in the store. */
export type Convert<T> = (value: unknown) => T;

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
  const { getUnsafe, set, subscribe } = createWritableCell<
    PromiseWrapper<unknown>
  >(last.wrapper);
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

export function createGraphQLStore(): GraphQLStore {
  const cells = new Map<string, StoreCell>();
  return {
    cell: (type, id, field, args) => {
      const key = JSON.stringify([type, id, field, args]);
      const cell = cells.get(key) ?? createStoreCell();
      cells.set(key, cell);
      return cell;
    },
  };
}
