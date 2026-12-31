import { readPromise } from '@isograph/runtime';
import { expect, test } from 'vitest';
import {
  createGraphQLStore,
  getOrInsertRecord,
  getParentRecordKey,
  option,
  readLink,
  readScalar,
  record,
  value,
} from '../src/__isograph/plugins/graphql/store';

const query = { __link: '__ROOT', __typename: 'Query' };
const pet = (id: string) => ({ __link: id, __typename: 'Pet' });

test('an Option in an argument is its value or null in the key of a field', () => {
  const key = (first: unknown) =>
    getParentRecordKey('tags', [
      ['id', '3'],
      ['first', first],
    ]);
  expect(key({ kind: 'Option.None', value: null })).toBe(
    'tags____id___"3"____first___null',
  );
  expect(key({ kind: 'Option.Some', value: 'null' })).toBe(
    'tags____id___"3"____first___"null"',
  );
});

test('an object of the GraphQL store can have the ID `constructor`', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('constructor'))['name'] = 'Mimi';
  expect(graphqlStore.data).toEqual({ Pet: { constructor: { name: 'Mimi' } } });
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: number) =>
    readScalar(
      'Query',
      'count',
      ['until'],
      value<number>,
    )({ self: null, parameters: { graphqlStore, until } });
  const root = getOrInsertRecord(graphqlStore, query);
  root['count____until___1801'] = 2;
  root['count____until___1805'] = 3;

  expect(readPromise(count(1801))).toBe(2);
  expect(readPromise(count(1805))).toBe(3);
});

test('a nullable field of the GraphQL store is an Option', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('3'))['nickname'] = null;
  const nickname = readScalar(
    'Pet',
    'nickname',
    [],
    option(value<string>),
  )({ self: '3', parameters: { graphqlStore } });
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
});

test('a nullable link of the GraphQL store is an Option of the object', () => {
  const graphqlStore = createGraphQLStore();
  const read = (id: string) => {
    const { mergedSelectionSet } = readLink(
      'Query',
      'pet',
      ['id'],
      option(record),
    )({ self: null, parameters: { graphqlStore, id } });
    const [found] = mergedSelectionSet((record) => [record, () => {}]);
    return readPromise(found);
  };
  const root = getOrInsertRecord(graphqlStore, query);
  root['pet____id___"3"'] = pet('3');
  root['pet____id___"99"'] = null;

  expect(read('3')).toEqual({ kind: 'Option.Some', value: { id: '3' } });
  expect(read('99')).toEqual({ kind: 'Option.None', value: null });
});
