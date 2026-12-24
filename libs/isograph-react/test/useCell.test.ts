import type { ItemCleanupPair } from '@isograph/disposable-types';
import { createElement, Fragment } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { act, create } from 'react-test-renderer';
import { expect, test, vi } from 'vitest';
import type { ReadonlyCell } from '@isograph/runtime';
import { useCell } from '../src/index';

function Reader({ cell }: { readonly cell: ReadonlyCell<string> }) {
  return createElement('span', null, useCell(cell));
}

test('a mounted reader displays the initial value and each later one', () => {
  let value = 'first';
  let listener: (value: string) => void = vi.fn();
  const cell: ReadonlyCell<string> = {
    getUnsafe: () => value,
    subscribe(onChange) {
      listener = onChange;
      return [value, vi.fn()];
    },
  };
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell })));
  expect(view.root.findByType('span').children).toEqual(['first']);
  value = 'second';
  act(() => listener(value));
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
  const subscribe = vi.fn((): ItemCleanupPair<string> => ['first', vi.fn()]);
  const cell = { getUnsafe: () => 'first', subscribe };
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell })));
  act(() => view.update(createElement(Reader, { cell })));
  expect(subscribe).toHaveBeenCalledOnce();
  act(() => view.unmount());
});

test('a server renders the current value', () => {
  const cell: ReadonlyCell<string> = {
    getUnsafe: () => 'first',
    subscribe: () => ['first', vi.fn()],
  };
  expect(renderToStaticMarkup(createElement(Reader, { cell }))).toBe(
    '<span>first</span>',
  );
});

test('a cell can be an instance of a class', () => {
  class ConstantCell implements ReadonlyCell<string> {
    readonly #value = 'first';
    getUnsafe() {
      return this.#value;
    }
    subscribe(): ItemCleanupPair<string> {
      return [this.#value, vi.fn()];
    }
  }
  const cell = new ConstantCell();
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { cell })));
  expect(view.root.findByType('span').children).toEqual(['first']);
  act(() => view.unmount());
});
