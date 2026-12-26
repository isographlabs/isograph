// @vitest-environment happy-dom
import {
  getPromiseState,
  type ReadonlyCell,
  readPromise,
  wrapPromise,
} from '@isograph/runtime';
import { act, renderHook } from '@testing-library/react';
import { assert, expect, test, vi } from 'vitest';
import { useConnectionSpecPagination } from '../src/index';

const edges = [
  { cursor: 'cursor a', node: 'a' },
  { cursor: 'cursor b', node: 'b' },
  { cursor: 'cursor c', node: 'c' },
  { cursor: 'cursor d', node: 'd' },
  { cursor: 'cursor e', node: 'e' },
];

const fetchPage = async (_first: number, after: string | null) =>
  after === 'cursor b'
    ? {
        edges: edges.slice(2, 4),
        pageInfo: { hasNextPage: true, endCursor: 'cursor d' },
      }
    : {
        edges: edges.slice(4),
        pageInfo: { hasNextPage: false, endCursor: 'cursor e' },
      };

const firstPage = {
  edges: edges.slice(0, 2),
  pageInfo: { hasNextPage: true, endCursor: 'cursor b' },
};

const constantCell = <T>(value: T): ReadonlyCell<T> => ({
  subscribe: () => [value, () => {}],
  getUnsafe: () => value,
});

function openList(fetch: typeof fetchPage, first = firstPage) {
  const load = (first: number, after: string | null) =>
    [constantCell(wrapPromise(fetch(first, after))), () => {}] as const;
  return renderHook(() => useConnectionSpecPagination(load, first));
}

test('fetchMore continues after the last cursor until the last page', async () => {
  const fetch = vi.fn(fetchPage);
  const { result } = openList(fetch);
  expect(result.current.results).toEqual(firstPage.edges);
  expect(fetch).not.toHaveBeenCalled();

  await act(async () => readPromise(result.current.latest).fetchMore?.(2));
  expect(fetch).toHaveBeenLastCalledWith(2, 'cursor b');
  expect(result.current.results).toEqual(edges.slice(0, 4));

  await act(async () => readPromise(result.current.latest).fetchMore?.(5));
  expect(fetch).toHaveBeenLastCalledWith(5, 'cursor d');
  expect(result.current.results).toEqual(edges);
  expect(readPromise(result.current.latest).fetchMore).toBeNull();
});

test('fetchMore of a pending page continues after that page', async () => {
  const { result } = openList(fetchPage);
  act(() => readPromise(result.current.latest).fetchMore?.(2));
  const { fetchMore } = await act(() => result.current.latest.promise);
  await act(async () => fetchMore?.(5));
  expect(result.current.results).toEqual(edges);
});

test('requestId increases with each request, also with a retry', async () => {
  const fetch = vi.fn(fetchPage).mockRejectedValueOnce('offline');
  const { result } = openList(fetch);
  expect(result.current.requestId).toBe(0);

  act(() => readPromise(result.current.latest).fetchMore?.(2));
  expect(result.current.requestId).toBe(1);
  await act(async () => {});
  expect(result.current.requestId).toBe(1);

  const state = getPromiseState(result.current.latest);
  assert(state.kind === 'Err');
  await act(async () => state.error.retry());
  expect(result.current.requestId).toBe(2);
});

test('there is nothing to fetch after a first page that is the last one', async () => {
  const { result } = openList(fetchPage, {
    ...firstPage,
    pageInfo: { hasNextPage: false, endCursor: 'cursor b' },
  });
  expect(readPromise(result.current.latest).fetchMore).toBeNull();
});

test('rendering again returns the same object', async () => {
  const { result, rerender } = openList(fetchPage);
  const first = result.current;
  rerender();
  expect(result.current).toBe(first);
});
