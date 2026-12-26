import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import type { Root__TimelinePage__param } from '../src/__isograph/entities/Root/fields/TimelinePage/param_type';
import { iso } from '../src/__isograph/iso';
import { noopEnvironment } from '../src/environment';

type TimelineData = ReturnType<Root__TimelinePage__param['data']['getUnsafe']>;

// The generated plan imports this module. The page is its data here, and not a
// component.
vi.mock('../src/application/pages/TimelinePage', () => ({
  TimelinePage: ({ data }: Root__TimelinePage__param) => data.getUnsafe(),
}));
// This module needs `window`.
vi.mock('../src/storage', () => ({ favorite: () => null }));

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
    vi.runAllTimers();
    const { edges, pageInfo } = await connection.promise;
    return { numbers: edges.map(({ node }) => node.number), pageInfo };
  };

  const [pageCell, disposePage] = iso(
    `fn(pageSize: Number) => TimelinePage(pageSize)`,
  )(noopEnvironment, 2) as unknown as ItemCleanupPair<
    ReadonlyCell<TimelineData>
  >;
  onTestFinished(disposePage);
  const page = pageCell.getUnsafe();
  const first = await load(page.firstPage);
  expect(first.numbers).toEqual([1, 2]);

  const [connection, disposeConnection] = page.loadMoreTerms(
    first.pageInfo.endCursor,
    1,
  );
  onTestFinished(disposeConnection);
  expect((await load(connection.getUnsafe())).numbers).toEqual([3, 4]);
});
