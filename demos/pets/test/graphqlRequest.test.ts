import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import {
  endRequest,
  type GraphQLFetch,
  sendRequest,
} from '../src/__isograph/plugins/graphql/fetch';
import * as input from '../src/__isograph/plugins/graphql/input';
import {
  createGraphQLStore,
  getOrInsertRecord,
  readLink,
  readScalar,
  record,
  value,
} from '../src/__isograph/plugins/graphql/store';

const name = { kind: 'Scalar', fieldName: 'name', arguments: [] } as const;
const sendName = sendRequest('query { name }', [name], []);
const readName = readScalar('Query', 'name', [], value<string>);
const sendPet = sendRequest(
  '',
  [
    {
      kind: 'Linked',
      fieldName: 'pet',
      arguments: [],
      concreteType: 'Pet',
      selections: [name],
    },
  ],
  [],
);

const inputOf = (graphqlFetch: GraphQLFetch) => ({
  self: null,
  parameters: {
    graphqlStore: createGraphQLStore(),
    graphqlFetch,
    variables: [],
  },
});

test('a variable of a GraphQL request is left out for None and has the name of an enum value', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  const none = { kind: 'Option.None', value: null };
  const variables = [
    none,
    {
      kind: 'Option.Some',
      value: [
        { kind: 'Option.Some', value: { kind: 'Species.CAT', value: null } },
        none,
      ],
    },
  ];
  sendRequest(
    '',
    [],
    [
      input.option(input.value),
      input.option(input.list(input.option(input.enumValue))),
    ],
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch.mock.calls).toStrictEqual([['', { v1: ['CAT', null] }]]);
});

test('a value from the response of another request wakes a field', async () => {
  const input = inputOf(async () => ({ data: { name: 'Mimi' } }));
  const { parameters } = input;
  const graphqlFetch = () => new Promise(() => {});
  sendName({ self: null, parameters: { ...parameters, graphqlFetch } });
  const { promise } = readName(input);
  sendName(input);
  expect(await promise).toBe('Mimi');
  expect(parameters.graphqlStore.subscriptions.size).toBe(0);
});

test('a field without a value fails with the request of its own plan', async () => {
  const input = inputOf(() => Promise.reject(new Error('No server.')));
  sendName(input);
  // A linked client field runs a plan with another request in between.
  const { parameters } = input;
  const graphqlFetch = () => new Promise(() => {});
  sendName({ self: null, parameters: { ...parameters, graphqlFetch } });
  endRequest(input);
  const { promise } = readName(input);
  endRequest(input);
  await expect(promise).rejects.toThrow('No server.');
});

test('a field of an object from the response of another request fails with the request of its own page', async () => {
  const input = inputOf(async () => ({
    data: { pet: { id: '3', name: 'Mimi' } },
  }));
  const { parameters } = input;
  let fail = () => {};
  const graphqlFetch = () =>
    new Promise((_, reject) => {
      fail = () => reject(new Error('No server.'));
    });
  sendPet({ self: null, parameters: { ...parameters, graphqlFetch } });
  const readEmail = readScalar('Pet', 'email', [], value<string>);
  const [email] = readLink(
    'Query',
    'pet',
    [],
    record,
  )(input).mergedSelectionSet(({ id }) => [
    readEmail({ ...input, self: id }),
    () => {},
  ]);
  endRequest(input);
  sendPet(input);
  endRequest(input);
  const { promise } = await email.promise;
  fail();
  await expect(promise).rejects.toThrow('No server.');
  expect(parameters.graphqlStore.subscriptions.size).toBe(0);
});

test('a field that the GraphQL response lacks is null', async () => {
  const input = inputOf(async () => ({ data: {} }));
  sendName(input);
  expect(await readName(input).promise).toBeNull();
});

test('a record that is None sends no GraphQL request and keeps the one of the outer plan', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  const graphqlStore = createGraphQLStore();
  const outer = Promise.resolve();
  graphqlStore.requests.push(outer);
  sendRequest(
    '',
    [],
    [],
  )({
    self: { kind: 'Option.None', value: null },
    parameters: { graphqlStore, graphqlFetch, variables: [] },
  });
  endRequest({ parameters: { graphqlStore } });
  expect(graphqlFetch).not.toHaveBeenCalled();
  expect(graphqlStore.requests.at(-1)).toBe(outer);
});

