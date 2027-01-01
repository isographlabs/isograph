import { expect, test, vi } from 'vitest';
import { sendRequest } from '../src/__isograph/plugins/graphql/fetch';
import { inputList } from '../src/__isograph/plugins/graphql/inputList';
import { inputOption } from '../src/__isograph/plugins/graphql/inputOption';
import { inputValue } from '../src/__isograph/plugins/graphql/inputValue';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

const selection = { args: [], link: null };
const sendName = sendRequest(
  'query { name }',
  'Query',
  'Query',
  [{ ...selection, responseKey: 'name', field: 'name' }],
  [],
);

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
    [inputOption(inputValue), inputOption(inputList(inputValue))],
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch).toHaveBeenCalledWith('', { v0: null, v1: ['a'] });
});

test('the errors of a GraphQL response are the error of the fields that wait for it', async () => {
  const graphqlStore = createGraphQLStore();
  const { promise } = graphqlStore.cell('Query', null, 'name', {}).getUnsafe();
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
  const { promise } = graphqlStore.cell('Pet', '1', 'name', {}).getUnsafe();
  sendRequest(
    '',
    'Node',
    'Pet',
    [{ ...selection, responseKey: 'name', field: 'name' }],
    [],
  )({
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
  const cell = graphqlStore.cell('Query', null, 'name', {});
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
  const { result } = graphqlStore.cell('Query', null, 'name', {}).getUnsafe();
  expect(result).toBeNull();
});
