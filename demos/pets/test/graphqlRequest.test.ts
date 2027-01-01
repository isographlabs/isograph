import { once } from 'node:events';
import { expect, onTestFinished, test, vi } from 'vitest';
import { sendRequest } from '../src/__isograph/plugins/graphql/fetch';
import { inputList } from '../src/__isograph/plugins/graphql/inputList';
import { inputOption } from '../src/__isograph/plugins/graphql/inputOption';
import { inputValue } from '../src/__isograph/plugins/graphql/inputValue';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

const pending = { kind: 'Async.Pending', value: null };
const failed = {
  kind: 'Async.Ready',
  value: { kind: 'Result.Err', value: null },
};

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

test('a GraphQL response with errors is an error of the fields that wait for it', async () => {
  const graphqlStore = createGraphQLStore();
  const { getUnsafe } = graphqlStore.cell('Query', null, 'name', {});
  sendName({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: null, errors: ['No name.'] }),
      variables: [],
    },
  });
  await vi.waitFor(() => expect(getUnsafe()).toEqual(failed));
});

test('the fields of an object that the server no longer has get an error', async () => {
  const graphqlStore = createGraphQLStore();
  const { getUnsafe } = graphqlStore.cell('Pet', '1', 'name', {});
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
  await vi.waitFor(() => expect(getUnsafe()).toEqual(failed));
});

test('a field with the error of a GraphQL request waits for the next request', async () => {
  const graphqlStore = createGraphQLStore();
  const cell = graphqlStore.cell('Query', null, 'name', {});
  cell.writeError();
  sendName({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: () => new Promise(() => {}),
      variables: [],
    },
  });
  expect(cell.getUnsafe()).toEqual(pending);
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
  const { getUnsafe } = graphqlStore.cell('Query', null, 'name', {});
  expect(getUnsafe()).toEqual(pending);
});

test('an exception of a reader during the write of a GraphQL response is not caught', async () => {
  // A listener of vitest makes the run fail after an unhandled rejection.
  const listeners = process.listeners('unhandledRejection');
  process.removeAllListeners('unhandledRejection');
  onTestFinished(() =>
    listeners.forEach((listener) => process.on('unhandledRejection', listener)),
  );
  const rejection = once(process, 'unhandledRejection');

  const graphqlStore = createGraphQLStore();
  const exception = new Error();
  graphqlStore.cell('Query', null, 'name', {}).subscribe(() => {
    throw exception;
  });
  sendName({
    self: null,
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: { name: 'Makayla' } }),
      variables: [],
    },
  });
  expect((await rejection)[0]).toBe(exception);
});
