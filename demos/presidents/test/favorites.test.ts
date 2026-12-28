import { brand } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import type { PresidentId } from '../src/__isograph/types';
import { presidents } from '../src/data-layer/fields';

// This module needs `window`.
vi.mock('../src/storage', () => ({ favorite: () => null }));

test('Root.presidents keeps only the presidents with the given IDs', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const id = brand<PresidentId>('Grover Cleveland');
  const [field] = presidents({
    data: null,
    parameters: [[id]],
    self: null,
  });
  const [kept] = field.mergedSelectionSet((president) => [
    president.id,
    () => {},
  ]);
  vi.runAllTimers();
  expect(await kept.promise).toEqual([id]);
});
