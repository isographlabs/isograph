import type { ItemCleanupPair } from '@isograph/disposable-types';
import { expect, test, vi } from 'vitest';
import type { Root__VicePresidentsPage__param } from '../src/__isograph/entities/Root/fields/VicePresidentsPage/param_type';
import type { VicePresident__RevealHomeState__param } from '../src/__isograph/entities/VicePresident/fields/RevealHomeState/param_type';
import { iso } from '../src/__isograph/iso';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';
import { graphqlFetch } from '../src/data-layer/graphqlFetch';

type PageData = ReturnType<
  Root__VicePresidentsPage__param['data']['getUnsafe']
>;
type RevealHomeStateData = ReturnType<
  VicePresident__RevealHomeState__param['data']['getUnsafe']
>;

// The generated plan imports these modules. The page and `RevealHomeState` are
// their data here, and not components.
vi.mock('../src/application/pages/VicePresidentsPage', () => ({
  VicePresidentsPage: ({ data }: Root__VicePresidentsPage__param) =>
    data.getUnsafe(),
  VicePresidentNameplate: () => null,
}));
vi.mock('../src/application/components/RevealHomeState', () => ({
  RevealHomeState: ({ data }: VicePresident__RevealHomeState__param) =>
    data.getUnsafe(),
}));

test('a call of loadHomeState requests the home state of the vice president', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  // One request in ten fails.
  vi.spyOn(Math, 'random').mockReturnValue(0.5);
  onTestFinished(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });
  const fetch = vi.fn(graphqlFetch);
  // `App.tsx` has a literal with this exact text.
  const [page, disposePage] = iso(`
        fn(id: String) => VicePresidentsPage(id)
      `)(
    { graphqlStore: createGraphQLStore(), graphqlFetch: fetch },
    '3',
  ) as unknown as ItemCleanupPair<PageData>;
  onTestFinished(disposePage);
  await vi.runAllTimersAsync();
  const { Some: vicePresident } = await page.vicePresident.getUnsafe().promise;
  const { loadHomeState } = vicePresident!
    .RevealHomeState as unknown as RevealHomeStateData;
  fetch.mockClear();

  const [{ homeState }, dispose] = loadHomeState();
  onTestFinished(dispose);
  expect(fetch.mock.calls).toEqual([
    [
      'query ($id: ID!) { node(id: $id) { ... on VicePresident { id homeState } } }',
      { id: '3' },
    ],
  ]);
  await vi.runAllTimersAsync();
  expect(await homeState.getUnsafe().promise).toBe('New York');
});
