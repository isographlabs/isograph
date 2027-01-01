import type { ReadonlyCell } from '@isograph/runtime';
import {
  onNextChangeToRecord,
  type DataId,
  type LinkedParentRecordKey,
  type StoreLink,
  type TypeName,
} from '@isograph/store';
import { expect, test, vi } from 'vitest';
import {
  graphQLRecord,
  type createGraphQLStore,
} from '../src/__isograph/plugins/graphql/store';
import { fixtures, loadFn } from './fixture';

const fixture = 'graphql-several-pages';
const pet = graphQLRecord('Pet' as TypeName, '1' as DataId);
const rootKey = 'root' as LinkedParentRecordKey;
const pending = { kind: 'Async.Pending', value: expect.any(Promise) };
const ok = (value: unknown) => ({
  kind: 'Async.Ready',
  value: { kind: 'Result.Ok', value },
});

async function openStore() {
  const adapter: { readonly createGraphQLStore: typeof createGraphQLStore } =
    await import(`${fixtures}${fixture}/__isograph/plugins/graphql/store`);
  const graphqlStore = adapter.createGraphQLStore();
  const home = await loadFn(fixture, 'fn() => HomePage');
  const record = (link: StoreLink) =>
    graphqlStore.store.data[link.__typename]?.[link.__link];
  const open = (response: Promise<unknown>) => {
    const [page, dispose] = home({
      graphqlStore,
      graphqlFetch: () => response,
    });
    const request = [...graphqlStore.retention.retainedQueries].at(-1)!;
    const { pets } = page as { readonly pets: ReadonlyCell<unknown> };
    return { pets, dispose, request, record: () => record(request.root) };
  };
  return { graphqlStore, open, record };
}

function nextValue<T>(cell: ReadonlyCell<T>): Promise<T> {
  return new Promise((resolve) => {
    const [, unsubscribe] = cell.subscribe((value) => {
      unsubscribe();
      resolve(value);
    });
  });
}

test('an identical call after a failed request gets a fresh pending record', async () => {
  const { graphqlStore, open } = await openStore();
  const response = Promise.withResolvers<unknown>();
  const first = open(response.promise);
  const changed = onNextChangeToRecord(graphqlStore, first.request.root);
  response.reject(new Error('No network.'));
  await changed;
  expect(first.record()).toMatchObject({ state: 'Failure' });
  expect(first.pets.getUnsafe()).toEqual(pending);
  expect(first.request.root.__typename).toBe('$Request');
  const second = open(Promise.resolve({ data: { pets: [] } }));
  expect(second.request.root).not.toEqual(first.request.root);
  expect(second.record()).toMatchObject({ state: 'Pending' });
  expect(await nextValue(second.pets)).toEqual(ok([]));
  expect(first.record()).toMatchObject({ state: 'Failure' });
  expect(second.record()).toMatchObject({ state: 'Success' });
  first.dispose();
  second.dispose();
});

test('evicting one of two failed requests leaves the missing field pending', async () => {
  const { graphqlStore, open } = await openStore();
  const firstResponse = Promise.withResolvers<unknown>();
  const secondResponse = Promise.withResolvers<unknown>();
  const first = open(firstResponse.promise);
  const second = open(secondResponse.promise);
  const onChange = vi.fn();
  const [, unsubscribe] = second.pets.subscribe(onChange);
  const changed = Promise.all([
    onNextChangeToRecord(graphqlStore, first.request.root),
    onNextChangeToRecord(graphqlStore, second.request.root),
  ]);
  firstResponse.reject(new Error('No network.'));
  secondResponse.reject(new Error('No network.'));
  await changed;
  expect(first.record()).toMatchObject({ state: 'Failure' });
  expect(second.record()).toMatchObject({ state: 'Failure' });
  expect(second.pets.getUnsafe()).toEqual(pending);
  first.dispose();
  expect(first.record()).toMatchObject({ state: 'Failure' });
  expect(second.pets.getUnsafe()).toEqual(pending);
  const never = new Promise<unknown>(() => {});
  for (let index = 0; index < graphqlStore.retention.gcBufferSize; index++) {
    open(never).dispose();
  }
  expect(first.record()).toBeUndefined();
  expect(second.record()).toMatchObject({ state: 'Failure' });
  expect(second.pets.getUnsafe()).toEqual(pending);
  expect(onChange).not.toHaveBeenCalled();
  unsubscribe();
  second.dispose();
});

test('cleanup blocks a late write while the buffered request and the live request share a data root', async () => {
  const { graphqlStore, open, record } = await openStore();
  const closed = open(
    Promise.resolve({ data: { pets: [{ id: '2', name: 'Mimi' }] } }),
  );
  const live = open(
    Promise.resolve({ data: { pets: [{ id: '1', name: 'Makayla' }] } }),
  );
  const dataRoot = closed.record()?.[rootKey] as StoreLink;
  expect(closed.request.root).not.toEqual(live.request.root);
  expect(live.record()).toMatchObject({ state: 'Pending', root: dataRoot });
  closed.dispose();
  expect(graphqlStore.retention.gcBuffer).toContain(closed.request);
  await nextValue(live.pets);
  expect(closed.record()).toMatchObject({ state: 'Pending' });
  expect(live.record()).toMatchObject({ state: 'Success' });
  expect(record(graphQLRecord(pet.__typename, '2' as DataId))).toBeUndefined();
  expect(record(dataRoot)).toMatchObject({ pets: [pet] });
  expect(record(pet)).toMatchObject({ name: 'Makayla' });

  const other = await loadFn(fixture, 'fn(id: String) => PetPage(id)');
  const never = new Promise<unknown>(() => {});
  function evictBufferedRequest() {
    for (let index = 0; index < graphqlStore.retention.gcBufferSize; index++) {
      const [, dispose] = other(
        { graphqlStore, graphqlFetch: () => never },
        '2',
      );
      dispose();
    }
  }
  evictBufferedRequest();
  expect(closed.record()).toBeUndefined();
  expect(live.record()).toMatchObject({ state: 'Success', root: dataRoot });
  expect(record(pet)).toMatchObject({ name: 'Makayla' });
  live.dispose();
  expect(live.record()).toMatchObject({ state: 'Success' });
  evictBufferedRequest();
  expect(live.record()).toBeUndefined();
  expect(record(pet)).toBeUndefined();
});

test('a pending reader on one page receives a missing field from another response', async () => {
  const { open } = await openStore();
  const first = open(Promise.resolve({ data: { pets: [{ id: '1' }] } }));
  type PetRow = { readonly PetCard: { readonly name: ReadonlyCell<unknown> } };
  const list = (await nextValue(first.pets)) as {
    readonly value: { readonly value: ReadonlyArray<PetRow> };
  };
  const name = list.value.value[0]!.PetCard.name;
  expect(name.getUnsafe()).toEqual(pending);
  const changed = nextValue(name);
  const second = open(
    Promise.resolve({ data: { pets: [{ id: '1', name: 'Makayla' }] } }),
  );
  expect(await changed).toEqual(ok('Makayla'));
  first.dispose();
  second.dispose();
});
