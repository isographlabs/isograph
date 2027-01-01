import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import { unhandledRejections } from './fixture';
import {
  type GraphQLFetch,
  sendRequest,
} from '../src/__isograph/plugins/graphql/fetch';
import * as input from '../src/__isograph/plugins/graphql/input';
import type {
  NormalizationAstNodes,
  VariableName,
} from '../src/__isograph/plugins/graphql/normalize';
import {
  idOf,
  item,
  object,
  option,
  readLinks,
  readScalar,
  record,
  root,
  some,
  value,
} from '../src/__isograph/plugins/graphql/read';
import {
  type ArgumentName,
  createGraphQLStore,
  type DataId,
  type FieldName,
  getOrInsertRecord,
  type ParentRecordKey,
  ROOT_ID,
  type TypeName,
} from '../src/__isograph/plugins/graphql/store';

const queryType = 'Query' as TypeName;
const petType = 'Pet' as TypeName;
const petField = 'pet' as FieldName;
const nameField = 'name' as FieldName;

const name = { kind: 'Scalar', fieldName: nameField, arguments: [] } as const;
const sendName = sendRequest(
  { text: 'query { name }', normalizationAst: [name], conversions: [] },
  queryType,
  null,
);
const readName = readScalar(root(queryType), nameField, [], value<string>);
const sendPet = sendRequest(
  {
    text: '',
    normalizationAst: [
      {
        kind: 'Linked',
        fieldName: petField,
        arguments: [],
        listDepth: 0,
        concreteType: petType,
        selections: [name],
      },
    ],
    conversions: [],
  },
  queryType,
  null,
);

const responses = () => new Promise((resolve) => setTimeout(resolve));

const inputOf = (graphqlFetch: GraphQLFetch) => ({
  self: null,
  parameters: {
    graphqlStore: createGraphQLStore(),
    graphqlFetch,
    variables: [],
  },
});

test('an Option in a variable of a GraphQL request is its value or is left out', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  const none = { kind: 'Option.None', value: null };
  const variables = [
    none,
    { kind: 'Option.Some', value: [{ kind: 'Option.Some', value: 'a' }, none] },
  ];
  sendRequest(
    {
      text: '',
      normalizationAst: [],
      conversions: [
        input.option(input.value),
        input.option(input.list(input.option(input.value))),
      ],
    },
    queryType,
    null,
  )({
    self: null,
    parameters: { graphqlStore: createGraphQLStore(), graphqlFetch, variables },
  });
  expect(graphqlFetch.mock.calls).toStrictEqual([['', { v1: ['a', null] }]]);
});

test('a value from the response of another request wakes a field', async () => {
  const stepInput = inputOf(async () => ({ data: { name: 'Mimi' } }));
  const { parameters } = stepInput;
  const graphqlFetch = () => new Promise(() => {});
  sendName({ self: null, parameters: { ...parameters, graphqlFetch } });
  const { promise } = readName(stepInput);
  sendName(stepInput);
  expect(await promise).toBe('Mimi');
  expect(parameters.graphqlStore.subscriptions.size).toBe(0);
});

test('a field that the GraphQL response lacks is null', async () => {
  const stepInput = inputOf(async () => ({ data: {} }));
  sendName(stepInput);
  expect(await readName(stepInput).promise).toBeNull();
});

test('a record that is None sends no GraphQL request', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  sendRequest(
    { text: '', normalizationAst: [], conversions: [] },
    queryType,
    some(idOf(object(petType))),
  )({
    ...inputOf(graphqlFetch),
    self: option(value<{ readonly id: string }>)(null),
  });
  expect(graphqlFetch).not.toHaveBeenCalled();
});

