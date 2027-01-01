import type { ItemCleanupPair } from '@isograph/disposable-types';
import { assert, expect, test, vi } from 'vitest';
import type { Root__TimelinePage__param } from '../src/__isograph/entities/Root/fields/TimelinePage/param_type';
import { iso } from '../src/__isograph/iso';
import { noCache } from '../src/data-layer/fetchCache';

type TimelineData = ReturnType<Root__TimelinePage__param['data']['getUnsafe']>;

// The generated plan imports this module. The page is its data here, and not a
// component.
vi.mock('../src/application/pages/TimelinePage', () => ({
  TimelinePage: ({ data }: Root__TimelinePage__param) => data.getUnsafe(),
}));
// This module needs `window`.
vi.mock('../src/favorites', () => ({ favorite: () => null }));

test('the generated plan of the timeline loads two pages of the same size', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  vi.spyOn(Math, 'random').mockReturnValue(0.5);
  onTestFinished(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });
  const load = async (connection: TimelineData['firstPage']) => {
    await vi.runAllTimersAsync();
    const page = connection.getUnsafe();
    assert(page.kind === 'Async.Ready' && page.value.kind === 'Result.Ok');
    const { edges, pageInfo } = page.value.value;
    return { ids: edges.map(({ node }) => node.id), pageInfo };
  };

  // `App.tsx` has a literal with this exact text.
  const [page, disposePage] = iso(
    `fn(pageSize: Number) => TimelinePage(pageSize)`,
  )({ cache: noCache }, 2) as unknown as ItemCleanupPair<TimelineData>;
  onTestFinished(disposePage);
  const first = await load(page.firstPage);
  expect(first.ids).toEqual([1, 2]);

  const [connection, disposeConnection] = page.loadMoreTerms(
    first.pageInfo.endCursor,
  );
  onTestFinished(disposeConnection);
  expect((await load(connection)).ids).toEqual([3, 4]);
});
