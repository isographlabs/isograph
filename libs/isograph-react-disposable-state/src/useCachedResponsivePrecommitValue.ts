'use strict';

import type { ItemCleanupPair, ParentCache } from '@isograph/disposable-types';
import { useEffect, useRef, useState } from 'react';
import { retainPermanently } from './retainPermanently';
import { useEffectsRerunWithoutRenderRef } from './useEffectsRerunWithoutRender';

/**
 * useCachedResponsivePrecommitValue<T>
 * - Takes a mutable parent cache and an onCommit callback.
 * - Returns T before commit after every parent cache change, and null
 *   afterward.
 * - Calls onCommit with the ItemCleanupPair during commit after every parent
 *   cache change.
 * - The T from the render phase is only temporarily retained. It may have been
 *   disposed by the time of the commit. If so, this hook checks the parent
 *   cache for another T or creates one, and passes this T to onCommit.
 * - If the T returned during the last render is not the same as the one that
 *   is passed to onCommit, during the commit phase, it will schedule another
 *   render.
 *
 * Invariant: the returned T has not been disposed during the tick of the
 * render. The T passed to the onCommit callback has not been disposed when the
 * onCommit callback is called.
 *
 * Passing a different parentCache:
 * - Pre-commit, passing a different parentCache has the effect of "resetting"
 *   this hook's state to the new cache's state. For example, if you have a
 *   cache associated with a set of variables (e.g. {name: "Matthew"}), and pass
 *   in another cache (e.g. associated with {name: "James"}), which is empty,
 *   the hook will fill that new cache with the factory function.
 * - Post-commit, passing a different parentCache will reset hook to the
 *   pre-commit state. The cache will return T before commit, then fill the new
 *   cache with the factory function and return null afterwards.
 *
 * Passing a different onCommit:
 * - Passing a different onCommit has no effect, except for during commit.
 */
export function useCachedResponsivePrecommitValue<T>(
  parentCache: ParentCache<T>,
  onCommit: (pair: ItemCleanupPair<T>) => void,
): { readonly state: T } | null {
  // TODO: there should be two APIs. One in which we always re-render if the
  // committed item was not returned during the last render, and one in which
  // we do not. The latter is useful for cases where every disposable item
  // behaves identically, but must be loaded.
  //
  // This hook is the former, i.e. re-renders if the committed item has changed.
  const [, rerender] = useState<{} | null>(null);
  const lastCommittedParentCache = useRef<ParentCache<T> | null>(null);

  const effectsRerunWithoutRenderRef = useEffectsRerunWithoutRenderRef();

  useEffect(() => {
    lastCommittedParentCache.current = parentCache;
    // When this effect runs again without a render (StrictMode's simulated
    // remount, Fast Refresh, Activity), the render's temporary retain was
    // already converted by the first run and released by the cleanup, so the
    // item is re-acquired from the parent cache instead.
    const unusedRetain = effectsRerunWithoutRenderRef.current
      ? null
      : temporaryRetain;
    effectsRerunWithoutRenderRef.current = false;
    // TODO: Consider whether we always want to rerender if the committed item
    // was not returned during the last render, or whether some callers will
    // prefer opting out of this behavior (e.g. if every disposable item behaves
    // identically, but must be loaded.)
    onCommit(retainPermanently(parentCache, unusedRetain, () => rerender({})));
  }, [parentCache]);

  if (lastCommittedParentCache.current === parentCache) {
    return null;
  }

  // Safety: item is only safe to use (i.e. guaranteed not to have been
  // disposed) during this tick.
  const temporaryRetain = parentCache.getOrPopulateAndTemporaryRetain();

  return { state: temporaryRetain[1] };
}
