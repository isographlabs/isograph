import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import {
  createGraphQLStore,
  option,
  readScalar,
  value,
} from '../src/__isograph/plugins/graphql/store';

test('a field of the GraphQL store is pending until a write, and a later write reaches its reader', async () => {
  const graphqlStore = createGraphQLStore();
  const count = readScalar(
    'count',
    value<number>,
  )({ parameters: { graphqlStore } });
  const pending = count.getUnsafe();
  expect(pending.result).toBeNull();

  const { write } = graphqlStore.cell('count', {});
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
      'count',
      value<number>,
    )({ parameters: { graphqlStore, until } }).getUnsafe();
  graphqlStore.cell('count', { until: 1801 }).write(2);
  graphqlStore.cell('count', { until: 1805 }).write(3);

  expect(readPromise(count(1801))).toBe(2);
  expect(readPromise(count(1805))).toBe(3);
});

test('a nullable field of the GraphQL store is the same Option at each read', () => {
  const graphqlStore = createGraphQLStore();
  graphqlStore.cell('nickname', {}).write(null);
  const { getUnsafe } = readScalar(
    'nickname',
    option(value<string>),
  )({ parameters: { graphqlStore } });

  const nickname = getUnsafe();
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
  expect(getUnsafe()).toBe(nickname);
});

test('a write of an equal list to the GraphQL store notifies nobody', () => {
  const { subscribe, write } = createGraphQLStore().cell('tags', {});
  write(['a']);
  const onChange = vi.fn();
  subscribe(onChange);
  write(['a']);
  expect(onChange).not.toHaveBeenCalled();
});
