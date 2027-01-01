import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import { createWritableCell } from './createWritableCell';

/**
 * The cell holds what `construct` returned for the latest value of `cell`. Each
 * later value is constructed before the previous one is disposed.
 */
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>> {
  const [value, unsubscribe] = cell.subscribe((value) => {
    const disposePrevious = dispose;
    [current, dispose] = construct(value);
    constructed.set(current);
    disposePrevious();
  });
  let [current, dispose] = construct(value);
  const constructed = createWritableCell(current);
  return [
    constructed,
    () => {
      unsubscribe();
      dispose();
    },
  ];
}
