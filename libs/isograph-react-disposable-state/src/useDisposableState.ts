import type { ItemCleanupPair, ParentCache } from '@isograph/disposable-types';
import { useCallback, useEffect, useInsertionEffect, useRef } from 'react';
import { useItemOfCache } from './useItemOfCache';
import { useUpdatableDisposableClearableState } from './useUpdatableDisposableClearableState';
import {
  UNASSIGNED_STATE,
  type UnassignedState,
} from './useUpdatableDisposableState';

type UseUpdatableDisposableStateReturnValue<T> = {
  readonly state: T;
  readonly setState: (
    pair: ItemCleanupPair<Exclude<T, UnassignedState>>,
  ) => void;
};

/** An item of `setState` replaces the item of one cache. */
type Replacement<T> = {
  readonly parentCache: ParentCache<T>;
  readonly item: T;
};

/**
 * Returns the item of the cache until the first `setState`, and then the item
 * that `setState` received last. Another cache resets the hook. It returns the
 * item of that cache, and releases the item of `setState`.
 */
export function useDisposableState<T = never>(
  parentCache: ParentCache<T>,
): UseUpdatableDisposableStateReturnValue<T> {
  const {
    state: replacement,
    setState: setReplacement,
    clearState,
  } = useUpdatableDisposableClearableState<Replacement<T>>();

  const committedParentCacheRef = useRef(parentCache);
  useInsertionEffect(() => {
    committedParentCacheRef.current = parentCache;
  }, [parentCache]);

  const lastReplacementRef = useRef<Replacement<T> | null>(null);
  const setState = useCallback(
    ([item, cleanup]: ItemCleanupPair<Exclude<T, UnassignedState>>) => {
      const next = { parentCache: committedParentCacheRef.current, item };
      setReplacement([next, cleanup]);
      lastReplacementRef.current = next;
    },
    [setReplacement],
  );

  useEffect(
    function releaseReplacementOfOtherCache() {
      if (
        replacement !== UNASSIGNED_STATE &&
        replacement.parentCache !== parentCache &&
        // A newer item releases this one when it commits. Clearing the state
        // would release the newer item too.
        replacement === lastReplacementRef.current
      ) {
        clearState();
      }
    },
    [replacement, parentCache],
  );

  const state = useItemOfCache(
    parentCache,
    replacement !== UNASSIGNED_STATE && replacement.parentCache === parentCache
      ? replacement.item
      : UNASSIGNED_STATE,
  );
  return { state, setState };
}

// @ts-ignore
function tsTests(
  neverCache: ParentCache<never>,
  stringCache: ParentCache<string | UnassignedState>,
) {
  const a = useDisposableState(neverCache);
  // This should be a compiler error, because the generic is inferred to be of
  // type never. TODO determine why this doesn't break the build!
  // @ts-expect-error
  a.setState(['asdf', () => {}]);
  // @ts-expect-error
  a.setState([UNASSIGNED_STATE, () => {}]);
  const b = useDisposableState<string | UnassignedState>(stringCache);
  // @ts-expect-error
  b.setState([UNASSIGNED_STATE, () => {}]);
  b.setState(['asdf', () => {}]);
}
