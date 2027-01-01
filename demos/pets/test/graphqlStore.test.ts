import { expect, test, vi } from 'vitest';
import { outputOption } from '../src/__isograph/plugins/graphql/outputOption';
import { outputRecord } from '../src/__isograph/plugins/graphql/outputRecord';
import { outputValue } from '../src/__isograph/plugins/graphql/outputValue';
import { readField } from '../src/__isograph/plugins/graphql/readField';
import { readLinks } from '../src/__isograph/plugins/graphql/readLinks';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

const ok = (value: unknown) => ({
  kind: 'Async.Ready',
  value: { kind: 'Result.Ok', value },
});

const record = <R>(value: R) => [value, () => {}] as const;

test('a field of the GraphQL store is pending until a write, and each write reaches its reader', () => {
  const graphqlStore = createGraphQLStore();
  const [count] = readField(
    'Query',
    'count',
    outputValue<number>,
  )({ self: null, parameters: { graphqlStore } }).mergedSelectionSet(record);
  const onChange = vi.fn();
  expect(count.subscribe(onChange)[0]).toEqual({
    kind: 'Async.Pending',
    value: null,
  });

  const { write } = graphqlStore.cell('Query', null, 'count', {});
  write(1);
  write(2);
  expect(onChange.mock.calls).toEqual([[ok(1)], [ok(2)]]);
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const count = (until: number) => {
    const [cell] = readField(
      'Query',
      'count',
      outputValue<number>,
    )({
      self: null,
      parameters: { graphqlStore, until },
    }).mergedSelectionSet(record);
    return cell.getUnsafe();
  };
  graphqlStore.cell('Query', null, 'count', { until: 1801 }).write(2);
  graphqlStore.cell('Query', null, 'count', { until: 1805 }).write(3);

  expect(count(1801)).toEqual(ok(2));
  expect(count(1805)).toEqual(ok(3));
});

test('a field of the GraphQL store gives its reader the same object at each read', () => {
  const graphqlStore = createGraphQLStore();
  const { mergedSelectionSet, readerSelectionSet } = readField(
    'Pet',
    'name',
    outputValue<string>,
  )({ self: '3', parameters: { graphqlStore } });
  const [constructed] = mergedSelectionSet(record);
  const { getUnsafe } = readerSelectionSet(constructed, (name) => ({ name }));
  expect(getUnsafe()).toBe(getUnsafe());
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
  expect(ids.getUnsafe()).toEqual(ok(['3']));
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
  const find = (id: string) => {
    const [pet] = readField(
      'Query',
      'pet',
      outputOption(outputRecord),
    )({ self: null, parameters: { graphqlStore, id } }).mergedSelectionSet(
      record,
    );
    return pet.getUnsafe();
  };
  graphqlStore.cell('Query', null, 'pet', { id: '3' }).write('3');
  graphqlStore.cell('Query', null, 'pet', { id: '99' }).write(null);

  expect(find('3')).toEqual(ok({ kind: 'Option.Some', value: { id: '3' } }));
  expect(find('99')).toEqual(ok({ kind: 'Option.None', value: null }));
});

test('a reader that subscribes during a write to the GraphQL store is not notified of it', () => {
  const { subscribe, write } = createGraphQLStore().cell(
    'Query',
    null,
    'count',
    {},
  );
  const onChange = vi.fn();
  subscribe(() => subscribe(onChange));
  write(1);
  expect(onChange).not.toHaveBeenCalled();
});
