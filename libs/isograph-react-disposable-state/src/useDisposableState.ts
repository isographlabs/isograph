import type { ItemCleanupPair, ParentCache } from '@isograph/disposable-types';
import { useItemOfCache } from './useItemOfCache';
import {
  UNASSIGNED_STATE,
  type UnassignedState,
  useUpdatableDisposableState,
} from './useUpdatableDisposableState';

type UseUpdatableDisposableStateReturnValue<T> = {
  readonly state: T;
  readonly setState: (
    pair: ItemCleanupPair<Exclude<T, UnassignedState>>,
  ) => void;
};

/**
 * Returns the item of the cache until the first `setState`, and then the item
 * that `setState` received last.
 */
export function useDisposableState<T = never>(
  parentCache: ParentCache<T>,
): UseUpdatableDisposableStateReturnValue<T> {
  const { state: replacement, setState } = useUpdatableDisposableState<T>();
  return { state: useItemOfCache(parentCache, replacement), setState };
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
