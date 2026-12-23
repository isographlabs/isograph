import { assert, expect, test, vi } from 'vitest';
import {
  fetchDisposable,
  fetchPresidents,
} from '../src/data-layer/fakeEndpoint';

test('both Cleveland terms share one favorite under term 22', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  onTestFinished(() => {
    vi.useRealTimers();
  });

  const [first] = fetchDisposable('/presidents/22');
  const [second] = fetchDisposable('/presidents/24');
  vi.runAllTimers();
  const term22 = await first.promise;
  const term24 = await second.promise;
  assert(term22?.number === 22 && term24?.number === 24);
  expect(term22.id).toBe('Grover Cleveland');
  expect(term24.id).toBe(term22.id);

  const [favorites] = fetchPresidents([term22.id, term24.id]);
  vi.runAllTimers();
  expect(await favorites.promise).toEqual([term22]);
});