test('a record that is Some of `Root` sends a GraphQL request', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  sendName({
    ...inputOf(graphqlFetch),
    self: { kind: 'Option.Some', value: null },
  });
  expect(graphqlFetch).toHaveBeenCalled();
});

test('the ID of an object without the field `id` is made of the link to it', async () => {
  const linked = {
    kind: 'Linked',
    arguments: [],
    selections: [],
  } as const;
  const pet = { id: '3', stats: {}, walks____year___v_v0: [{}, {}], query: {} };
  const graphqlStore = createGraphQLStore();
  sendRequest(
    '',
    [
      {
        ...linked,
        fieldName: 'pet',
        concreteType: 'Pet',
        selections: [
          { ...linked, fieldName: 'stats', concreteType: 'PetStats' },
          {
            ...linked,
            fieldName: 'walks',
            arguments: [['year', 'v0']],
            concreteType: 'Walk',
          },
          { ...linked, fieldName: 'query', concreteType: 'Query' },
        ],
      },
    ],
    [input.value],
  )({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: { pet } }),
      variables: [2020],
    },
  });
  await graphqlStore.requests[0];
  expect(graphqlStore.data['Pet']!['3']).toEqual({
    stats: { __link: 'Pet:3.stats', __typename: 'PetStats' },
    walks____year___2020: [
      { __link: 'Pet:3.walks.0____year___2020', __typename: 'Walk' },
      { __link: 'Pet:3.walks.1____year___2020', __typename: 'Walk' },
    ],
    query: { __link: '__ROOT', __typename: 'Query' },
  });
});

test('the ID of an object whose `id` is not a string is made of the link to it', async () => {
  const input = inputOf(async () => ({ data: { tag: { id: { code: 1 } } } }));
  sendRequest(
    '',
    [
      {
        kind: 'Linked',
        fieldName: 'tag',
        arguments: [],
        concreteType: 'Tag',
        selections: [],
      },
    ],
    [],
  )(input);
  const { graphqlStore } = input.parameters;
  await graphqlStore.requests[0];
  expect(graphqlStore.data['Tag']).toEqual({ 'Query:__ROOT.tag': {} });
});

test('a GraphQL response with errors is the cause of the error of the fields that wait for it', async () => {
  const response = { data: null, errors: ['No name.'] };
  const input = inputOf(async () => response);
  sendName(input);
  await expect(readName(input).promise).rejects.toMatchObject({
    message: 'Network response had errors',
    cause: response,
  });
});

test('a field without a value fails if the server no longer has its object', async () => {
  const input = inputOf(async () => ({ data: { node____id___v_id: null } }));
  sendRequest(
    '',
    [
      {
        kind: 'Linked',
        fieldName: 'node',
        arguments: [['id', 'id']],
        concreteType: 'Pet',
        selections: [name],
      },
    ],
    [],
  )({ ...input, self: { id: '3' } });
  const readPetName = readScalar('Pet', 'name', [], value<string>);
  const { promise } = readPetName({ ...input, self: '3' });
  await expect(promise).rejects.toThrow('The server has no Pet with the ID 3.');
});

test('a field stops waiting if the cleanup ran before the GraphQL response', async () => {
  const input = inputOf(async () => ({ data: { name: 'Mimi' } }));
  const [, cleanup] = sendName(input);
  const { promise } = readName(input);
  cleanup();
  await expect(promise).rejects.toThrow(
    'The cleanup ran before the GraphQL response arrived.',
  );
  expect(input.parameters.graphqlStore.subscriptions.size).toBe(0);
});

test('a field stays suspended if the GraphQL response has another object in its place', async () => {
  const input = inputOf(
    vi
      .fn<GraphQLFetch>()
      .mockResolvedValueOnce({ data: { pet: { id: '4', name: 'Kiki' } } })
      .mockResolvedValueOnce({ data: { pet: { id: '3', name: 'Mimi' } } }),
  );
  const { graphqlStore } = input.parameters;
  const root = getOrInsertRecord(graphqlStore, {
    __link: '__ROOT',
    __typename: 'Query',
  });
  root['pet'] = { __link: '3', __typename: 'Pet' };
  sendPet(input);
  const readPetName = readScalar('Pet', 'name', [], value<string>);
  const [petName] = readLink(
    'Query',
    'pet',
    [],
    record,
  )(input).mergedSelectionSet(({ id }) => [
    readPetName({ ...input, self: id }),
    () => {},
  ]);
  await graphqlStore.requests[0];
  sendPet(input);
  expect(await readPromise(petName).promise).toBe('Mimi');
});
