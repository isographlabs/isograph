import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, wrapPromise } from '@isograph/runtime';
import { act } from 'react-test-renderer';
import { assert, expect, test, vi } from 'vitest';
import { createRequests, useOneRequestInFlight } from '../src/index';
import { mountHook } from './mountHook';
import { nextChange } from './nextChange';

const upper = (
  letter: string,
  cleanup = () => {},
): ItemCleanupPair<PromiseWrapper<string>> => [
  wrapPromise(Promise.resolve(letter.toUpperCase())),
  cleanup,
];

test('each request adds its value after the earlier ones', async () => {
  const load = vi.fn((letter: string) => upper(letter));
  const [requests] = createRequests(load, 'a');
  expect(requests.get()).toMatchObject({ kind: 'Pending', values: [] });
  const loaded = await nextChange(requests);
  assert(loaded.kind === 'Loaded');

  loaded.fetchMore('b');
  expect(requests.get()).toMatchObject({ kind: 'Pending', values: ['A'] });
  loaded.fetchMore('ignored');
  expect(load.mock.calls).toEqual([['a'], ['b']]);

  expect(await nextChange(requests)).toMatchObject({
    kind: 'Loaded',
    values: ['A', 'B'],
  });
});

test('retry replaces the failed request and keeps the earlier values', async () => {
  const offline = new Error('offline');
  const disposeFailed = vi.fn();
  const load = vi
    .fn((letter: string) => upper(letter))
    .mockReturnValueOnce(upper('a'))
    .mockReturnValueOnce([wrapPromise(Promise.reject(offline)), disposeFailed]);
  const [requests, cleanup] = createRequests(load, 'a');
  const loaded = await nextChange(requests);
  assert(loaded.kind === 'Loaded');

  loaded.fetchMore('b');
  const failed = await nextChange(requests);
  assert(failed.kind === 'Failed');
  expect(failed.values).toEqual(['A']);
  expect(failed.error).toBe(offline);

  failed.retry();
  failed.retry();
  expect(load.mock.calls).toEqual([['a'], ['b'], ['b']]);
  expect(await nextChange(requests)).toMatchObject({
    kind: 'Loaded',
    values: ['A', 'B'],
  });
  cleanup();
  expect(disposeFailed).toHaveBeenCalledOnce();
});

test('the cleanup disposes every request, latest first', async () => {
  const disposed: string[] = [];
  const [requests, cleanup] = createRequests(
    (letter: string) => upper(letter, () => disposed.push(letter)),
    'a',
  );
  const loaded = await nextChange(requests);
  assert(loaded.kind === 'Loaded');
  loaded.fetchMore('b');

  cleanup();
  expect(disposed).toEqual(['b', 'a']);
});

test.each([
  ['succeeds', () => Promise.resolve('late')],
  ['fails', () => Promise.reject<string>(new Error('late'))],
])('a request that %s after the cleanup changes nothing', async (_, settle) => {
  const [requests, cleanup] = createRequests(
    (_args: null) => [wrapPromise(settle()), () => {}] as const,
    null,
  );
  const pending = requests.get();
  assert(pending.kind === 'Pending');

  cleanup();
  await Promise.allSettled([pending.latest.promise]);
  expect(requests.get()).toBe(pending);
});

test('useOneRequestInFlight returns each new state', async () => {
  const [requests] = createRequests((letter: string) => upper(letter), 'a');
  const { result } = await mountHook(() => useOneRequestInFlight(requests));
  const loaded = result();
  assert(loaded.kind === 'Loaded');
  expect(loaded.values).toEqual(['A']);

  await act(async () => loaded.fetchMore('b'));
  expect(result()).toMatchObject({ kind: 'Loaded', values: ['A', 'B'] });
});
