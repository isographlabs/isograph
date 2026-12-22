import { useSyncExternalStore } from 'react';
import type { Value } from '@isograph/runtime';

export function useValue<T>(value: Value<T>): T {
  return useSyncExternalStore(value.subscribe, value.get);
}
