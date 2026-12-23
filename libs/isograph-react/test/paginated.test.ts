import { wrapPromise } from '@isograph/runtime';
import { assert, expect, test } from 'vitest';
import { paginated } from '../src/index';
import { nextChange } from './nextChange';

function openList(loadPage: (page: number) => Promise<ReadonlyArray<string>>) {
  const disposed: string[] = [];
  const field = paginated(
    (page: number) => [
      wrapPromise(
        loadPage(page).then((edges) => ({ edges, pageInfo: { page } })),
      ),
      () => disposed.push(`page ${page}`),
    ],
    1,
  );
  const [constructed, cleanup] = field.mergedSelectionSet((letter) => [
    letter.toUpperCase(),
    () => disposed.push(letter),
  ]);
  const list = field.readerSelectionSet(constructed, (letter) => ({ letter }));
  return { list, cleanup, disposed };
}

test('a reader gets its own rows, in one entry per page', async () => {
  const { list } = openList(async (page) => (page === 1 ? ['a', 'b'] : ['c']));
  const pending = list.get();
  expect(list.get()).toBe(pending);
  assert(pending.kind === 'Pending');
  const first = await nextChange(list);
  assert(first.kind === 'Loaded');
  expect(first.values).toEqual([
    { edges: [{ letter: 'A' }, { letter: 'B' }], pageInfo: { page: 1 } },
  ]);
  expect(await pending.latest.promise).toBe(first.values[0]);

  first.fetchMore(2);
  expect(list.get().values).toBe(first.values);
  const second = await nextChange(list);
  expect(second.values[0]).toBe(first.values[0]);
  expect(second.values[1]).toEqual({
    edges: [{ letter: 'C' }],
    pageInfo: { page: 2 },
  });
});

test('the cleanup disposes the rows and the page in flight', async () => {
  const { list, cleanup, disposed } = openList((page) =>
    page === 1 ? Promise.resolve(['a', 'b']) : new Promise<never>(() => {}),
  );
  const first = await nextChange(list);
  assert(first.kind === 'Loaded');
  first.fetchMore(2);

  cleanup();
  expect(disposed).toEqual(['page 2', 'b', 'a', 'page 1']);
});
