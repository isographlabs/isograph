import { expect, test } from 'vitest';
import { batch, derived, source, subscribe } from '../src';

test('a rejected nested batch leaves the outer writes pending', () => {
  const count = source(0);
  const notifications: number[] = [];
  const unsubscribe = subscribe(count, () => notifications.push(count()));
  batch(() => {
    count.set(1);
    expect(() => batch(() => count.set(2))).toThrow();
    expect(() => count()).toThrow();
    expect(notifications).toEqual([]);
    count.set(3);
  });
  expect(count()).toBe(3);
  expect(notifications).toEqual([3]);
  unsubscribe();
});

test('source equality compares against earlier writes in the open batch', () => {
  const record = source({ id: 0, name: 'initial' }, (a, b) => a.id === b.id);
  const first = { id: 1, name: 'first' };
  batch(() => {
    record.set(first);
    record.set({ id: 1, name: 'second' });
  });
  expect(record()).toBe(first);
});

test('a computation tracks reads after a nested computation fails', () => {
  const available = source(false);
  const unitPrice = derived(() => {
    if (!available()) throw new Error('Price unavailable');
    return 10;
  });
  const fallbackPrice = source(2);
  const quantity = source(3);
  const total = derived(() => {
    let price: number;
    try {
      price = unitPrice();
    } catch {
      price = fallbackPrice();
    }
    return price * quantity();
  });
  const totals: number[] = [];
  const unsubscribe = subscribe(total, (value) => totals.push(value));
  expect(total()).toBe(6);
  fallbackPrice.set(4);
  available.set(true);
  quantity.set(2);
  expect(totals).toEqual([12, 30, 20]);
  unsubscribe();
});

test.each(['throw', 'reject'] as const)(
  'a listener can %s while other subscribers still receive the update',
  async (failureMode) => {
    const count = source(0);
    const expectedError = new Error('Listener failed');
    const deliveries: number[] = [];
    const unsubscribe = subscribe(count, (value) => deliveries.push(value));
    const reportedError = Promise.withResolvers<unknown>();
    const errors: unknown[] = [];
    const unsubscribeFailingListener = subscribe(
      count,
      () => {
        if (failureMode === 'reject') return Promise.reject(expectedError);
        throw expectedError;
      },
      (error) => {
        errors.push(error);
        reportedError.resolve(error);
      },
    );

    count.set(1);
    expect(deliveries).toEqual([1]);
    expect(errors).toEqual([]);
    await expect(reportedError.promise).resolves.toBe(expectedError);
    unsubscribeFailingListener();
    unsubscribe();
  },
);
