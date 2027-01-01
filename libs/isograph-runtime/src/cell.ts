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

declare const cellChangeBrand: unique symbol;

/** A promise that resolves at the next `set` of the cell that made it. */
export type CellChange = { readonly [cellChangeBrand]: true };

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

export function createCellWithPromise<T>(
  initial: (changed: CellChange) => T,
): ReadonlyCell<T> & {
  readonly set: (next: (changed: CellChange) => T) => void;
} {
  const first = withPromise(initial);
  let { resolve } = first;
  const { getUnsafe, set, subscribe } = createCell(first.value);
  return {
    getUnsafe,
    subscribe,
    set: (next) => {
      const { value, resolve: resolveNext } = withPromise(next);
      const resolvePrevious = resolve;
      resolve = resolveNext;
      set(value);
      resolvePrevious();
    },
  };
}

function withPromise<T>(makeValue: (changed: CellChange) => T): {
  readonly value: T;
  readonly resolve: () => void;
} {
  let resolve!: () => void;
  const promise = new Promise<void>((resolvePromise) => {
    resolve = resolvePromise;
  });
  return { value: makeValue(promise as unknown as CellChange), resolve };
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

export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U> {
  const inner = mapCell(cell, f);
  return {
    getUnsafe: () => inner.getUnsafe().getUnsafe(),
    subscribe: (onChange) => {
      const [first, unsubscribe] = inner.subscribe((next) => {
        end();
        [current, end] = next.subscribe(onChange);
        onChange(current);
      });
      let [current, end] = first.subscribe(onChange);
      return [
        current,
        () => {
          unsubscribe();
          end();
        },
      ];
    },
  };
}

export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>> {
  let last: ReadonlyArray<T> | null = null;
  const collect = () => {
    const values = cells.map((cell) => cell.getUnsafe());
    if (
      last == null ||
      last.some((value, index) => !Object.is(value, values[index]))
    ) {
      last = values;
    }
    return last;
  };
  return {
    getUnsafe: collect,
    subscribe: (onChange) => {
      const cleanups = cells.map((cell) => {
        const [, cleanup] = cell.subscribe(() => onChange(collect()));
        return cleanup;
      });
      return [collect(), () => cleanups.forEach((cleanup) => cleanup())];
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
