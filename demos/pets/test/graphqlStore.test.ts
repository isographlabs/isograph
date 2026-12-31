import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import {
  createGraphQLStore,
  getOrCreateEntry,
  option,
  readLink,
  readLinks,
  readScalar,
  record,
  value,
} from '../src/__isograph/plugins/graphql/store';

const query = { __link: '__ROOT', __typename: 'Query' };
const pet = (id: string) => ({
  __link: id,
  __typename: 'Pet',
});

test('the GraphQL store has an entry by type, ID and field with its arguments', () => {
  const graphqlStore = createGraphQLStore();
  const name = getOrCreateEntry(graphqlStore, pet('3'), 'name', {});
  const kiki = getOrCreateEntry(graphqlStore, query, 'pet', {
    id: '3',
  });
  expect(graphqlStore['Pet']?.['3']?.['name']).toBe(name);
  expect(graphqlStore['Query']?.['__ROOT']).toEqual({
    'pet____id___"3"': kiki,
  });
});

test('an Option in an argument is its value or null in the key of a field', () => {
  const graphqlStore = createGraphQLStore();
  const tags = (first: unknown) =>
    getOrCreateEntry(graphqlStore, query, 'tags', { first });
  tags({ kind: 'Option.None', value: null });
  tags({ kind: 'Option.Some', value: 'null' });
  expect(Object.keys(graphqlStore['Query']!['__ROOT']!)).toEqual([
    'tags____first___null',
    'tags____first___"null"',
  ]);
});

test('an object of the GraphQL store can have the ID `constructor`', () => {
  const graphqlStore = createGraphQLStore();
  const link = pet('constructor');
  const name = getOrCreateEntry(graphqlStore, link, 'name', {});
  expect(graphqlStore['Pet']?.['constructor']).toEqual({ name });
});

test('a field of the GraphQL store takes the first value that it can get and keeps it', async () => {
  const graphqlStore = createGraphQLStore();
  const readCount = () =>
    readScalar(
      'Query',
      'count',
      value<number>,
    )({ self: null, parameters: { graphqlStore } });
  const count = readCount();
  expect(count.result).toBeNull();

  const { write } = getOrCreateEntry(graphqlStore, query, 'count', {});
  write(1);
  expect(await count.promise).toBe(1);
  write(2);
  expect(readPromise(count)).toBe(1);
  expect(readPromise(readCount())).toBe(2);
});

test('a read of the GraphQL store after an error waits for the next value', async () => {
  const entry = getOrCreateEntry(createGraphQLStore(), query, 'count', {});
  const failed = entry.read();
  entry.writeError('No count.');
  const { promise } = entry.read();
  await expect(failed.promise).rejects.toBe('No count.');
  entry.write(1);
  expect(await promise).toBe(1);
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: number) =>
    readScalar(
      'Query',
      'count',
      value<number>,
    )({ self: null, parameters: { graphqlStore, until } });
  getOrCreateEntry(graphqlStore, query, 'count', { until: 1801 }).write(2);
  getOrCreateEntry(graphqlStore, query, 'count', { until: 1805 }).write(3);

  expect(readPromise(count(1801))).toBe(2);
  expect(readPromise(count(1805))).toBe(3);
});

test('a nullable field of the GraphQL store is an Option', () => {
  const graphqlStore = createGraphQLStore();
  getOrCreateEntry(graphqlStore, pet('3'), 'nickname', {}).write(null);
  const nickname = readScalar(
    'Pet',
    'nickname',
    option(value<string>),
  )({ self: '3', parameters: { graphqlStore } });
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
});

test('a cleanup disposes the records of a list that arrives later', async () => {
  const graphqlStore = createGraphQLStore();
  const { mergedSelectionSet } = readLinks(
    'Query',
    'pets',
    record,
  )({ self: null, parameters: { graphqlStore } });
  const dispose = vi.fn();
  const [pets, cleanup] = mergedSelectionSet(({ id }) => [
    id,
    () => dispose(id),
  ]);
  cleanup();
  const { write } = getOrCreateEntry(graphqlStore, query, 'pets', {});
  write([pet('1'), pet('2')]);
  await pets.promise;
  expect(dispose.mock.calls).toEqual([['2'], ['1']]);
});

test('a nullable link of the GraphQL store is an Option of the object', () => {
  const graphqlStore = createGraphQLStore();
  const read = (id: string) => {
    const { mergedSelectionSet } = readLink(
      'Query',
      'pet',
      option(record),
    )({ self: null, parameters: { graphqlStore, id } });
    const [found] = mergedSelectionSet((record) => [record, () => {}]);
    return readPromise(found);
  };
  const write = (id: string, link: unknown) =>
    getOrCreateEntry(graphqlStore, query, 'pet', { id }).write(link);
  write('3', pet('3'));
  write('99', null);

  expect(read('3')).toEqual({ kind: 'Option.Some', value: { id: '3' } });
  expect(read('99')).toEqual({ kind: 'Option.None', value: null });
});
