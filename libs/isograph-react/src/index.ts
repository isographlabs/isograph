import { useSyncExternalStore } from 'react';
import type { Cell } from '@isograph/runtime';

export { type Requests, useOneRequestInFlight } from './useOneRequestInFlight';
export {
  useConnectionSpecPagination,
  type UseConnectionSpecPaginationArgs,
  type UsePaginationReturnValue,
} from './useConnectionSpecPagination';
export {
  useSkipLimitPagination,
  type UseSkipLimitPaginationArgs,
} from './useSkipLimitPagination';

export function useCell<T>(cell: Cell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
