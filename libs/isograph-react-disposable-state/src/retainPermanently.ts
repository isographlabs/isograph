import type {
  CacheItem,
  CleanupFn,
  ItemCleanupPair,
  ParentCache,
} from '@isograph/disposable-types';

export type TemporaryRetain<T> = readonly [CacheItem<T>, T, CleanupFn];

/**
 * Converts the temporary retain of a render to a permanent one.
 *
 * There is nothing to convert if the render took no temporary retain, or if it
 * expired before the commit and the item was disposed. This function then
 * calls `onOtherItem` and retains the item that the cache holds now, for
 * example because another component rendered, or creates a new one.
 */
export function retainPermanently<T>(
  parentCache: ParentCache<T>,
  temporaryRetain: TemporaryRetain<T> | null,
  onOtherItem: () => void,
): ItemCleanupPair<T> {
  if (temporaryRetain != null) {
    const [cacheItem, , disposeOfTemporaryRetain] = temporaryRetain;
    const pair = cacheItem.permanentRetainIfNotDisposed(
      disposeOfTemporaryRetain,
    );
    if (pair != null) {
      return pair;
    }
  }
  onOtherItem();
  return parentCache.getAndPermanentRetainIfPresent() ?? parentCache.factory();
}
