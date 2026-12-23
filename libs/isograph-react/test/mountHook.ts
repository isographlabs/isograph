import { createElement, Fragment } from 'react';
import { act, create } from 'react-test-renderer';

/** `result` returns the hook's result from the latest render. */
export async function mountHook<T>(useHook: () => T) {
  let result: { readonly current: T } | null = null;
  function Reader() {
    result = { current: useHook() };
    return null;
  }
  const view = create(createElement(Fragment));
  await act(async () => view.update(createElement(Reader)));
  return {
    result: (): T => result!.current,
    rerender: () => act(() => view.update(createElement(Reader))),
  };
}
