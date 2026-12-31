import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import {
  createGraphQLStore,
  getOrCreateCell,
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

test('the GraphQL store has a cell by type, ID and field with its arguments', () => {
  const graphqlStore = createGraphQLStore();
  const name = getOrCreateCell(graphqlStore, pet('3'), 'name', {});
  const kiki = getOrCreateCell(graphqlStore, query, 'pet', {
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
    getOrCreateCell(graphqlStore, query, 'tags', { first });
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
  const name = getOrCreateCell(graphqlStore, link, 'name', {});
  expect(graphqlStore['Pet']?.['constructor']).toEqual({ name });
});

test('a field of the GraphQL store is pending until a write, and a later write reaches its reader', async () => {
  const graphqlStore = createGraphQLStore();
  const count = readScalar(
    'Query',
    'count',
    value<number>,
  )({ self: null, parameters: { graphqlStore } });
  const pending = count.getUnsafe();
  expect(pending.result).toBeNull();

  const { write } = getOrCreateCell(graphqlStore, query, 'count', {});
  write(1);
  expect(await pending.promise).toBe(1);

  let latest = null;
  count.subscribe(({ result }) => {
    latest = result;
  });
  write(2);
  expect(latest).toEqual({ kind: 'Ok', value: 2 });
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: number) =>
    readScalar(
      'Query',
      'count',
      value<number>,
    )({ self: null, parameters: { graphqlStore, until } }).getUnsafe();
  getOrCreateCell(graphqlStore, query, 'count', { until: 1801 }).write(2);
  getOrCreateCell(graphqlStore, query, 'count', { until: 1805 }).write(3);

  expect(readPromise(count(1801))).toBe(2);
  expect(readPromise(count(1805))).toBe(3);
});

test('a nullable field of the GraphQL store is the same Option at each read', () => {
  const graphqlStore = createGraphQLStore();
  const link = pet('3');
  getOrCreateCell(graphqlStore, link, 'nickname', {}).write(null);
  const { getUnsafe } = readScalar(
    'Pet',
    'nickname',
    option(value<string>),
  )({ self: '3', parameters: { graphqlStore } });

  const nickname = getUnsafe();
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
  expect(getUnsafe()).toBe(nickname);
});

test('a write of an equal list to the GraphQL store notifies nobody', () => {
  const { subscribe, write } = getOrCreateCell(
    createGraphQLStore(),
    query,
    'tags',
    {},
  );
  write(['a']);
  const onChange = vi.fn();
  subscribe(onChange);
  write(['a']);
  expect(onChange).not.toHaveBeenCalled();
});

test('a later list of the GraphQL store replaces the records of the previous one', () => {
  const graphqlStore = createGraphQLStore();
  const { write } = getOrCreateCell(graphqlStore, query, 'pets', {});
  write([pet('1'), pet('2')]);
  const { mergedSelectionSet, readerSelectionSet } = readLinks(
    'Query',
    'pets',
    record,
  )({ self: null, parameters: { graphqlStore } });
  const events: Array<string> = [];
  const [constructed, cleanup] = mergedSelectionSet(({ id }) => {
    events.push(`construct ${id}`);
    return [id, () => events.push(`dispose ${id}`)];
  });
  const ids = readerSelectionSet(constructed, (id) => id);

  write([pet('3')]);
  expect(readPromise(ids.getUnsafe())).toEqual(['3']);
  cleanup();
  write([pet('4')]);
  expect(events).toEqual([
    'construct 1',
    'construct 2',
    'construct 3',
    'dispose 2',
    'dispose 1',
    'dispose 3',
  ]);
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
    return readPromise(found.getUnsafe());
  };
  const write = (id: string, link: unknown) =>
    getOrCreateCell(graphqlStore, query, 'pet', { id }).write(link);
  write('3', pet('3'));
  write('99', null);

  expect(read('3')).toEqual({ kind: 'Option.Some', value: { id: '3' } });
  expect(read('99')).toEqual({ kind: 'Option.None', value: null });
});
