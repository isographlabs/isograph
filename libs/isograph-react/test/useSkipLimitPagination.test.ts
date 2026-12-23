// @vitest-environment happy-dom
import { readPromise, wrapPromise } from '@isograph/runtime';
import { act, renderHook } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import {
  useSkipLimitPagination,
  type UseSkipLimitPaginationArgs,
} from '../src/index';

const letters = ['a', 'b', 'c', 'd', 'e'];

const load = ({ skip, limit }: UseSkipLimitPaginationArgs) =>
  [
    wrapPromise(Promise.resolve(letters.slice(skip, skip + limit))),
    () => {},
  ] as const;

test('fetchMore skips the loaded items until a page is empty', async () => {
  const loadPage = vi.fn(load);
  const { result } = renderHook(() =>
    useSkipLimitPagination(loadPage, { skip: 1 }),
  );
  const fetchMore = (count: number) =>
    act(async () => readPromise(result.current.latest).fetchMore?.(count));

  await fetchMore(2);
  expect(result.current.results).toEqual(['b', 'c']);
  await fetchMore(5);
  expect(result.current.results).toEqual(['b', 'c', 'd', 'e']);
  await fetchMore(5);
  expect(result.current.results).toEqual(['b', 'c', 'd', 'e']);
  expect(readPromise(result.current.latest).fetchMore).toBeNull();
  expect(loadPage.mock.calls).toEqual([
    [{ skip: 1, limit: 2 }],
    [{ skip: 3, limit: 5 }],
    [{ skip: 5, limit: 5 }],
  ]);
});

test('fetchMore of a pending page continues after that page', async () => {
  const { result } = renderHook(() =>
    useSkipLimitPagination(load, { skip: 0 }),
  );
  act(() => readPromise(result.current.latest).fetchMore?.(2));
  const { fetchMore } = await act(() => result.current.latest.promise);
  await act(async () => fetchMore?.(5));
  expect(result.current.results).toEqual(letters);
});

test('rendering again returns the same object', () => {
  const { result, rerender } = renderHook(() =>
    useSkipLimitPagination(load, { skip: 0 }),
  );
  const first = result.current;
  rerender();
  expect(result.current).toBe(first);
});
