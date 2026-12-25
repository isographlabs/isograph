import type { ParentCache } from '@isograph/disposable-types';
import { useEffect, useRef, useState } from 'react';
import { retainPermanently, type TemporaryRetain } from './retainPermanently';
import {
  UNASSIGNED_STATE,
  type UnassignedState,
} from './useUpdatableDisposableState';

/**
 * Returns `replacement`, or the item of the cache while `replacement` is
 * `UNASSIGNED_STATE`.
 *
 * A render retains the item of the cache temporarily. The commit retains it
 * permanently, until the component unmounts, or commits with another cache or
 * with a replacement.
 */
export function useItemOfCache<T>(
  parentCache: ParentCache<T>,
  replacement: T | UnassignedState,
): T {
  const [, rerender] = useState<{} | null>(null);
  // The item that this component retains permanently. This is null whenever
  // there is none, also after React ran the cleanup of the effect without
  // unmounting the component (StrictMode, Fast Refresh, Activity).
  const committedRef = useRef<{
    readonly parentCache: ParentCache<T>;
    readonly item: T;
  } | null>(null);

  const committed = committedRef.current;
  let temporaryRetain: TemporaryRetain<T> | null = null;
  let item: T;
  if (replacement !== UNASSIGNED_STATE) {
    item = replacement;
  } else if (committed?.parentCache === parentCache) {
    item = committed.item;
  } else {
    temporaryRetain = parentCache.getOrPopulateAndTemporaryRetain();
    item = temporaryRetain[1];
  }

  const isReplaced = replacement !== UNASSIGNED_STATE;
  useEffect(() => {
    if (isReplaced) {
      return;
    }
    // React can run this effect again without a render. The first run has then
    // already used the temporary retain of the render.
    const unusedRetain = temporaryRetain;
    temporaryRetain = null;
    const [committedItem, cleanup] = retainPermanently(
      parentCache,
      unusedRetain,
      () => rerender({}),
    );
    committedRef.current = { parentCache, item: committedItem };
    return () => {
      committedRef.current = null;
      cleanup();
    };
  }, [parentCache, isReplaced]);

  return item;
}
