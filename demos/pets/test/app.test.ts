import type { ItemCleanupPair } from '@isograph/disposable-types';
import { onNextChangeToRecord } from '@isograph/store';
import { graphql } from 'graphql';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { expect, onTestFinished, test, vi } from 'vitest';
import { createPetsSchema } from '../server/schema.ts';
import type { Root__PetPage__param } from '../src/__isograph/entities/Root/fields/PetPage/param_type';
import { iso } from '../src/__isograph/iso';
import type { GraphQLFetch } from '../src/__isograph/plugins/graphql/fetch';
import {
  createGraphQLStore,
  type GraphQLStore,
} from '../src/__isograph/plugins/graphql/store';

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

function requestSettled(store: GraphQLStore) {
  const request = [...store.retention.retainedQueries].at(-1)!;
  return onNextChangeToRecord(store, request.root);
}

test('the home page shows the six pets, which one request asks for', async () => {
  const globals = createGlobals();
  const [HomePage, dispose] = iso(`fn() => HomePage`)(globals);
  onTestFinished(dispose);
  expect(globals.graphqlFetch).toHaveBeenCalledOnce();
  expect(globals.graphqlFetch).toHaveBeenCalledWith(
    expect.stringContaining(
      'petsById(ids: ["pet-1", "pet-2", "pet-3", "pet-4", "pet-5", "pet-6"])',
    ),
    {},
  );
  expect(renderToStaticMarkup(createElement(HomePage))).toContain('Loading…');
  await requestSettled(globals.graphqlStore);
  expect(
    renderToStaticMarkup(createElement(HomePage)).match(/<strong>\w+/g),
  ).toEqual([
    '<strong>Makayla',
    '<strong>Mimi',
    '<strong>Henry',
    '<strong>Tiberius',
    '<strong>Kiki',
    '<strong>Rezor',
  ]);
});

test.each([
  {
    id: 'pet-1',
    nickname: 'Princess',
    cuteness: '50 of 100',
    checkIns: 6,
    ownership: 'You own this pet.',
    potentialBestFriends: ['Henry', 'Tiberius', 'Kiki', 'Rezor'],
  },
  {
    id: 'pet-3',
    nickname: 'Booboo',
    cuteness: '35 of 100',
    checkIns: 1,
    ownership: 'You do not own this pet.',
    potentialBestFriends: ['Mimi', 'Tiberius', 'Kiki', 'Rezor'],
  },
])(
  'loadDetails requests the viewer and the details of $id in one call',
  async ({
    id,
    nickname,
    cuteness,
    checkIns,
    ownership,
    potentialBestFriends,
  }) => {
    const globals = createGlobals();
    // `PetsApp.tsx` has a literal with this exact text.
    const [page, disposePage] = iso(`fn(id: String) => PetPage(id)`)(
      globals,
      id,
    ) as unknown as ItemCleanupPair<PetPageData>;
    onTestFinished(disposePage);
    expect(globals.graphqlFetch).toHaveBeenCalledWith(
      expect.stringContaining('pet(id: $v0)'),
      { v0: id },
    );
    await requestSettled(globals.graphqlStore);
    const pet = page.getUnsafe();
    if (
      pet.kind === 'Result.Err' ||
      pet.value.kind === 'Async.Pending' ||
      pet.value.value.kind === 'Option.None'
    ) {
      throw new Error('The page does not have the pet.');
    }
    const { loadDetails } = pet.value.value.value.pet;
    globals.graphqlFetch.mockClear();

    const [PetDetails, dispose] = loadDetails();
    onTestFinished(dispose);
    expect(globals.graphqlFetch).toHaveBeenCalledOnce();
    expect(globals.graphqlFetch).toHaveBeenCalledWith(
      'query ($id: ID!) { node(id: $id) { ... on Pet { id checkIns____skip___l_0: checkIns(skip: 0) { id } favoritePhrase nicknames owners { id } potentialBestFriends { id age name tagline } stats { cuteness } } } viewer { id } }',
      { id },
    );
    await requestSettled(globals.graphqlStore);
    const details = renderToStaticMarkup(createElement(PetDetails));
    expect(details).toContain(ownership);
    expect(details).toContain(nickname);
    expect(details).toContain(`<h2>Cuteness</h2><p>${cuteness}</p>`);
    expect(details).toContain(`<h2>Check-ins</h2><p>${checkIns}</p>`);
    expect(details.match(/(?<=<strong>)\w+/g)).toEqual(potentialBestFriends);
  },
);
