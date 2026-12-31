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

// The generated plan imports this module. The page is its data here, and not a
// component.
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

test('the home page shows the pets of the viewer', async ({
  onTestFinished,
}) => {
  const [HomePage, dispose] = iso(`fn() => HomePage`)(createGlobals());
  onTestFinished(dispose);
  // The render throws while the page waits for the response.
  const html = await vi.waitFor(() =>
    renderToStaticMarkup(createElement(HomePage)),
  );
  expect(html).toContain('My pets');
  expect(html.match(/<strong>\w+/g)).toEqual([
    '<strong>Makayla',
    '<strong>Mimi',
  ]);
});

test('a second call of the same fn has its values at once and sends its request again', async ({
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
  expect(globals.graphqlFetch).toHaveBeenCalledTimes(2);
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
      'query ($id: ID!) { node(id: $id) { ... on Pet { id favoritePhrase nicknames potentialBestFriends { id age name tagline } stats { cuteness intelligence } } } }',
      { id: 'pet-1' },
    ],
  ]);
  const html = await vi.waitFor(() =>
    renderToStaticMarkup(createElement(PetDetails)),
  );
  expect(html).toContain('Princess');
  expect(html).toContain('Cuteness: 50, intelligence: 100');
});
