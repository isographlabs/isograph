# Cells

[Upstream Isograph](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes a value to a record in the store. In i2, a field can return a cell, which holds the current value and a set of listeners. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts) passes the same cell to each reader.

## When would a field return a cell?

A field returns a cell when its value can change after the field has returned. The [zoom level and the favorite](mutable-state.md) in the Presidents demo are cells. A [paginated list](pagination-prototype.md) changes each time a page arrives.

- `createCell(initial)` creates a cell that keeps its value in memory until the field is disposed.
- `cell.get()` returns the current value.
- `cell.set(next)` replaces the value and calls the listeners synchronously. It does nothing when `Object.is` finds the two values equal.
- `cell.subscribe(notify)` returns a function that removes the listener.
- `ReadonlyCell<T>` is a cell without `set`. The owner keeps the writable cell and gives readers this type.
- `useCell(cell)` reads the cell during render. The component renders again when the value changes.

```ts
// from libs/isograph-runtime/src/cell.ts
export type Cell<T> = {
  readonly get: () => T;
  readonly set: (next: T) => void;
  readonly subscribe: (notify: () => void) => () => void;
};

export type ReadonlyCell<T> = Pick<Cell<T>, 'get' | 'subscribe'>;

export function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<() => void>();

  return {
    get: () => current,
    set(next) {
      if (Object.is(current, next)) return;
      current = next;
      [...listeners].forEach((notify) => notify());
    },
    subscribe(notify) {
      const listener = () => {
        if (listeners.has(listener)) notify();
      };
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
```

```ts
// from libs/isograph-react/src/useCell.ts
import type { ReadonlyCell } from '@isograph/runtime';
import { useSyncExternalStore } from 'react';

export function useCell<T>(cell: ReadonlyCell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
```

A stored cell has the same interface and [reads from local storage](mutable-state.md) instead.
