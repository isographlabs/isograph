import { expect, test, vi } from 'vitest';
import { sendRequest } from '../src/__isograph/plugins/graphql/fetch';
import {
  createGraphQLStore,
  getOrCreateCell,
} from '../src/__isograph/plugins/graphql/store';

const query = { __link: '__ROOT', __typename: 'Query' };
const selection = { args: [], link: null };
const sendName = sendRequest('query { name }', 'Query', 'Query', [
  { ...selection, responseKey: 'name', field: 'name' },
]);

test('the ID of an object without a field `id` is made of the link to it', async () => {
  const graphqlStore = createGraphQLStore();
  const pet = { id: '3', stats: {}, walks__v0: [{}, {}], query: {} };
  const response = Promise.resolve({ data: { pet } });
  const stats = { type: 'PetStats', id: 'Generated', selections: [] } as const;
  const walks = { type: 'Walk', id: 'Generated', selections: [] } as const;
  const root = { type: 'Query', id: 'Root', selections: [] } as const;
  const link = {
    type: 'Pet',
    id: 'Field',
    selections: [
      { ...selection, responseKey: 'stats', field: 'stats', link: stats },
      {
        responseKey: 'walks__v0',
        field: 'walks',
        args: [['year', 0]],
        link: walks,
      },
      { ...selection, responseKey: 'query', field: 'query', link: root },
    ],
  } as const;
  sendRequest('', 'Query', 'Query', [
    { ...selection, responseKey: 'pet', field: 'pet', link },
  ])({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: () => response,
      variables: [2020],
    },
  });
  await new Promise((resolve) => setTimeout(resolve));
  const valueOf = (key: string) =>
    graphqlStore['Pet']!['3']![key]!.getUnsafe().result;
  expect(valueOf('stats')).toEqual({
    kind: 'Ok',
    value: { __link: 'Pet:3.stats', __typename: 'PetStats' },
  });
  expect(valueOf('walks____year___2020')).toEqual({
    kind: 'Ok',
    value: [
      { __link: 'Pet:3.walks.0____year___2020', __typename: 'Walk' },
      { __link: 'Pet:3.walks.1____year___2020', __typename: 'Walk' },
    ],
  });
  expect(valueOf('query')).toEqual({ kind: 'Ok', value: query });
});

test('an Option in a variable of a GraphQL request is its value or null', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  const variables = [
    { kind: 'Option.None', value: null },
    { kind: 'Option.Some', value: ['a'] },
  ];
  sendRequest(
    '',
    'Query',
    'Query',
    [],
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch).toHaveBeenCalledWith('', { v0: null, v1: ['a'] });
});

test('the errors of a GraphQL response are the error of the fields that wait for it', async () => {
  const graphqlStore = createGraphQLStore();
  const { promise } = getOrCreateCell(
    graphqlStore,
    query,
    'name',
    {},
  ).getUnsafe();
  sendName({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: null, errors: ['No name.'] }),
      variables: [],
    },
  });
  await expect(promise).rejects.toMatchObject({ cause: ['No name.'] });
});

test('the fields of an object that the server no longer has get an error', async () => {
  const graphqlStore = createGraphQLStore();
  const pet = { __link: '1', __typename: 'Pet' };
  const { promise } = getOrCreateCell(
    graphqlStore,
    pet,
    'name',
    {},
  ).getUnsafe();
  sendRequest('', 'Node', 'Pet', [
    { ...selection, responseKey: 'name', field: 'name' },
  ])({
    self: { id: '1' },
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: { node: null } }),
      variables: [],
    },
  });
  await expect(promise).rejects.toThrow('The server has no Pet with the ID 1.');
});

test('a field with the error of a GraphQL request waits for the next request', async () => {
  const graphqlStore = createGraphQLStore();
  const cell = getOrCreateCell(graphqlStore, query, 'name', {});
  cell.writeError('No name.');
  sendName({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: () => new Promise(() => {}),
      variables: [],
    },
  });
  expect(cell.getUnsafe().result).toBeNull();
});

test('a GraphQL response that arrives after the cleanup is not written', async () => {
  const graphqlStore = createGraphQLStore();
  const response = Promise.resolve({ data: { name: 'Mimi' } });
  const [, cleanup] = sendName({
    self: null,
    parameters: { graphqlStore, graphqlFetch: () => response, variables: [] },
  });
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  const { result } = getOrCreateCell(
    graphqlStore,
    query,
    'name',
    {},
  ).getUnsafe();
  expect(result).toBeNull();
});
