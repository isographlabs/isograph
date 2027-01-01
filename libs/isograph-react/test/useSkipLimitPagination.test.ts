// @vitest-environment happy-dom
import { act, renderHook } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { useSkipLimitPagination } from '../src/index';
import { readOk, requestCell } from './requestCell';

const letters = ['a', 'b', 'c', 'd', 'e'];
const firstPage = ['a'];

const load = (skip: number, limit: number) =>
  [
    requestCell(Promise.resolve(letters.slice(skip, skip + limit))),
    () => {},
  ] as const;

test('fetchMore skips the loaded items until a page is empty', async () => {
  const loadPage = vi.fn(load);
  const { result } = renderHook(() =>
    useSkipLimitPagination(loadPage, firstPage),
  );
  const fetchMore = (count: number) =>
    act(async () => readOk(result.current.latest).fetchMore?.(count));

  await fetchMore(2);
  expect(result.current.results).toEqual(['a', 'b', 'c']);
  await fetchMore(5);
  expect(result.current.results).toEqual(letters);
  await fetchMore(5);
  expect(result.current.results).toEqual(letters);
  expect(readOk(result.current.latest).fetchMore).toBeNull();
  expect(loadPage.mock.calls).toEqual([
    [1, 2],
    [3, 5],
    [5, 5],
  ]);
});

test('there is nothing to fetch after an empty first page', () => {
  const emptyPage: ReadonlyArray<string> = [];
  const { result } = renderHook(() => useSkipLimitPagination(load, emptyPage));
  expect(readOk(result.current.latest).fetchMore).toBeNull();
});

test('rendering again returns the same object', () => {
  const { result, rerender } = renderHook(() =>
    useSkipLimitPagination(load, firstPage),
  );
  const first = result.current;
  rerender();
  expect(result.current).toBe(first);
});
