import { useCallback, useSyncExternalStore } from 'react';

/** A value that changes, and the listeners to call when it changes. */
class Cell<T> {
  #value: T;
  readonly #listeners = new Set<() => void>();

  constructor(initial: T) {
    this.#value = initial;
  }

  static read<T>(cell: Cell<T>): T {
    return cell.#value;
  }

  static write<T>(cell: Cell<T>, value: T): void {
    cell.#value = value;
    cell.#listeners.forEach((listener) => listener());
  }

  static subscribe<T>(cell: Cell<T>, listener: () => void): () => void {
    cell.#listeners.add(listener);
    return () => {
      cell.#listeners.delete(listener);
    };
  }
}

/** A value computed from another cell. It cannot be written. */
class MappedCell<T> {
  readonly #read: () => T;
  readonly #subscribe: (listener: () => void) => () => void;

  constructor(read: () => T, subscribe: (listener: () => void) => () => void) {
    this.#read = read;
    this.#subscribe = subscribe;
  }

  static read<T>(cell: MappedCell<T>): T {
    return cell.#read();
  }

  static subscribe<T>(cell: MappedCell<T>, listener: () => void): () => void {
    return cell.#subscribe(listener);
  }
}

export type { Cell };

export type ReadonlyCell<T> = Cell<T> | MappedCell<T>;

export const createCell = <T>(initial: T): Cell<T> => new Cell(initial);

export const writeCell = Cell.write;

export const readCell = <T>(cell: ReadonlyCell<T>): T =>
  cell instanceof Cell ? Cell.read(cell) : MappedCell.read(cell);

export const subscribeCell = <T>(
  cell: ReadonlyCell<T>,
  listener: () => void,
): (() => void) =>
  cell instanceof Cell
    ? Cell.subscribe(cell, listener)
    : MappedCell.subscribe(cell, listener);

/**
 * A cell whose value is `f` of the value of `source`. Subscribing to it
 * subscribes to `source`. `f` runs again only when the value of `source` is
 * another value, so two reads with no write in between return the same value.
 */
export function mapCell<S, T>(
  source: ReadonlyCell<S>,
  f: (value: S) => T,
): ReadonlyCell<T> {
  let last: { readonly source: S; readonly value: T } | null = null;
  return new MappedCell(
    () => {
      const value = readCell(source);
      if (last == null || last.source !== value) {
        last = { source: value, value: f(value) };
      }
      return last.value;
    },
    (listener) => subscribeCell(source, listener),
  );
}

/**
 * Reads `cell` during render. The component re-renders when the cell's value
 * changes.
 */
export function useCell<T>(cell: ReadonlyCell<T>): T {
  const subscribe = useCallback(
    (onChange: () => void) => subscribeCell(cell, onChange),
    [cell],
  );
  return useSyncExternalStore(subscribe, () => readCell(cell));
}
