import { wrapPromise } from '@isograph/runtime';
import { act } from 'react-test-renderer';
import { assert, expect, test, vi } from 'vitest';
import {
  createRequests,
  useSkipLimitPagination,
  type UseSkipLimitPaginationArgs,
} from '../src/index';
import { mountHook } from './mountHook';

const letters = ['a', 'b', 'c'];

const fetchPage = async ({ skip, limit }: UseSkipLimitPaginationArgs) => ({
  edges: letters.slice(skip, skip + limit),
  pageInfo: null,
});

function openList(fetch: typeof fetchPage) {
  const [requests] = createRequests(
    (args: UseSkipLimitPaginationArgs) =>
      [wrapPromise(fetch(args)), () => {}] as const,
    { skip: 0, limit: 2 },
  );
  return mountHook(() => useSkipLimitPagination(requests));
}

test('fetchMore skips the rows that already loaded', async () => {
  const fetch = vi.fn(fetchPage);
  const { result } = await openList(fetch);
  const first = result();
  assert(first.kind === 'Complete');
  expect(first.results).toEqual(['a', 'b']);

  await act(async () => first.fetchMore(5));
  expect(fetch).toHaveBeenLastCalledWith({ skip: 2, limit: 5 });
  expect(result()).toMatchObject({
    kind: 'Complete',
    results: ['a', 'b', 'c'],
  });
});

test('a failed page keeps the results and can be retried', async () => {
  const offline = new Error('offline');
  const { result } = await openList(
    vi
      .fn(fetchPage)
      .mockResolvedValueOnce({ edges: ['a', 'b'], pageInfo: null })
      .mockRejectedValueOnce(offline),
  );
  const first = result();
  assert(first.kind === 'Complete');

  await act(async () => first.fetchMore(5));
  const failed = result();
  assert(failed.kind === 'Failed');
  expect(failed.results).toBe(first.results);
  expect(failed.error).toBe(offline);

  await act(async () => failed.retry());
  expect(result()).toMatchObject({
    kind: 'Complete',
    results: ['a', 'b', 'c'],
  });
});
