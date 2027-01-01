import { readPromise } from '@isograph/runtime';
import { expect, test } from 'vitest';
import * as input from '../src/__isograph/plugins/graphql/input';
import {
  item,
  object,
  option,
  readLinks,
  readScalar,
  record,
  root,
  value,
} from '../src/__isograph/plugins/graphql/read';
import {
  type ArgumentName,
  createGraphQLStore,
  type DataId,
  type FieldName,
  getOrInsertRecord,
  getParentRecordKey,
  type ParentRecordKey,
  ROOT_ID,
  type TypeName,
} from '../src/__isograph/plugins/graphql/store';

const query = { __link: ROOT_ID, __typename: 'Query' as TypeName };
const pet = (id: string) => ({
  __link: id as DataId,
  __typename: 'Pet' as TypeName,
});

test('an argument that is left out is null in the key of a field', () => {
  const key = (first: unknown) =>
    getParentRecordKey('tags' as FieldName, [
      ['id' as ArgumentName, '3'],
      ['first' as ArgumentName, first],
    ]);
  expect(key(undefined)).toBe('tags____id___"3"____first___null');
  expect(key('null')).toBe('tags____id___"3"____first___"null"');
});

test('an object of the GraphQL store can have the ID `constructor`', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('constructor'))[
    'name' as ParentRecordKey
  ] = 'Mimi';
  expect(graphqlStore.data).toEqual({ Pet: { constructor: { name: 'Mimi' } } });
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: unknown) =>
    readScalar(
      root('Query' as TypeName),
      'count' as FieldName,
      [['until' as ArgumentName, input.option(input.value)]],
      value<number>,
    )({
      self: null,
      parameters: { graphqlStore, ['until' as ArgumentName]: until },
    });
  const queryRecord = getOrInsertRecord(graphqlStore, query);
  queryRecord['count____until___null' as ParentRecordKey] = 2;
  queryRecord['count____until___1805' as ParentRecordKey] = 3;

  const none = { kind: 'Option.None', value: null };
  expect(readPromise(count(none))).toBe(2);
  expect(readPromise(count({ kind: 'Option.Some', value: 1805 }))).toBe(3);
});

test('a nullable field of the GraphQL store is an Option', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('3'))['nickname' as ParentRecordKey] =
    null;
  const nickname = readScalar(
    object('Pet' as TypeName),
    'nickname' as FieldName,
    [],
    option(value<string>),
  )({ self: '3', parameters: { graphqlStore } });
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
});

test('a nullable link of the GraphQL store is an Option of the object', () => {
  const graphqlStore = createGraphQLStore();
  const read = (id: string) => {
    const { mergedSelectionSet } = readLinks(
      root('Query' as TypeName),
      'pet' as FieldName,
      [['id' as ArgumentName, input.value]],
      option(record),
      item,
    )({ self: null, parameters: { graphqlStore, ['id' as ArgumentName]: id } });
    const [found] = mergedSelectionSet((record) => [record, () => {}]);
    return readPromise(found);
  };
  const queryRecord = getOrInsertRecord(graphqlStore, query);
  queryRecord['pet____id___"3"' as ParentRecordKey] = pet('3');
  queryRecord['pet____id___"99"' as ParentRecordKey] = null;

  expect(read('3')).toEqual({ kind: 'Option.Some', value: { id: '3' } });
  expect(read('99')).toEqual({ kind: 'Option.None', value: null });
});
