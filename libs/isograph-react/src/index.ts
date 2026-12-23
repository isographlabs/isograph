import { useSyncExternalStore } from 'react';
import type { Cell } from '@isograph/runtime';

export { type Requests, useOneRequestInFlight } from './useOneRequestInFlight';

export function useCell<T>(cell: Cell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
