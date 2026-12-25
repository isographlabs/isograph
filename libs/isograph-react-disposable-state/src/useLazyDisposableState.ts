'use strict';

import type { ParentCache } from '@isograph/disposable-types';
import { useItemOfCache } from './useItemOfCache';
import {
  UNASSIGNED_STATE,
  type UnassignedState,
} from './useUpdatableDisposableState';

/**
 * useLazyDisposableState<T>
 * - Takes a mutable parent cache
 * - Returns { state: T }
 *
 * This lazily loads the disposable item during the first render. The item
 * continues to be returned after commit and is disposed when the hook
 * unmounts.
 */
export function useLazyDisposableState<T>(
  parentCache: ParentCache<Exclude<T, UnassignedState>>,
): {
  readonly state: T;
} {
  return { state: useItemOfCache(parentCache, UNASSIGNED_STATE) };
}
