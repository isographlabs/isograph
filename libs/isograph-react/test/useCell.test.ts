import { createElement, Fragment } from 'react';
import { act, create } from 'react-test-renderer';
import { expect, test, vi } from 'vitest';
import { createCell, type Cell } from '@isograph/runtime';
import { useCell } from '../src/index';

function Reader({ cell }: { readonly cell: Cell<string> }) {
  return createElement('span', null, useCell(cell));
}

test('a mounted reader displays the initial value and subsequent writes', () => {
  const cell = createCell('first');
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell })));
  expect(view.root.findByType('span').children).toEqual(['first']);
  act(() => cell.set('second'));
  expect(view.root.findByType('span').children).toEqual(['second']);
  act(() => view.unmount());
});

test('switching cells and unmounting release the previous subscription', () => {
  const releaseFirst = vi.fn();
  const releaseSecond = vi.fn();
  const first = { ...createCell('first'), subscribe: () => releaseFirst };
  const second = { ...createCell('second'), subscribe: () => releaseSecond };
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell: first })));
  act(() => view.update(createElement(Reader, { cell: second })));
  expect(releaseFirst).toHaveBeenCalledOnce();
  expect(view.root.findByType('span').children).toEqual(['second']);
  act(() => view.unmount());
  expect(releaseSecond).toHaveBeenCalledOnce();
});
