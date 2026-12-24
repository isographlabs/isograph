import { createElement, Fragment } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { act, create } from 'react-test-renderer';
import { expect, test, vi } from 'vitest';
import { createCell, type ReadonlyCell } from '@isograph/runtime';
import { useCell } from '../src/index';

function Reader({ cell }: { readonly cell: ReadonlyCell<string> }) {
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
  const first: ReadonlyCell<string> = {
    getUnsafe: () => 'first',
    subscribe: () => ['first', releaseFirst],
  };
  const second: ReadonlyCell<string> = {
    getUnsafe: () => 'second',
    subscribe: () => ['second', releaseSecond],
  };
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell: first })));
  act(() => view.update(createElement(Reader, { cell: second })));
  expect(releaseFirst).toHaveBeenCalledOnce();
  expect(view.root.findByType('span').children).toEqual(['second']);
  act(() => view.unmount());
  expect(releaseSecond).toHaveBeenCalledOnce();
});

test('rendering again with the same cell keeps the subscription', () => {
  const cell = createCell('first');
  const subscribe = vi.spyOn(cell, 'subscribe');
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell })));
  act(() => view.update(createElement(Reader, { cell })));
  expect(subscribe).toHaveBeenCalledOnce();
  act(() => view.unmount());
});

test('a server renders the current value', () => {
  const cell = createCell('first');
  expect(renderToStaticMarkup(createElement(Reader, { cell }))).toBe(
    '<span>first</span>',
  );
});
