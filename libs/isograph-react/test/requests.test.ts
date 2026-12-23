// @vitest-environment happy-dom
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  getPromiseState,
  type PromiseWrapper,
  readPromise,
  wrapPromise,
} from '@isograph/runtime';
import { act, render, renderHook } from '@testing-library/react';
import { createElement, memo, StrictMode, Suspense, useEffect } from 'react';
import { assert, expect, test, vi } from 'vitest';
import { type Requests, useOneRequestInFlight } from '../src/index';

const upper = (
  letter: string,
  cleanup = () => {},
): ItemCleanupPair<PromiseWrapper<string>> => [
  wrapPromise(Promise.resolve(letter.toUpperCase())),
  cleanup,
];

type Letters = Requests<string, string>;

const renderRequests = (
  load: (letter: string) => ItemCleanupPair<PromiseWrapper<string>>,
) =>
  renderHook((currentLoad) => useOneRequestInFlight(currentLoad), {
    initialProps: load,
    wrapper: StrictMode,
  });

async function fetchMore({ latest }: Letters, letter: string) {
  await act(async () => readPromise(latest).fetchMore?.(letter));
}

test('each request adds its value after the earlier ones', async () => {
  const load = vi.fn((letter: string) => upper(letter));
  const { result } = renderRequests(load);
  expect(result.current.values).toEqual([]);
  expect(load).not.toHaveBeenCalled();

  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');
  expect(result.current.values).toEqual(['A', 'B']);
});

test('only the first fetchMore of a render makes a request', async () => {
  const load = vi.fn((letter: string) => upper(letter));
  const { result } = renderRequests(load);
  const initial = result.current;
  act(() => {
    readPromise(initial.latest).fetchMore?.('a');
    readPromise(initial.latest).fetchMore?.('ignored');
  });
  expect(getPromiseState(result.current.latest).kind).toBe('Pending');
  await fetchMore(initial, 'ignored');
  await fetchMore(result.current, 'b');
  await fetchMore(initial, 'ignored');
  expect(load.mock.calls).toEqual([['a'], ['b']]);
});

test('retry repeats the failed request and keeps the earlier values', async () => {
  const offline = new Error('offline');
  const disposeFailed = vi.fn();
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce(upper('a'))
    .mockReturnValueOnce([wrapPromise(Promise.reject(offline)), disposeFailed]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');

  expect(result.current.values).toEqual(['A']);
  const state = getPromiseState(result.current.latest);
  assert(state.kind === 'Err');
  expect(state.error.error).toBe(offline);

  await act(async () => state.error.retry());
  expect(result.current.values).toEqual(['A', 'B']);
  expect(disposeFailed).toHaveBeenCalledOnce();
  await act(async () => state.error.retry());
  expect(load.mock.calls).toEqual([['a'], ['b'], ['b']]);
});

test('unmounting disposes every request once, latest first', async () => {
  const disposed: string[] = [];
  const { result, unmount } = renderRequests((letter) =>
    upper(letter, () => disposed.push(letter)),
  );
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');
  expect(disposed).toEqual([]);

  unmount();
  expect(disposed).toEqual(['b', 'a']);
});

test('a request that starts after the component unmounted is disposed', async () => {
  const started = vi.fn();
  const disposed = vi.fn();
  const { result, unmount } = renderRequests((letter) => {
    started();
    return upper(letter, disposed);
  });
  unmount();
  await fetchMore(result.current, 'a');
  expect(disposed).toHaveBeenCalledTimes(started.mock.calls.length);
});

test('fetchMore during the first render throws and makes no request', () => {
  const load = vi.fn((letter: string) => upper(letter));
  expect(() =>
    renderHook(() =>
      readPromise(useOneRequestInFlight(load).latest).fetchMore?.('a'),
    ),
  ).toThrow('fetchMore was called before the component mounted.');
  expect(load).not.toHaveBeenCalled();
});

test('an effect that loads on mount loads again after StrictMode disposes', async () => {
  const disposed = vi.fn();
  const load = vi.fn((letter: string) => upper(letter, disposed));
  const { result } = renderHook(
    () => {
      const requests = useOneRequestInFlight(load);
      useEffect(() => {
        const state = getPromiseState(requests.latest);
        if (state.kind === 'Ok' && requests.values.length === 0) {
          state.value.fetchMore?.('a');
        }
      }, [requests]);
      return requests;
    },
    { wrapper: StrictMode },
  );
  await act(async () => {});
  expect(result.current.values).toEqual(['A']);
  expect(load).toHaveBeenCalledTimes(2);
  expect(disposed).toHaveBeenCalledOnce();
});

test('a new load keeps the result and makes the next request', async () => {
  const { result, rerender } = renderRequests((letter) => upper(letter));
  await fetchMore(result.current, 'a');
  const loaded = result.current;

  rerender((letter) => upper(`new ${letter}`));
  expect(result.current).toBe(loaded);
  await fetchMore(loaded, 'b');
  expect(result.current.values).toEqual(['A', 'NEW B']);
});

type Latest = Letters['latest'];

test.each([
  ['suspends', (latest: Latest) => (readPromise(latest), 'Ok')],
  ['reads the state', (latest: Latest) => getPromiseState(latest).kind],
])('a memoized component that %s follows the request', async (_, read) => {
  const request = Promise.withResolvers<string>();
  const load = (_letter: string) =>
    [wrapPromise(request.promise), () => {}] as const;
  const Reader = memo(({ latest }: { readonly latest: Latest }) =>
    read(latest),
  );
  let requests: Letters;
  function List() {
    requests = useOneRequestInFlight(load);
    return createElement(
      Suspense,
      { fallback: 'Pending' },
      createElement(Reader, { latest: requests.latest }),
    );
  }
  const { container } = render(createElement(List), { wrapper: StrictMode });
  await fetchMore(requests!, 'a');
  expect(container.textContent).toContain('Pending');

  await act(async () => request.resolve('A'));
  expect(container.textContent).toBe('Ok');
  expect(requests!.values).toEqual(['A']);
});
