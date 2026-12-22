# Cells

[Upstream Isograph](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes a value to a record in the store. In i2, a field can return an object that holds the current value and a set of listeners. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L329) passes the same object to each reader. The app can implement a cell with ordinary TypeScript.

## When would a field return a cell?

The [pagination prototype](pagination-prototype.md) appends a page after the field has returned. The list owns a writable cell with its rows and most recent request. Each component gets a read-only view of the rows it selected. The component can request the next page through `fetchMore`, but it cannot replace the rows.

- `createCell(initial)` creates the writable cell. `writeCell(cell, next)` replaces the value and invokes the listeners synchronously, even when the value is unchanged.
- `readCell(cell)` returns the latest value. `subscribeCell(cell, listener)` returns a function that removes the listener.
- `mapCell(cell, project)` exposes a read-only view. It subscribes to the source and computes the projection when a reader asks for it. The prototype reuses the last result while the source compares equal with `===`. Mutating an array in place would leave a cached projection stale.
- `useCell(cell)` reads the snapshot during render and subscribes through React. The component keeps reading the same cell as pages arrive.

## How can a field keep its own value in memory?

The core package can provide `createValue(initial)` for an edit that lasts until the field is disposed. The [persistent review](mutable-state.md) uses the same interface and reads from local storage instead.

```ts
// from src/value.ts
export function createValue<T>(initial: T): Value<T> {
  let current = initial;
  const listeners = new Set<() => void>();
  return {
    get: () => current,
    set(next) {
      if (Object.is(current, next)) return;
      current = next;
      listeners.forEach(notify => notify());
    },
    subscribe(notify) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
  };
}
```

## What does the prototype implement?

[PR #1194](https://github.com/isographlabs/isograph/pull/1194) exports `Cell` as a type and keeps both constructors private to the module. A caller with a `ReadonlyCell<T>` can read either kind of cell, while `writeCell` requires a `Cell<T>`.

```ts
// from demos/presidents/src/cell.ts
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
```
