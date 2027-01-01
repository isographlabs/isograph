// @vitest-environment happy-dom
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import { act, renderHook } from '@testing-library/react';
import { StrictMode, useLayoutEffect } from 'react';
import { expect, test, vi } from 'vitest';
import {
  type AsyncResult,
  type Requests,
  useOneRequestInFlight,
} from '../src/index';
import { ok, readErr, readOk, requestCell } from './requestCell';

const upper = (
  letter: string,
  cleanup = () => {},
): ItemCleanupPair<ReadonlyCell<AsyncResult<string>>> => [
  requestCell(Promise.resolve(letter.toUpperCase())),
  cleanup,
];

const renderRequests = (
  load: (letter: string) => ItemCleanupPair<ReadonlyCell<AsyncResult<string>>>,
) =>
  renderHook((currentLoad) => useOneRequestInFlight(currentLoad), {
    initialProps: load,
  });

async function fetchMore(
  { latest }: Requests<string, [letter: string]>,
  letter: string,
) {
  await act(async () => readOk(latest).fetchMore(letter));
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
    readOk(latest).fetchMore('a');
    readOk(latest).fetchMore('b');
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

test('latest is pending and then has the value of its request', async () => {
  const { result } = renderRequests((letter) => upper(letter));
  act(() => readOk(result.current.latest).fetchMore('a'));
  expect(result.current.latest.kind).toBe('Async.Pending');
  await act(async () => {});
  expect(readOk(result.current.latest).value).toBe('A');
});

test('values changes with the cell of an earlier request', async () => {
  const first = requestCell(Promise.resolve('A'));
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce([first, () => {}]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');
  act(() => first.set(ok('new A')));
  expect(result.current.values).toEqual(['new A', 'B']);
});

test('unmounting releases the subscription to a cell', async () => {
  const release = vi.fn();
  const cell: ReadonlyCell<AsyncResult<string>> = {
    getUnsafe: () => ok('A'),
    subscribe: () => [ok('A'), release],
  };
  const { result, unmount } = renderRequests(() => [cell, () => {}]);
  await fetchMore(result.current, 'a');
  expect(release).not.toHaveBeenCalled();
  unmount();
  expect(release).toHaveBeenCalledOnce();
});

test('retry repeats the failed request and keeps the earlier values', async () => {
  const disposeFailed = vi.fn();
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce(upper('a'))
    .mockReturnValueOnce([
      requestCell(Promise.reject('offline')),
      disposeFailed,
    ]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  await fetchMore(result.current, 'b');

  expect(result.current.values).toEqual(['A']);
  await act(async () => readErr(result.current.latest).retry());
  expect(result.current.values).toEqual(['A', 'B']);
  expect(disposeFailed).toHaveBeenCalledOnce();
  expect(load.mock.calls).toEqual([['a'], ['b'], ['b']]);
});

test('retry of an older list keeps the values', async () => {
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce([requestCell(Promise.reject('offline')), () => {}]);
  const { result } = renderRequests(load);
  await fetchMore(result.current, 'a');
  const { retry } = readErr(result.current.latest);

  await act(async () => retry());
  await fetchMore(result.current, 'b');
  await act(async () => retry());
  expect(result.current.values).toEqual(['A', 'B']);
});

test('StrictMode can dispose a request that a layout effect made', async () => {
  const onRecoverableError = vi.fn();
  const { result } = renderHook(
    () => {
      const requests = useOneRequestInFlight(upper);
      useLayoutEffect(() => {
        readOk(requests.latest).fetchMore('a');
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
    const load = () => [requestCell(request.promise), () => {}] as const;
    const { result } = renderRequests(load);
    await fetchMore(result.current, 'a');
    const pending = result.current;

    await act(async () => request[settle]('A'));
    expect(result.current).not.toBe(pending);
  },
);
