import type { ItemCleanupPair } from '@isograph/disposable-types';
import { graphql } from 'graphql';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test, vi } from 'vitest';
import { createPetsSchema } from '../server/schema.ts';
import type { Root__PetPage__param } from '../src/__isograph/entities/Root/fields/PetPage/param_type';
import { iso } from '../src/__isograph/iso';
import type { GraphQLFetch } from '../src/__isograph/plugins/graphql/fetch';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

type PetPageData = ReturnType<Root__PetPage__param['data']['getUnsafe']>;

vi.mock('../src/PetPage', () => ({
  PetPage: ({ data }: Root__PetPage__param) => data.getUnsafe(),
}));

function createGlobals() {
  const schema = createPetsSchema();
  const graphqlFetch = vi.fn<GraphQLFetch>((source, variableValues) =>
    graphql({ schema, source, variableValues }),
  );
  return { graphqlStore: createGraphQLStore(), graphqlFetch };
}

test('the home page shows the pets of the viewer, the youngest cats, the news and the favorite pet', async ({
  onTestFinished,
}) => {
  const [HomePage, dispose] = iso(`fn() => HomePage`)(createGlobals());
  onTestFinished(dispose);
  const html = await vi.waitFor(() =>
    renderToStaticMarkup(createElement(HomePage)),
  );
  expect(html).toContain('My pets');
  expect(html).toContain('Dog, age: 16');
  expect(html).toContain('<li>Check-in: Dreamland</li>');
  expect(html.match(/<strong>\w+/g)).toEqual([
    '<strong>Makayla',
    '<strong>Mimi',
    '<strong>Tiberius',
    '<strong>Kiki',
    '<strong>Mimi',
    '<strong>Tiberius',
  ]);
});

test('a second call of the same fn has its values at once and sends its requests again', async ({
  onTestFinished,
}) => {
  const globals = createGlobals();
  const load = () => {
    const [HomePage, dispose] = iso(`fn() => HomePage`)(globals);
    onTestFinished(dispose);
    return () => renderToStaticMarkup(createElement(HomePage));
  };
  const html = await vi.waitFor(load());
  expect(load()()).toBe(html);
  expect(globals.graphqlFetch).toHaveBeenCalledTimes(4);
});

test('a call of loadDetails requests the details of the pet', async ({
  onTestFinished,
}) => {
  const globals = createGlobals();
  // `App.tsx` has a literal with this exact text.
  const [page, disposePage] = iso(`fn(id: String) => PetPage(id)`)(
    globals,
    'pet-1',
  ) as unknown as ItemCleanupPair<PetPageData>;
  onTestFinished(disposePage);
  const { Some: pet } = await page.pet.promise;
  globals.graphqlFetch.mockClear();

  const [PetDetails, dispose] = pet!.loadDetails();
  onTestFinished(dispose);
  expect(globals.graphqlFetch.mock.calls).toEqual([
    [
      'query ($id: ID!, $v0: Int, $v1: Int!) { node____id___v_id: node(id: $id) { ... on Pet { activities { __typename id time ... on CheckIn { CheckIn__location: location } ... on VetVisit { VetVisit__reason: reason } } checkIns____limit___v_v0____skip___v_v1: checkIns(limit: $v0, skip: $v1) { id location time } favoritePhrase id nicknames potentialBestFriends { age id name species tagline } stats { cuteness intelligence } vetVisits { id reason } } } }',
      { id: 'pet-1', v0: 3, v1: 0 },
    ],
  ]);
  const html = await vi.waitFor(() =>
    renderToStaticMarkup(createElement(PetDetails)),
  );
  expect(html).toContain('Princess');
  expect(html).toContain('2026-03-14: Dreamland');
  expect(html).toContain('Cuteness: 50, intelligence: 100');
});
