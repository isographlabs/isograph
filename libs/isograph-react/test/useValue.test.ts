import { createElement, Fragment } from 'react';
import { act, create } from 'react-test-renderer';
import { expect, test, vi } from 'vitest';
import { createValue, type Value } from '@isograph/runtime';
import { useValue } from '../src/index';

function Reader({ value }: { readonly value: Value<string> }) {
  return createElement('span', null, useValue(value));
}

test('a mounted reader displays the initial value and subsequent writes', () => {
  const value = createValue('first');
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { value })));
  expect(view.root.findByType('span').children).toEqual(['first']);
  act(() => value.set('second'));
  expect(view.root.findByType('span').children).toEqual(['second']);
  act(() => view.unmount());
});

test('switching values and unmounting release the previous subscription', () => {
  const releaseFirst = vi.fn();
  const releaseSecond = vi.fn();
  const first = { ...createValue('first'), subscribe: () => releaseFirst };
  const second = { ...createValue('second'), subscribe: () => releaseSecond };
  const view = create(createElement(Fragment));
  act(() => view.update(createElement(Reader, { value: first })));
  act(() => view.update(createElement(Reader, { value: second })));
  expect(releaseFirst).toHaveBeenCalledOnce();
  expect(view.root.findByType('span').children).toEqual(['second']);
  act(() => view.unmount());
  expect(releaseSecond).toHaveBeenCalledOnce();
});
