import { ParentCache } from '@isograph/disposable-types';
import { act, renderHook } from '@testing-library/react';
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
