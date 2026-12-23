import type { ReadonlyCell } from '@isograph/runtime';

/** Call it before the event that changes the cell. */
export function nextChange<T>(cell: ReadonlyCell<T>): Promise<T> {
  return new Promise((resolve) => {
    const unsubscribe = cell.subscribe(() => {
      unsubscribe();
      resolve(cell.get());
    });
  });
}
