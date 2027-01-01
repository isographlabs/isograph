import { once } from 'node:events';
import { expect, onTestFinished, test, vi } from 'vitest';
import { sendRequest } from '../src/__isograph/plugins/graphql/fetch';
import { inputList } from '../src/__isograph/plugins/graphql/inputList';
import { inputOption } from '../src/__isograph/plugins/graphql/inputOption';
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

test('a request preserves nested link lists and reaches their cached IDs on failure', async () => {
  const graphqlStore = createGraphQLStore();
  const pets = graphqlStore.cell('Query', null, 'pets', {});
  const age = graphqlStore.cell('Pet', '1', 'age', {});
  function nextValue(cell: typeof pets) {
    return new Promise<unknown>((resolve) => {
      const [, unsubscribe] = cell.subscribe((value) => {
        unsubscribe();
        resolve(value);
      });
    });
  }
  function request(field: string, body: unknown) {
    const fetch = sendRequest(
      `query { pets { id ${field} } }`,
      'Query',
      'Query',
      [
        {
          field: 'pets',
          responseKey: 'pets',
          args: [],
          link: {
            type: 'Pet',
            listDepth: 2,
            selections: [{ ...selection, field, responseKey: field }],
          },
        },
      ],
      [],
    );
    const [, dispose] = fetch({
      self: null,
      parameters: {
        graphqlStore,
        graphqlFetch: async () => body,
        variables: [],
      },
    });
    onTestFinished(dispose);
  }
  const written = nextValue(pets);
  request('name', {
    data: {
      pets: [
        [{ id: '2', name: 'Mimi' }, null],
        null,
        [],
        [{ id: '1', name: 'Makayla' }],
      ],
    },
  });
  expect(await written).toEqual({
    kind: 'Async.Ready',
    value: { kind: 'Result.Ok', value: [['2', null], null, [], ['1']] },
  });
  const changed = nextValue(age);
  request('age', { errors: ['No ages.'] });
  expect(await changed).toEqual(failed);
  expect(graphqlStore.cell('Pet', '2', 'age', {}).getUnsafe()).toEqual(failed);
});

test('a GraphQL request omits an absent variable and keeps the next index', () => {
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
    [inputOption((value) => value), inputOption(inputList((value) => value))],
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch.mock.calls).toStrictEqual([['', { v1: ['a'] }]]);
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
