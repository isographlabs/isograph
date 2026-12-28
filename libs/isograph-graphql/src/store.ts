import { type Cell, type PromiseWrapper, wrapPromise } from '@isograph/runtime';

export type GraphQLStore = {
  /**
   * Gets or creates the cell of one field of one record. The cell is pending
   * until the field is written.
   */
  readonly cell: (
    record: string,
    field: string,
    args: unknown,
  ) => Cell<PromiseWrapper<unknown>>;
};

/** Sends a request and resolves with the answer of the server as it is. */
export type GraphQLFetch = (request: {
  readonly text: string;
  readonly variables: { readonly [name: string]: unknown };
}) => Promise<unknown>;

/** The returned store never removes a cell. */
export function createGraphQLStore(): GraphQLStore {
  const cells = new Map<string, Cell<PromiseWrapper<unknown>>>();
  return {
    cell(record, field, args) {
      const key = fieldKey(record, field, args);
      let cell = cells.get(key);
      if (cell == null) {
        cell = createPendingCell();
        cells.set(key, cell);
      }
      return cell;
    },
  };
}

export const ROOT = '__ROOT';

/**
 * Two calls return the same string exactly when the record and the field are
 * the same and `args` has the same values, in any order of its keys.
 */
export function fieldKey(record: string, field: string, args: unknown): string {
  return JSON.stringify([record, field, withSortedKeys(args)]);
}

function withSortedKeys(value: unknown): unknown {
  if (Array.isArray(value)) {
    return value.map(withSortedKeys);
  }
  if (typeof value === 'object' && value != null) {
    return Object.fromEntries(
      Object.entries(value)
        .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
        .map(([key, entry]) => [key, withSortedKeys(entry)]),
    );
  }
  return value;
}

/**
 * The promise of the first wrapper settles as the promise of the first value
 * that is set, so a reader that waits on it wakes when the field is written.
 */
function createPendingCell(): Cell<PromiseWrapper<unknown>> {
  let settleFirst: (first: Promise<unknown>) => void = () => {};
  let current = wrapPromise(
    new Promise<unknown>((resolve) => {
      settleFirst = resolve;
    }),
  );
  const subscribers = new Set<{
    readonly onChange: (value: PromiseWrapper<unknown>) => void;
  }>();
  return {
    getUnsafe: () => current,
    set(next) {
      // A promise settles once, so this does nothing after the first value.
      settleFirst(next.promise);
      current = next;
      for (const { onChange } of subscribers) {
        onChange(next);
      }
    },
    subscribe(onChange) {
      const subscriber = { onChange };
      subscribers.add(subscriber);
      return [current, () => subscribers.delete(subscriber)];
    },
  };
}
