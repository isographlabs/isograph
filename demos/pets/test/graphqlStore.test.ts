import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ArgumentName } from '@isograph/runtime';
import type { DataId } from '@isograph/store';
import { expect, test, vi } from 'vitest';
import { cellOf, writeCell } from '../src/__isograph/plugins/graphql/cellOf';
import {
  graphqlField as age,
  Pet$age,
} from '../src/__isograph/plugins/graphql/entities/Pet/fields/age';
import {
  graphqlField as checkIns,
  Pet$checkIns,
} from '../src/__isograph/plugins/graphql/entities/Pet/fields/checkIns';
import {
  graphqlField as name,
  Pet$name,
} from '../src/__isograph/plugins/graphql/entities/Pet/fields/name';
import { graphqlField as nicknames } from '../src/__isograph/plugins/graphql/entities/Pet/fields/nicknames';
import { Pet$owners } from '../src/__isograph/plugins/graphql/entities/Pet/fields/owners';
import {
  graphqlField as pet,
  Root$pet,
} from '../src/__isograph/plugins/graphql/entities/Root/fields/pet';
import { createGraphQLStore } from '../src/__isograph/plugins/graphql/store';

const ok = (value: unknown) => ({
  kind: 'Async.Ready',
  value: { kind: 'Result.Ok', value },
});

const petId = '1' as DataId;
const idArgument = 'id' as ArgumentName;
const record = <R>(value: R): ItemCleanupPair<R> => [value, () => {}];

test('a field of the GraphQL store is pending until a write, and each write reaches its reader', () => {
  const graphqlStore = createGraphQLStore();
  const [petAge] = Pet$age({
    self: petId,
    parameters: { graphqlStore },
  }).mergedSelectionSet(record);
  const onChange = vi.fn();
  expect(petAge.subscribe(onChange)[0]).toEqual({
    kind: 'Async.Pending',
    value: expect.any(Promise),
  });

  const [cell] = cellOf(graphqlStore, age, petId, {});
  writeCell(cell, 1);
  writeCell(cell, 2);
  expect(onChange.mock.calls).toEqual([[ok(1)], [ok(2)]]);
});

test('the promise of a pending field of the GraphQL store resolves at the write', async () => {
  const graphqlStore = createGraphQLStore();
  const [petAge] = Pet$age({
    self: petId,
    parameters: { graphqlStore },
  }).mergedSelectionSet(record);
  const { value: promise } = petAge.getUnsafe();
  writeCell(cellOf(graphqlStore, age, petId, {})[0], 1);
  await promise;
  expect(petAge.getUnsafe()).toEqual(ok(1));
});

test('the cleanup of a pending field ends its subscriptions to the GraphQL store', () => {
  const graphqlStore = createGraphQLStore();
  const [petAge, cleanup] = Pet$age({
    self: petId,
    parameters: { graphqlStore },
  }).mergedSelectionSet(record);
  petAge.getUnsafe();
  cleanup();
  expect(graphqlStore.subscriptions.size).toBe(0);
});

test('the cleanup of a pending list of objects ends its subscriptions to the GraphQL store', () => {
  const graphqlStore = createGraphQLStore();
  const [, cleanup] = Pet$owners({
    self: petId,
    parameters: { graphqlStore },
  }).mergedSelectionSet(record);
  cleanup();
  expect(graphqlStore.subscriptions.size).toBe(0);
});

test('a field of the GraphQL store has one value for each set of arguments', () => {
  const graphqlStore = createGraphQLStore();
  const find = (id: string) => {
    const [cell] = Root$pet({
      self: null,
      parameters: { graphqlStore, [idArgument]: id },
    }).mergedSelectionSet(record);
    return cell.getUnsafe();
  };
  writeCell(cellOf(graphqlStore, pet, null, { [idArgument]: '2' })[0], '2');
  writeCell(cellOf(graphqlStore, pet, null, { [idArgument]: '3' })[0], '3');

  expect(find('2')).toEqual(ok({ kind: 'Option.Some', value: { id: '2' } }));
  expect(find('3')).toEqual(ok({ kind: 'Option.Some', value: { id: '3' } }));
});

test('a field of the GraphQL store gives its reader the same object at each read', () => {
  const graphqlStore = createGraphQLStore();
  writeCell(cellOf(graphqlStore, name, petId, {})[0], 'Makayla');
  const [petName] = Pet$name({
    self: petId,
    parameters: { graphqlStore },
  }).mergedSelectionSet(record);
  expect(petName.getUnsafe()).toBe(petName.getUnsafe());
});

test('a write of an equal list to the GraphQL store notifies nobody', () => {
  const [cell] = cellOf(createGraphQLStore(), nicknames, petId, {});
  writeCell(cell, ['a']);
  const onChange = vi.fn();
  cell.subscribe(onChange);
  writeCell(cell, ['a']);
  expect(onChange).not.toHaveBeenCalled();
});

test('a later list of the GraphQL store replaces the records of the previous one', () => {
  const graphqlStore = createGraphQLStore();
  const args = {
    ['limit' as ArgumentName]: { kind: 'Option.None', value: null },
    ['skip' as ArgumentName]: 0,
  };
  const [cell] = cellOf(graphqlStore, checkIns, petId, args);
  writeCell(cell, ['1', '2']);
  const { mergedSelectionSet, readerSelectionSet } = Pet$checkIns({
    self: petId,
    parameters: { graphqlStore, ...args },
  });
  const events: Array<string> = [];
  const [constructed, cleanup] = mergedSelectionSet(({ id }) => {
    events.push(`construct ${id}`);
    return [id, () => events.push(`dispose ${id}`)];
  });
  const ids = readerSelectionSet(constructed, (id) => id);

  writeCell(cell, ['3']);
  expect(ids.getUnsafe()).toEqual(ok(['3']));
  cleanup();
  writeCell(cell, ['4']);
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
    const [pet] = Root$pet({
      self: null,
      parameters: { graphqlStore, [idArgument]: id },
    }).mergedSelectionSet(record);
    return pet.getUnsafe();
  };
  writeCell(cellOf(graphqlStore, pet, null, { [idArgument]: '3' })[0], '3');
  writeCell(cellOf(graphqlStore, pet, null, { [idArgument]: '99' })[0], null);

  expect(find('3')).toEqual(ok({ kind: 'Option.Some', value: { id: '3' } }));
  expect(find('99')).toEqual(ok({ kind: 'Option.None', value: null }));
});

test('a reader that subscribes during a write to the GraphQL store is not notified of it', () => {
  const [cell] = cellOf(createGraphQLStore(), age, petId, {});
  const onChange = vi.fn();
  cell.subscribe(() => cell.subscribe(onChange));
  writeCell(cell, 1);
  expect(onChange).not.toHaveBeenCalled();
});
