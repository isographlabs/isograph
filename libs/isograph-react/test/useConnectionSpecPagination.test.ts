import { wrapPromise } from '@isograph/runtime';
import { act } from 'react-test-renderer';
import { assert, expect, test, vi } from 'vitest';
import {
  createRequests,
  type Page,
  type PageInfo,
  useConnectionSpecPagination,
  type UseConnectionSpecPaginationArgs,
} from '../src/index';
import { mountHook } from './mountHook';

const pages: { readonly [after: string]: Page<string, PageInfo> } = {
  start: {
    edges: ['a', 'b'],
    pageInfo: { hasNextPage: true, endCursor: 'after b' },
  },
  'after b': {
    edges: ['c'],
    pageInfo: { hasNextPage: false, endCursor: 'after c' },
  },
};

const fetchPage = async ({ after }: UseConnectionSpecPaginationArgs) =>
  pages[after ?? 'start']!;

function openList(fetch: typeof fetchPage) {
  const [requests] = createRequests(
    (args: UseConnectionSpecPaginationArgs) =>
      [wrapPromise(fetch(args)), () => {}] as const,
    { first: 2, after: null },
  );
  return mountHook(() => useConnectionSpecPagination(requests));
}

test('fetchMore continues after the last cursor until the last page', async () => {
  const fetch = vi.fn(fetchPage);
  const { result } = await openList(fetch);
  const first = result();
  assert(first.kind === 'HasMoreRecords');
  expect(first.results).toEqual(['a', 'b']);

  await act(async () => first.fetchMore(5));
  expect(fetch).toHaveBeenLastCalledWith({ first: 5, after: 'after b' });
  expect(result()).toEqual({ kind: 'NoMoreRecords', results: ['a', 'b', 'c'] });
});

test('a failed page keeps the results and can be retried', async () => {
  const offline = new Error('offline');
  const { result } = await openList(
    vi
      .fn(fetchPage)
      .mockResolvedValueOnce(pages['start']!)
      .mockRejectedValueOnce(offline),
  );
  const first = result();
  assert(first.kind === 'HasMoreRecords');

  await act(async () => first.fetchMore(5));
  const failed = result();
  assert(failed.kind === 'Failed');
  expect(failed.results).toBe(first.results);
  expect(failed.error).toBe(offline);

  await act(async () => failed.retry());
  expect(result()).toEqual({ kind: 'NoMoreRecords', results: ['a', 'b', 'c'] });
});

test('rendering again returns the same fetchMore', async () => {
  const { result, rerender } = await openList(fetchPage);
  const first = result();
  assert(first.kind === 'HasMoreRecords');

  rerender();
  expect(result()).toMatchObject({ fetchMore: first.fetchMore });
});
