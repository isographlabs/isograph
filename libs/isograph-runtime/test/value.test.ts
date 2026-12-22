import { expect, test } from 'vitest';
import { createValue } from '../src/index';

test('each value notifies its own subscribers until they unsubscribe', () => {
  const value = createValue(1);
  const other = createValue(1);
  const first: number[] = [];
  const second: number[] = [];
  const unsubscribe = value.subscribe(() => first.push(value.get()));
  value.subscribe(() => second.push(value.get()));

  value.set(2);
  expect(other.get()).toBe(1);
  value.set(2);
  unsubscribe();
  value.set(1);

  expect(first).toEqual([2]);
  expect(second).toEqual([2, 1]);
});

test('snapshot changes follow Object.is for NaN and signed zero', () => {
  const value = createValue(NaN);
  const changes: number[] = [];
  value.subscribe(() => changes.push(value.get()));

  value.set(NaN);
  value.set(0);
  value.set(-0);

  expect(changes).toEqual([0, -0]);
});

test('resubscribing during a write waits for the next write', () => {
  const value = createValue(1);
  let calls = 0;
  function read() {
    if (++calls === 1) {
      unsubscribe();
      value.subscribe(read);
    }
  }
  const unsubscribe = value.subscribe(read);
  value.set(2);
  expect(calls).toBe(1);
  value.set(3);
  expect(calls).toBe(2);
});

test('unsubscribing a pending reader skips it during the current write', () => {
  const value = createValue(1);
  const reads: number[] = [];
  value.subscribe(() => unsubscribe());
  const unsubscribe = value.subscribe(() => reads.push(value.get()));
  value.set(2);
  expect(reads).toEqual([]);
});

test('subscribing the same callback twice creates independent subscriptions', () => {
  const value = createValue(1);
  const reads: number[] = [];
  const read = () => reads.push(value.get());
  const unsubscribe = value.subscribe(read);
  value.subscribe(read);
  value.set(2);
  unsubscribe();
  value.set(3);
  expect(reads).toEqual([2, 2, 3]);
});
