import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Result } from '../../types';
import { createWritableCell } from './createWritableCell';

type StoreValue = Async<Result<unknown>>;

/** The value is pending until the first write. */
type StoreCell = ReadonlyCell<StoreValue> & {
  readonly write: (value: unknown) => void;
  /**
   * Makes a pending value an error until the next `write` or `clearError`.
   */
  readonly writeError: () => void;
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

function createStoreCell(): StoreCell {
  const pending = { kind: 'Async.Pending', value: null } as StoreValue;
  const { getUnsafe, set, subscribe } = createWritableCell(pending);
  return {
    getUnsafe,
    subscribe,
    write: (value) => {
      const next = {
        kind: 'Async.Ready',
        value: { kind: 'Result.Ok', value },
      } as StoreValue;
      if (JSON.stringify(next) !== JSON.stringify(getUnsafe())) {
        set(next);
      }
    },
    writeError: () => {
      if (getUnsafe().kind === 'Async.Pending') {
        set({
          kind: 'Async.Ready',
          value: { kind: 'Result.Err', value: null },
        } as StoreValue);
      }
    },
    clearError: () => {
      if (getUnsafe().value?.kind === 'Result.Err') {
        set(pending);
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
