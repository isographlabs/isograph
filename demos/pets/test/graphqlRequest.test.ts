import { once } from 'node:events';
import type { ArgumentName } from '@isograph/runtime';
import { onNextChangeToRecord, type DataId } from '@isograph/store';
import { expect, onTestFinished, test, vi } from 'vitest';
import { iso } from '../src/__isograph/iso';
import { cellOf } from '../src/__isograph/plugins/graphql/cellOf';
import { graphqlField as petName } from '../src/__isograph/plugins/graphql/entities/Pet/fields/name';
import { graphqlField as pet } from '../src/__isograph/plugins/graphql/entities/Root/fields/pet';
import { sendRequest } from '../src/__isograph/plugins/graphql/fetch';
import type { FieldName } from '../src/__isograph/plugins/graphql/graphQLFieldKey';
import type { ResponseKey } from '../src/__isograph/plugins/graphql/graphqlLinkValues';
import { inputList } from '../src/__isograph/plugins/graphql/inputList';
import { inputOption } from '../src/__isograph/plugins/graphql/inputOption';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

const pending = { kind: 'Async.Pending', value: expect.any(Promise) };

const idArgument = 'id' as ArgumentName;
const petPage = iso(`fn(id: String) => PetPage(id)`);

test('a GraphQL request omits an absent variable and keeps the next index', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  const variables = [
    { kind: 'Option.None', value: null },
    { kind: 'Option.Some', value: ['a'] },
  ];
  sendRequest(
    '',
    'Query',
    pet.type,
    [],
    [inputOption((value) => value), inputOption(inputList((value) => value))],
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch).toHaveBeenCalledTimes(1);
  expect(graphqlFetch).toHaveBeenCalledWith('', { v1: ['a'] });
});

test('a null node is cached while its missing fields remain pending', async () => {
  const graphqlStore = createGraphQLStore();
  const [name] = cellOf(graphqlStore, petName, '1' as DataId, {});
  const nodeField = 'node' as FieldName;
  const [node] = cellOf(
    graphqlStore,
    {
      ...pet,
      field: nodeField,
    },
    null,
    { [idArgument]: '1' },
  );
  const changed = onNextChangeToRecord(graphqlStore, node.root);
  sendRequest(
    'query ($id: ID!) { node(id: $id) { id ... on Pet { name } } }',
    'Node',
    pet.type,
    [
      {
        field: nodeField,
        responseKey: 'node' as ResponseKey,
        args: [
          {
            name: idArgument,
            value: { kind: 'GraphQLArgumentValue.Variable', value: 'Id' },
          },
        ],
        nullable: [true],
        link: {
          type: petName.type,
          identity: 'Id',
          listDepth: pet.listDepth,
          selections: [
            {
              field: 'id' as FieldName,
              responseKey: 'id' as ResponseKey,
              args: [],
              nullable: [false],
              link: null,
            },
            {
              field: petName.field,
              responseKey: 'name' as ResponseKey,
              args: [],
              nullable: [false],
              link: null,
            },
          ],
        },
      },
    ],
    [],
  )({
    self: { id: '1' },
    parameters: {
      graphqlStore,
      graphqlFetch: async () => ({ data: { node: null } }),
      variables: [],
    },
  });
  await changed;
  expect(node.getUnsafe()).toEqual({
    kind: 'Async.Ready',
    value: { kind: 'Result.Ok', value: null },
  });
  expect(name.getUnsafe()).toEqual(pending);
});

test('a GraphQL response that arrives after the cleanup is not written', async () => {
  const graphqlStore = createGraphQLStore();
  const response = Promise.resolve({ data: { pet__v0: { id: '1' } } });
  const [, cleanup] = petPage(
    { graphqlStore, graphqlFetch: () => response },
    '1',
  );
  cleanup();
  await new Promise((resolve) => setTimeout(resolve));
  const [cell] = cellOf(graphqlStore, pet, null, { [idArgument]: '1' });
  expect(cell.getUnsafe()).toEqual(pending);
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
  const [cell] = cellOf(graphqlStore, pet, null, { [idArgument]: '1' });
  cell.subscribe(() => {
    throw exception;
  });
  petPage(
    {
      graphqlStore,
      graphqlFetch: async () => ({ data: { pet__v0: { id: '1' } } }),
    },
    '1',
  );
  expect((await rejection)[0]).toBe(exception);
});
