import { readPromise } from '@isograph/runtime';
import { expect, test } from 'vitest';
import * as input from '../src/__isograph/plugins/graphql/input';
import {
  createGraphQLStore,
  enumValue,
  getOrInsertRecord,
  getParentRecordKey,
  option,
  readLink,
  readLinks,
  readScalar,
  record,
  value,
} from '../src/__isograph/plugins/graphql/store';

const query = { __link: '__ROOT', __typename: 'Query' };
const pet = (id: string) => ({ __link: id, __typename: 'Pet' });

test('an argument that is left out is null in the key of a field', () => {
  const key = (first: unknown) =>
    getParentRecordKey('tags', [
      ['id', '3'],
      ['first', first],
    ]);
  expect(key(undefined)).toBe('tags____id___"3"____first___null');
  expect(key('null')).toBe('tags____id___"3"____first___"null"');
});

test('an object of the GraphQL store can have the ID `constructor`', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('constructor'))['name'] = 'Mimi';
  expect(graphqlStore.data).toEqual({ Pet: { constructor: { name: 'Mimi' } } });
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: unknown) =>
    readScalar(
      'Query',
      'count',
      [['until', input.option(input.value)]],
      value<number>,
    )({ self: null, parameters: { graphqlStore, until } });
  const root = getOrInsertRecord(graphqlStore, query);
  root['count____until___null'] = 2;
  root['count____until___1805'] = 3;

  const none = { kind: 'Option.None', value: null };
  expect(readPromise(count(none))).toBe(2);
  expect(readPromise(count({ kind: 'Option.Some', value: 1805 }))).toBe(3);
});

test('two orders of the members of a struct are one key', () => {
  const graphqlStore = createGraphQLStore();
  const location = input.inputObject(() => [
    ['lat', input.value],
    ['lng', input.value],
  ]);
  const count = (near: unknown) =>
    readScalar(
      'Query',
      'count',
      [['near', location]],
      value<number>,
    )({ self: null, parameters: { graphqlStore, near } });
  const root = getOrInsertRecord(graphqlStore, query);
  root['count____near___{"lat":47,"lng":8}'] = 2;
  expect(readPromise(count({ lng: 8, lat: 47 }))).toBe(2);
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

test('a list of the GraphQL store can be null and can contain null', () => {
  const graphqlStore = createGraphQLStore();
  const root = getOrInsertRecord(graphqlStore, query);
  const readIds = () => {
    const { mergedSelectionSet, readerSelectionSet } = readLinks(
      'Query',
      'pets',
      [],
      option(record),
      true,
    )({ self: null, parameters: { graphqlStore } });
    const [constructed] = mergedSelectionSet(({ value }) => [
      value?.id,
      () => {},
    ]);
    return readPromise(readerSelectionSet(constructed, (id) => id));
  };
  root['pets'] = [pet('1'), null];
  expect(readIds().value).toEqual(['1', undefined]);
  root['pets'] = null;
  expect(readIds()).toEqual({ kind: 'Option.None', value: null });
});

test('an enum value of the GraphQL store is a variant', () => {
  const graphqlStore = createGraphQLStore();
  getOrInsertRecord(graphqlStore, pet('1'))['species'] = 'CAT';
  const species = readScalar(
    'Pet',
    'species',
    [],
    enumValue('Species'),
  )({ self: '1', parameters: { graphqlStore } });
  expect(readPromise(species)).toEqual({ kind: 'Species.CAT', value: null });
});

test('a nullable link of the GraphQL store is an Option of the object', () => {
  const graphqlStore = createGraphQLStore();
  const read = (id: string) => {
    const { mergedSelectionSet } = readLink(
      'Query',
      'pet',
      [['id', input.value]],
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
