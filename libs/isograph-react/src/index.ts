import { useSyncExternalStore } from 'react';
import type { Cell } from '@isograph/runtime';

export { paginated } from './paginated';
export { type Requests, useOneRequestInFlight } from './requests';

export function useCell<T>(cell: Cell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
