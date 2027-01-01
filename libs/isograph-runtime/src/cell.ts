import type { ItemCleanupPair } from '@isograph/disposable-types';

export type ReadonlyCell<T> = {
  /** `onChange` receives the value of the cell after each `set`. */
  readonly subscribe: (onChange: (value: T) => void) => ItemCleanupPair<T>;
  /** The caller does not learn that the value changed later. */
  readonly getUnsafe: () => T;
};

export type Cell<T> = ReadonlyCell<T> & {
  readonly set: (next: T) => void;
};

export function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<(value: T) => void>();
  return {
    getUnsafe: () => current,
    set: (next) => {
      current = next;
      for (const onChange of [...listeners]) {
        if (listeners.has(onChange)) {
          onChange(current);
        }
      }
    },
    subscribe: (onChange) => {
      listeners.add(onChange);
      return [current, () => listeners.delete(onChange)];
    },
  };
}

/**
 * `getUnsafe` returns the same result until `cell` changes, as React requires.
 */
export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U> {
  let last: { readonly value: T; readonly mapped: U } | null = null;
  const map = (value: T) => {
    if (last == null || last.value !== value) {
      last = { value, mapped: f(value) };
    }
    return last.mapped;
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
 * `construct` runs on each later value before the result for the previous one
 * is disposed. A `set` with the value that `cell` holds does nothing.
 */
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>> {
  const [value, unsubscribe] = cell.subscribe((next) => {
    if (Object.is(latest, next)) {
      return;
    }
    latest = next;
    const disposePrevious = dispose;
    [current, dispose] = construct(next);
    constructed.set(current);
    disposePrevious();
  });
  let latest = value;
  let [current, dispose] = construct(value);
  const constructed = createCell(current);
  return [
    constructed,
    () => {
      unsubscribe();
      dispose();
    },
  ];
}
