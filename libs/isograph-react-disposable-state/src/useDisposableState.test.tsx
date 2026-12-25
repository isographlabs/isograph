import { ParentCache } from '@isograph/disposable-types';
import { act, renderHook } from '@testing-library/react';
import { useEffect } from 'react';
import { expect, test, vi } from 'vitest';
import { useDisposableState } from './useDisposableState';

test('null replaces the first item', () => {
  const disposeFirst = vi.fn();
  const cache = new ParentCache<string | null>(() => ['first', disposeFirst]);
  const { result } = renderHook(() => useDisposableState<string | null>(cache));
  expect(result.current.state).toBe('first');

  act(() => result.current.setState([null, () => {}]));
  expect(result.current.state).toBeNull();
  expect(disposeFirst).toHaveBeenCalledOnce();
});

test('another cache replaces the item of setState and releases it', () => {
  const cacheA = new ParentCache<string>(() => ['A', () => {}]);
  const cacheB = new ParentCache<string>(() => ['B', () => {}]);
  const { result, rerender } = renderHook(
    (parentCache) => useDisposableState<string>(parentCache),
    { initialProps: cacheA },
  );
  const dispose = vi.fn();
  act(() => result.current.setState(['set', dispose]));

  rerender(cacheB);
  expect(result.current.state).toBe('B');
  expect(dispose).toHaveBeenCalledOnce();
});

test('an item that an earlier effect sets for another cache stays in state', () => {
  const cacheA = new ParentCache<string>(() => ['A', () => {}]);
  const cacheB = new ParentCache<string>(() => ['B', () => {}]);
  const { result, rerender } = renderHook(
    (parentCache) => {
      useEffect(() => {
        if (parentCache === cacheB) {
          result.current.setState(['set for B', () => {}]);
        }
      }, [parentCache]);
      return useDisposableState<string>(parentCache);
    },
    { initialProps: cacheA },
  );
  act(() => result.current.setState(['set for A', () => {}]));

  rerender(cacheB);
  expect(result.current.state).toBe('set for B');
});
