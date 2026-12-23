import type { ItemCleanupPair } from '@isograph/disposable-types';
import { render, screen } from '@testing-library/react';
import React, { useEffect, useLayoutEffect } from 'react';
import { describe, expect, test, vi } from 'vitest';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from './useUpdatableDisposableState';

describe('useUpdatableDisposableState during its first commit', () => {
  // A child's effects run before its parent's effects of the same kind, and
  // every layout effect runs before any passive effect, so a child effect runs
  // after the parent's DOM is committed and before the parent's own effects.
  // DOM event handlers of the parent can also run in that window.
  test.each([
    ['useLayoutEffect', useLayoutEffect],
    ['useEffect', useEffect],
  ])(
    'setState called from a child %s puts the item in state, and the item is disposed on unmount',
    (_effectName, useChildEffect) => {
      const dispose = vi.fn();
      let setStateError: unknown = null;
      function Child({
        setState,
      }: {
        readonly setState: (pair: ItemCleanupPair<number>) => void;
      }) {
        useChildEffect(() => {
          try {
            setState([1, dispose]);
          } catch (error) {
            setStateError = error;
          }
        }, []);
        return null;
      }
      function Owner() {
        const { state, setState } = useUpdatableDisposableState<number>();
        return (
          <>
            {state === UNASSIGNED_STATE ? 'unassigned' : `item ${state}`}
            <Child setState={setState} />
          </>
        );
      }

      const { unmount } = render(<Owner />);

      expect(setStateError).toBeNull();
      expect(screen.getByText('item 1')).toBeTruthy();
      expect(dispose).not.toHaveBeenCalled();
      unmount();
      expect(dispose).toHaveBeenCalledTimes(1);
    },
  );
});
