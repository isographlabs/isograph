import { ParentCache } from '@isograph/disposable-types';
import { useOneRequestInFlight } from '@isograph/react';
import {
  useCachedResponsivePrecommitValue,
  useDisposableState,
  useLazyDisposableState,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { readPromise, wrapResolvedValue } from '@isograph/runtime';
import { act, render } from '@testing-library/react';
import React, { Activity, useEffect } from 'react';
import { expect, test, vi } from 'vitest';

function createCache() {
  let created = 0;
  const live = new Set<number>();
  const cache = new ParentCache<number>(() => {
    const item = ++created;
    live.add(item);
    return [item, () => live.delete(item)];
  });
  return { cache, live };
}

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

test.each([
  { useItem: useLazyDisposableState<number> },
  { useItem: useDisposableState<number> },
])(
  '$useItem.name returns a new item after Activity hides and shows the component',
  async ({ useItem }) => {
    const { cache, live } = createCache();
    function Item() {
      const { state } = useItem(cache);
      expect(live).toContain(state);
      return <>{state}</>;
    }
    const tree = (mode: 'visible' | 'hidden') => (
      <Activity mode={mode}>
        <Item />
      </Activity>
    );

    const { container, rerender } = render(tree('visible'));
    expect(container.textContent).toBe('1');
    await act(async () => rerender(tree('hidden')));
    expect(live).not.toContain(1);
    await act(async () => rerender(tree('visible')));
    expect(container.textContent).toBe('2');
    expect(live).toContain(2);
  },
);

test('useLazyDisposableState returns a new item when Activity shows the component without a render', async () => {
  const { cache } = createCache();
  function Item() {
    return <>{useLazyDisposableState(cache).state}</>;
  }
  // React does not render a component again for the same element.
  const item = <Item />;
  const tree = (mode: 'visible' | 'hidden') => (
    <Activity mode={mode}>{item}</Activity>
  );

  const { container, rerender } = render(tree('visible'));
  await act(async () => rerender(tree('hidden')));
  await act(async () => rerender(tree('visible')));
  expect(container.textContent).toBe('2');
});

test('useCachedResponsivePrecommitValue returns an item before the commit that shows the component again', async () => {
  const cache = new ParentCache<number>(() => [1, () => {}]);
  const onRender = vi.fn();
  function Item() {
    onRender(useCachedResponsivePrecommitValue(cache, () => {}));
    return null;
  }
  const tree = (mode: 'visible' | 'hidden') => (
    <Activity mode={mode}>
      <Item />
    </Activity>
  );

  const { rerender } = render(tree('visible'));
  await act(async () => rerender(tree('hidden')));
  onRender.mockClear();
  await act(async () => rerender(tree('visible')));
  expect(onRender.mock.calls).toEqual([[{ state: 1 }]]);
});

test('fetchMore makes no request directly after Activity hides the component', async () => {
  const load = vi.fn(
    (letter: string) => [wrapResolvedValue(letter), () => {}] as const,
  );
  let fetchMore: (letter: string) => void;
  function List() {
    const { latest } = useOneRequestInFlight(load);
    ({ fetchMore } = readPromise(latest));
    // React runs this cleanup before it renders the hidden component.
    useEffect(() => () => fetchMore('ignored'), []);
    return null;
  }
  const tree = (mode: 'visible' | 'hidden') => (
    <Activity mode={mode}>
      <List />
    </Activity>
  );

  const { rerender } = render(tree('visible'));
  await act(async () => fetchMore('a'));
  await act(async () => rerender(tree('hidden')));
  expect(load.mock.calls).toEqual([['a']]);
});
