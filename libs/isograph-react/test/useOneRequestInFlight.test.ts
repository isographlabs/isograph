// @vitest-environment happy-dom
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  getPromiseState,
  type PromiseWrapper,
  readPromise,
  wrapPromise,
} from '@isograph/runtime';
import { act, renderHook } from '@testing-library/react';
import { StrictMode, useLayoutEffect } from 'react';
import { assert, expect, test, vi } from 'vitest';
import { type Requests, useOneRequestInFlight } from '../src/index';

const upper = (
  letter: string,
  cleanup = () => {},
): ItemCleanupPair<PromiseWrapper<string>> => [
  wrapPromise(Promise.resolve(letter.toUpperCase())),
  cleanup,
];

const renderRequests = (
  load: (letter: string) => ItemCleanupPair<PromiseWrapper<string>>,
) =>
  renderHook((currentLoad) => useOneRequestInFlight(currentLoad), {
    initialProps: load,
  });

async function fetchMore(
  { latest }: Requests<string, [letter: string]>,
  letter: string,
) {
  await act(async () => readPromise(latest).fetchMore(letter));
}

test('values holds each request until the component unmounts', async () => {
  const disposed: string[] = [];
  const { result, unmount } = renderRequests((letter) =>
    upper(letter, () => disposed.push(letter)),
  );
  expect(result.current.values).toEqual([]);
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');
  expect(result.current.values).toEqual(['A', 'B']);
  expect(disposed).toEqual([]);

  unmount();
  expect(disposed).toEqual(['a', 'b']);
});

test('a second call before the next render replaces the first request', async () => {
  const disposed: string[] = [];
  const { result } = renderRequests((letter) =>
    upper(letter, () => disposed.push(letter)),
  );
  const { latest } = result.current;
  await act(async () => {
    readPromise(latest).fetchMore('a');
    readPromise(latest).fetchMore('b');
  });
  expect(result.current.values).toEqual(['B']);
  expect(result.current.requestId).toBe(2);
  expect(disposed).toEqual(['a']);
});

test('fetchMore of an older list makes no request', async () => {
  const load = vi.fn((letter: string) => upper(letter));
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  const older = result.current;
  await fetchMore(older, 'b');
  await fetchMore(older, 'ignored');
  expect(load.mock.calls).toEqual([['a'], ['b']]);
});

test('fetchMore of the first render makes no request after a page has loaded', async () => {
  const { result } = renderRequests((letter) => upper(letter));
  const first = result.current;
  await fetchMore(first, 'a');
  await fetchMore(first, 'ignored');
  expect(result.current.values).toEqual(['A']);
});

test('fetchMore makes no request after an unmount', async () => {
  const load = vi.fn((letter: string) => upper(letter));
  const { result, unmount } = renderRequests(load);
  unmount();
  await fetchMore(result.current, 'ignored');
  expect(load).not.toHaveBeenCalled();
});

test('a pending latest resolves to the value of its request', async () => {
  const { result } = renderRequests((letter) => upper(letter));
  act(() => readPromise(result.current.latest).fetchMore('a'));
  const { value } = await act(() => result.current.latest.promise);
  expect(value).toBe('A');
});

test('retry repeats the failed request and keeps the earlier values', async () => {
  const disposeFailed = vi.fn();
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce(upper('a'))
    .mockReturnValueOnce([
      wrapPromise(Promise.reject('offline')),
      disposeFailed,
    ]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');

  expect(result.current.values).toEqual(['A']);
  const state = getPromiseState(result.current.latest);
  assert(state.kind === 'Err');
  expect(state.error.error).toBe('offline');

  await act(async () => state.error.retry());
  expect(result.current.values).toEqual(['A', 'B']);
  expect(disposeFailed).toHaveBeenCalledOnce();
  expect(load.mock.calls).toEqual([['a'], ['b'], ['b']]);
});

test('retry of an older list keeps the values', async () => {
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce([wrapPromise(Promise.reject('offline')), () => {}]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  const state = getPromiseState(result.current.latest);
  assert(state.kind === 'Err');

  await act(async () => state.error.retry());
  await fetchMore(result.current, 'b');
  await act(async () => state.error.retry());
  expect(result.current.values).toEqual(['A', 'B']);
});

test('StrictMode can dispose a request that a layout effect made', async () => {
  const onRecoverableError = vi.fn();
  const { result } = renderHook(
    () => {
      const requests = useOneRequestInFlight(upper);
      useLayoutEffect(() => {
        readPromise(requests.latest).fetchMore('a');
      }, []);
      return requests;
    },
    { wrapper: StrictMode, onRecoverableError },
  );
  await act(async () => {});
  expect(result.current.values).toEqual(['A']);
  expect(onRecoverableError).not.toHaveBeenCalled();
});

test('a new load keeps the values and makes the next request', async () => {
  const { result, rerender } = renderRequests((letter) => upper(letter));
  await fetchMore(result.current, 'a');

  rerender((letter) => upper(`new ${letter}`));
  await fetchMore(result.current, 'b');
  expect(result.current.values).toEqual(['A', 'NEW B']);
});

test.each(['resolve', 'reject'] as const)(
  'the result changes when the request settles with %s',
  async (settle) => {
    const request = Promise.withResolvers<string>();
    const load = () => [wrapPromise(request.promise), () => {}] as const;
    const { result } = renderRequests(load);
    await fetchMore(result.current, 'a');
    const pending = result.current;

    await act(async () => request[settle]('A'));
    expect(result.current).not.toBe(pending);
  },
);
