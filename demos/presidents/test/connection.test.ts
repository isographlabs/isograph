import { expect, test, vi } from 'vitest';
import { fetchConnection } from '../src/data-layer/fakeEndpoint';

test('a page starts after the end cursor of the previous one', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  vi.spyOn(Math, 'random').mockReturnValue(0.5);
  onTestFinished(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });
  const fetchPage = async (first: number, after: string | null) => {
    const [page] = fetchConnection(first, after);
    vi.runAllTimers();
    const { edges, pageInfo } = await page.promise;
    return { numbers: edges.map(({ node }) => node.number), pageInfo };
  };

  const first = await fetchPage(2, null);
  expect(first.numbers).toEqual([1, 2]);
  expect(first.pageInfo).toMatchObject({
    hasNextPage: true,
    hasPreviousPage: false,
  });

  const last = await fetchPage(35, first.pageInfo.endCursor);
  expect(last.numbers.at(0)).toBe(3);
  expect(last.numbers.at(-1)).toBe(37);
  expect(last.pageInfo).toMatchObject({
    hasNextPage: false,
    hasPreviousPage: true,
  });
});
