import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { type ReactNode, Suspense } from 'react';

export function ShowMore({
  load,
}: {
  readonly load: () => ItemCleanupPair<() => ReactNode>;
}) {
  const { state: Details, setState } =
    useUpdatableDisposableState<() => ReactNode>();
  return Details === UNASSIGNED_STATE ? (
    <button type="button" onClick={() => setState(load())}>
      Show more
    </button>
  ) : (
    <Suspense fallback={<p>Loading…</p>}>
      <Details />
    </Suspense>
  );
}
