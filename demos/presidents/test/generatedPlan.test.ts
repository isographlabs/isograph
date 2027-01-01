import type { ItemCleanupPair } from '@isograph/disposable-types';
import { assert, expect, test, vi } from 'vitest';
import type { Root__TimelinePage__param } from '../src/__isograph/entities/Root/fields/TimelinePage/param_type';
import { iso } from '../src/__isograph/iso';
import { noCache } from '../src/data-layer/fetchCache';

// The generated plan imports this module. The page is its data here, and not a
// component.
vi.mock('../src/application/pages/TimelinePage', () => ({
  TimelinePage: ({ data }: Root__TimelinePage__param) => data,
}));
// This module needs `window`.
vi.mock('../src/favorites', () => ({
  favorite: () => ({
    getUnsafe: () => 'false',
    subscribe: () => ['false', () => {}],
  }),
}));

test('the generated plan of the timeline loads two pages of the same size', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  vi.spyOn(Math, 'random').mockReturnValue(0.5);
  onTestFinished(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  // `App.tsx` has a literal with this exact text.
  const [page, disposePage] = iso(
    `fn(pageSize: Number) => TimelinePage(pageSize)`,
  )({ cache: noCache }, 2) as unknown as ItemCleanupPair<
    Root__TimelinePage__param['data']
  >;
  onTestFinished(disposePage);
  await vi.runAllTimersAsync();
  const firstPage = page.firstPage.getUnsafe();
  assert(
    firstPage.kind === 'Async.Ready' && firstPage.value.kind === 'Result.Ok',
  );
  const first = firstPage.value.value.presidentsConnection;
  expect(first.edges.map(({ node }) => node.id)).toEqual([1, 2]);

  const [next, disposeNext] = page.loadMoreTerms(first.pageInfo.endCursor);
  onTestFinished(disposeNext);
  await vi.runAllTimersAsync();
  const second = next.getUnsafe().presidentsConnection;
  assert(second.kind === 'Async.Ready' && second.value.kind === 'Result.Ok');
  expect(second.value.value.edges.map(({ node }) => node.id)).toEqual([3, 4]);
});
