import { brand } from '@isograph/runtime';
import { expect, test, vi } from 'vitest';
import type { PresidentId } from '../src/__isograph/types';
import { noCache } from '../src/data-layer/fetchCache';
import { presidents } from '../src/data-layer/fields';

// This module needs `window`.
vi.mock('../src/favorites', () => ({ favorite: () => null }));

test('Root.presidents keeps only the presidents with the given IDs', async ({
  onTestFinished,
}) => {
  vi.useFakeTimers();
  onTestFinished(() => {
    vi.useRealTimers();
  });
  const id = brand<PresidentId>(122);
  const [field] = presidents({
    data: null,
    parameters: { ids: [id], cache: noCache },
    self: null,
  });
  const [latest] = field.mergedSelectionSet((list) => [list, () => {}]);
  await vi.runAllTimersAsync();
  expect(latest.getUnsafe()).toMatchObject({
    kind: 'Async.Ready',
    value: { kind: 'Result.Ok', value: { presidents: [{ id }] } },
  });
});
