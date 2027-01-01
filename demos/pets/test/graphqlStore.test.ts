import { readPromise } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import { outputOption } from '../src/__isograph/plugins/graphql/outputOption';
import { outputRecord } from '../src/__isograph/plugins/graphql/outputRecord';
import { outputValue } from '../src/__isograph/plugins/graphql/outputValue';
import { readLink } from '../src/__isograph/plugins/graphql/readLink';
import { readLinks } from '../src/__isograph/plugins/graphql/readLinks';
import { readScalar } from '../src/__isograph/plugins/graphql/readScalar';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

test('a field of the GraphQL store is pending until a write, and a later write reaches its reader', async () => {
  const graphqlStore = createGraphQLStore();
  const count = readScalar(
    'Query',
    'count',
    outputValue<number>,
  )({ self: null, parameters: { graphqlStore } });
  const pending = count.getUnsafe();
  expect(pending.result).toBeNull();

  const { write } = graphqlStore.cell('Query', null, 'count', {});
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
      outputValue<number>,
    )({ self: null, parameters: { graphqlStore, until } }).getUnsafe();
  graphqlStore.cell('Query', null, 'count', { until: 1801 }).write(2);
  graphqlStore.cell('Query', null, 'count', { until: 1805 }).write(3);

  expect(readPromise(count(1801))).toBe(2);
  expect(readPromise(count(1805))).toBe(3);
});

test('a nullable field of the GraphQL store is the same Option at each read', () => {
  const graphqlStore = createGraphQLStore();
  graphqlStore.cell('Pet', '3', 'nickname', {}).write(null);
  const { getUnsafe } = readScalar(
    'Pet',
    'nickname',
    outputOption(outputValue<string>),
  )({ self: '3', parameters: { graphqlStore } });

  const nickname = getUnsafe();
  expect(readPromise(nickname)).toEqual({ kind: 'Option.None', value: null });
  expect(getUnsafe()).toBe(nickname);
});

test('a write of an equal list to the GraphQL store notifies nobody', () => {
  const { subscribe, write } = createGraphQLStore().cell(
    'Query',
    null,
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
  const { write } = graphqlStore.cell('Query', null, 'pets', {});
  write(['1', '2']);
  const { mergedSelectionSet, readerSelectionSet } = readLinks(
    'Query',
    'pets',
    outputRecord,
  )({ self: null, parameters: { graphqlStore } });
  const events: Array<string> = [];
  const [constructed, cleanup] = mergedSelectionSet(({ id }) => {
    events.push(`construct ${id}`);
    return [id, () => events.push(`dispose ${id}`)];
  });
  const ids = readerSelectionSet(constructed, (id) => id);

  write(['3']);
  expect(readPromise(ids.getUnsafe())).toEqual(['3']);
  cleanup();
  write(['4']);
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
      outputOption(outputRecord),
    )({ self: null, parameters: { graphqlStore, id } });
    const [found] = mergedSelectionSet((record) => [record, () => {}]);
    return readPromise(found.getUnsafe());
  };
  graphqlStore.cell('Query', null, 'pet', { id: '3' }).write('3');
  graphqlStore.cell('Query', null, 'pet', { id: '99' }).write(null);

  expect(read('3')).toEqual({ kind: 'Option.Some', value: { id: '3' } });
  expect(read('99')).toEqual({ kind: 'Option.None', value: null });
});
