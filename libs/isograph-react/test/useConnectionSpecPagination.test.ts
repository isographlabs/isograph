// @vitest-environment happy-dom
import { act, renderHook } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { useConnectionSpecPagination } from '../src/index';
import { readErr, readOk, requestCell } from './requestCell';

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

function openList(fetch: typeof fetchPage, first = firstPage) {
  const load = (first: number, after: string | null) =>
    [requestCell(fetch(first, after)), () => {}] as const;
  return renderHook(() => useConnectionSpecPagination(load, first));
}

test('fetchMore continues after the last cursor until the last page', async () => {
  const fetch = vi.fn(fetchPage);
  const { result } = openList(fetch);
  expect(result.current.results).toEqual(firstPage.edges);
  expect(fetch).not.toHaveBeenCalled();

  await act(async () => readOk(result.current.latest).fetchMore?.(2));
  expect(fetch).toHaveBeenLastCalledWith(2, 'cursor b');
  expect(result.current.results).toEqual(edges.slice(0, 4));

  await act(async () => readOk(result.current.latest).fetchMore?.(5));
  expect(fetch).toHaveBeenLastCalledWith(5, 'cursor d');
  expect(result.current.results).toEqual(edges);
  expect(readOk(result.current.latest).fetchMore).toBeNull();
});

test('requestId increases with each request, also with a retry', async () => {
  const fetch = vi.fn(fetchPage).mockRejectedValueOnce('offline');
  const { result } = openList(fetch);
  expect(result.current.requestId).toBe(0);

  act(() => readOk(result.current.latest).fetchMore?.(2));
  expect(result.current.requestId).toBe(1);
  await act(async () => {});
  expect(result.current.requestId).toBe(1);

  await act(async () => readErr(result.current.latest).retry());
  expect(result.current.requestId).toBe(2);
});

test('there is nothing to fetch after a first page that is the last one', async () => {
  const { result } = openList(fetchPage, {
    ...firstPage,
    pageInfo: { hasNextPage: false, endCursor: 'cursor b' },
  });
  expect(readOk(result.current.latest).fetchMore).toBeNull();
});

test('rendering again returns the same object', async () => {
  const { result, rerender } = openList(fetchPage);
  const first = result.current;
  rerender();
  expect(result.current).toBe(first);
});
