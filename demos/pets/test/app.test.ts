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

type PetPageData = Root__PetPage__param['data'];

// The generated plan imports this module. The page is its data here, and not a
// component.
vi.mock('../src/PetPage', () => ({
  PetPage: ({ data }: Root__PetPage__param) => data,
}));

function createGlobals() {
  const schema = createPetsSchema();
  const graphqlFetch = vi.fn<GraphQLFetch>((source, variableValues) =>
    graphql({ schema, source, variableValues }),
  );
  return { graphqlStore: createGraphQLStore(), graphqlFetch };
}

test('the home page shows the six pets, which one request asks for', async ({
  onTestFinished,
}) => {
  const globals = createGlobals();
  const [HomePage, dispose] = iso(`fn() => HomePage`)(globals);
  onTestFinished(dispose);
  expect(globals.graphqlFetch).toHaveBeenCalledOnce();
  expect(renderToStaticMarkup(createElement(HomePage))).toContain('Loading…');
  await vi.waitFor(() =>
    expect(
      renderToStaticMarkup(createElement(HomePage)).match(/<strong>\w+/g),
    ).toEqual([
      '<strong>Makayla',
      '<strong>Mimi',
      '<strong>Henry',
      '<strong>Tiberius',
      '<strong>Kiki',
      '<strong>Rezor',
    ]),
  );
});

test('a call of loadDetails requests the details of the pet', async ({
  onTestFinished,
}) => {
  const globals = createGlobals();
  // `PetsApp.tsx` has a literal with this exact text.
  const [page, disposePage] = iso(`fn(id: String) => PetPage(id)`)(
    globals,
    'pet-1',
  ) as unknown as ItemCleanupPair<PetPageData>;
  onTestFinished(disposePage);
  const loadDetails = await vi.waitFor(() => {
    const pet = page.getUnsafe();
    if (
      pet.kind === 'Result.Err' ||
      pet.value.kind === 'Async.Pending' ||
      pet.value.value.kind === 'Option.None'
    ) {
      throw new Error('The page does not have the pet.');
    }
    return pet.value.value.value.pet.loadDetails;
  });
  globals.graphqlFetch.mockClear();

  const [PetDetails, dispose] = loadDetails();
  onTestFinished(dispose);
  expect(globals.graphqlFetch.mock.calls).toStrictEqual([
    [
      'query ($id: ID!, $v0: Int, $v1: Int!) { node(id: $id) { ... on Pet { id checkIns__v0__v1: checkIns(limit: $v0, skip: $v1) { id } favoritePhrase nicknames } } }',
      { id: 'pet-1', v1: 0 },
    ],
  ]);
  await vi.waitFor(() => {
    const details = renderToStaticMarkup(createElement(PetDetails));
    expect(details).toContain('Princess');
    expect(details).toContain('<h2>Check-ins</h2><p>6</p>');
  });
});
