import type { ReadonlyCell } from '@isograph/runtime';
import { useCallback, useSyncExternalStore } from 'react';

export type { AsyncResult } from './asyncResult';
export { type Requests, useOneRequestInFlight } from './useOneRequestInFlight';
export {
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from './useConnectionSpecPagination';
export { useSkipLimitPagination } from './useSkipLimitPagination';

export function useCell<T>(cell: ReadonlyCell<T>): T {
  // React subscribes again when it receives another function.
  const subscribe = useCallback(
    (onChange: () => void) => {
      const [, cleanup] = cell.subscribe(onChange);
      return cleanup;
    },
    [cell],
  );
  return useSyncExternalStore(
    subscribe,
    () => cell.getUnsafe(),
    () => cell.getUnsafe(),
  );
}
