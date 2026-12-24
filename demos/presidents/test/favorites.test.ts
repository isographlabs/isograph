import { assert, expect, test, vi } from 'vitest';
import type { Option, Term } from '../src/__isograph/types';
import { fetchDisposable } from '../src/data-layer/fakeEndpoint';

test('both Cleveland terms share one favorite under term 22', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  onTestFinished(() => {
    vi.useRealTimers();
  });

  const [first] = fetchDisposable<Option<Term>>('/terms/22');
  const [second] = fetchDisposable<Option<Term>>('/terms/24');
  vi.runAllTimers();
  const term22 = (await first.promise).value;
  const term24 = (await second.promise).value;
  assert(term22?.number === 22 && term24?.number === 24);
  expect(term22.president.id).toBe('Grover Cleveland');
  expect(term24.president.id).toBe(term22.president.id);

  const [favorites] = fetchDisposable<ReadonlyArray<Term>>(
    `/terms?id=${encodeURIComponent(term22.president.id)}`,
  );
  vi.runAllTimers();
  expect(await favorites.promise).toEqual([term22]);
});
