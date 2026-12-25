import { useUpdatableDisposableState } from '@isograph/react-disposable-state';
import { act, render } from '@testing-library/react';
import React, { Activity, useEffect } from 'react';
import { expect, test, vi } from 'vitest';

test('useUpdatableDisposableState releases its item when Activity hides the component', async () => {
  const release = vi.fn();
  function Item() {
    const { setState } = useUpdatableDisposableState<string>();
    useEffect(() => setState(['item', release]), []);
    return null;
  }
  const tree = (mode: 'visible' | 'hidden') => (
    <Activity mode={mode}>
      <Item />
    </Activity>
  );

  const { rerender } = render(tree('visible'));
  expect(release).not.toHaveBeenCalled();
  await act(async () => rerender(tree('hidden')));
  expect(release).toHaveBeenCalledOnce();
});
