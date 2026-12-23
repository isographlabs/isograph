import type { ReadonlyCell } from '@isograph/runtime';
import { useSyncExternalStore } from 'react';

export function useCell<T>(cell: ReadonlyCell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
