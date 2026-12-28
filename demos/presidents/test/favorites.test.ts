import { assert, expect, test, vi } from 'vitest';
import type { Option, President, Term } from '../src/__isograph/types';
import { fetchDisposable } from '../src/data-layer/fakeEndpoint';

test('a term holds its president, and a president holds both Cleveland terms', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  onTestFinished(() => {
    vi.useRealTimers();
  });

  const [request] = fetchDisposable<Option<Term>>('/terms/24');
  vi.runAllTimers();
  const term = (await request.promise).value;
  assert(term?.president.kind === 'PresidentRef.Record');
  const { id, terms } = term.president.value;
  expect(id).toBe('Grover Cleveland');
  expect(terms).toEqual([
    { kind: 'TermRef.Id', value: 22 },
    { kind: 'TermRef.Id', value: 24 },
  ]);

  const [favorites] = fetchDisposable<ReadonlyArray<President>>(
    `/presidents?id=${encodeURIComponent(id)}`,
  );
  vi.runAllTimers();
  const president = { kind: 'PresidentRef.Id', value: id };
  expect(await favorites.promise).toMatchObject([
    {
      id,
      terms: [
        { kind: 'TermRef.Record', value: { number: 22, president } },
        { kind: 'TermRef.Record', value: { number: 24, president } },
      ],
    },
  ]);
});
