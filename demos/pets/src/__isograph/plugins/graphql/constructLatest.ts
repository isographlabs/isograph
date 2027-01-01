import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
  transpose,
} from '@isograph/runtime';
import { createWritableCell } from './createWritableCell';

/**
 * The cell holds what `construct` returned for the latest value of `cell`. Each
 * later value is constructed before the previous one is disposed.
 */
export function constructLatest<C>(
  cell: ReadonlyCell<PromiseWrapper<unknown>>,
  construct: (value: unknown) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<PromiseWrapper<C>>> {
  const constructWrapper = (value: PromiseWrapper<unknown>) =>
    transpose(mapPromiseWrapper(value, construct));
  const [value, unsubscribe] = cell.subscribe((value) => {
    const disposePrevious = dispose;
    [current, dispose] = constructWrapper(value);
    constructed.set(current);
    disposePrevious();
  });
  let [current, dispose] = constructWrapper(value);
  const constructed = createWritableCell(current);
  return [
    constructed,
    () => {
      unsubscribe();
      dispose();
    },
  ];
}