test('the ID of a record that is Some is a variable of its GraphQL request', () => {
  const graphqlFetch = vi.fn(async () => ({ data: {} }));
  sendRequest(
    { text: '', normalizationAst: [], conversions: [] },
    queryType,
    some(idOf(object(petType))),
  )({
    ...inputOf(graphqlFetch),
    self: option(value<{ readonly id: string }>)({ id: '3' }),
  });
  expect(graphqlFetch).toHaveBeenCalledWith('', { id: '3' });
});

test('the ID of an object without the field `id` is made of the link to it', async () => {
  const linked = {
    kind: 'Linked',
    arguments: [],
    listDepth: 0,
    selections: [],
  } as const;
  const walks = {
    ...linked,
    fieldName: 'walks' as FieldName,
    arguments: [['year' as ArgumentName, 'v0' as VariableName]],
    listDepth: 2,
    concreteType: 'Walk' as TypeName,
  } as const;
  const query = { ...linked, fieldName: 'query' as FieldName };
  const ast: NormalizationAstNodes = [
    {
      ...linked,
      fieldName: petField,
      concreteType: petType,
      selections: [walks, { ...query, concreteType: queryType }],
    },
  ];
  const pet = { id: '3', walks____year___v_v0: [null, [null, {}]], query: {} };
  const { parameters } = inputOf(async () => ({ data: { pet } }));
  sendRequest(
    { text: '', normalizationAst: ast, conversions: [input.value] },
    queryType,
    null,
  )({ self: null, parameters: { ...parameters, variables: [2020] } });
  await responses();
  const id = 'Pet:3.walks.1.1____year___2020';
  expect(parameters.graphqlStore.data[petType]!['3' as DataId]).toEqual({
    walks____year___2020: [null, [null, { __link: id, __typename: 'Walk' }]],
    query: { __link: '__ROOT', __typename: 'Query' },
  });
});

test('a request fails if the schema does not have the type of an object in a union', async () => {
  const rejections = await unhandledRejections(async () => {
    sendRequest(
      {
        text: '',
        normalizationAst: [
          {
            kind: 'Linked',
            fieldName: 'search' as FieldName,
            arguments: [],
            listDepth: 0,
            concreteType: null,
            abstractType: {
              name: 'Match' as TypeName,
              possibleTypes: [petType],
            },
            selections: [],
          },
        ],
        conversions: [],
      },
      queryType,
      null,
    )(inputOf(async () => ({ data: { search: { __typename: 'Fish' } } })));
    await responses();
  });
  expect(rejections).toMatchObject([
    { message: 'The schema has no type `Fish` for `Match`.' },
  ]);
});

test('a GraphQL response with errors is the cause of an error that nothing handles', async () => {
  const response = { data: null, errors: ['No name.'] };
  const rejections = await unhandledRejections(async () => {
    sendName(inputOf(async () => response));
    await responses();
  });
  expect(rejections).toMatchObject([
    { message: 'Network response had errors', cause: response },
  ]);
});

test('a field stays suspended if the GraphQL response has another object in its place', async () => {
  const stepInput = inputOf(
    vi
      .fn<GraphQLFetch>()
      .mockResolvedValueOnce({ data: { pet: { id: '4', name: 'Kiki' } } })
      .mockResolvedValueOnce({ data: { pet: { id: '3', name: 'Mimi' } } }),
  );
  const { graphqlStore } = stepInput.parameters;
  const query = getOrInsertRecord(graphqlStore, {
    __link: ROOT_ID,
    __typename: queryType,
  });
  query['pet' as ParentRecordKey] = {
    __link: '3' as DataId,
    __typename: petType,
  };
  sendPet(stepInput);
  const readPetName = readScalar(object(petType), nameField, [], value<string>);
  const [petName] = readLinks(
    root(queryType),
    petField,
    [],
    record,
    item,
  )(stepInput).mergedSelectionSet(({ id }) => [
    readPetName({ ...stepInput, self: id }),
    () => {},
  ]);
  await responses();
  sendPet(stepInput);
  expect(await readPromise(petName).promise).toBe('Mimi');
});
