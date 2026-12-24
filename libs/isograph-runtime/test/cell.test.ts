import { expect, test } from 'vitest';
import { createCell } from '../src/index';

test('subscribing returns the current value', () => {
  const cell = createCell(1);
  cell.set(2);
  const [value] = cell.subscribe(() => {});
  expect(value).toBe(2);
});

test('each cell notifies its own subscribers until they unsubscribe', () => {
  const cell = createCell(1);
  const other = createCell(1);
  const first: number[] = [];
  const second: number[] = [];
  const [, unsubscribe] = cell.subscribe((value) => first.push(value));
  cell.subscribe((value) => second.push(value));

  cell.set(2);
  expect(other.getUnsafe()).toBe(1);
  cell.set(2);
  unsubscribe();
  cell.set(1);

  expect(first).toEqual([2]);
  expect(second).toEqual([2, 1]);
});

test('snapshot changes follow Object.is for NaN and signed zero', () => {
  const cell = createCell(NaN);
  const changes: number[] = [];
  cell.subscribe((value) => changes.push(value));

  cell.set(NaN);
  cell.set(0);
  cell.set(-0);

  expect(changes).toEqual([0, -0]);
});

test('resubscribing during a write waits for the next write', () => {
  const cell = createCell(1);
  let calls = 0;
  function read() {
    if (++calls === 1) {
      unsubscribe();
      cell.subscribe(read);
    }
  }
  const [, unsubscribe] = cell.subscribe(read);
  cell.set(2);
  expect(calls).toBe(1);
  cell.set(3);
  expect(calls).toBe(2);
});

test('unsubscribing a pending reader skips it during the current write', () => {
  const cell = createCell(1);
  const reads: number[] = [];
  cell.subscribe(() => unsubscribe());
  const [, unsubscribe] = cell.subscribe((value) => reads.push(value));
  cell.set(2);
  expect(reads).toEqual([]);
});

test('a reader never receives an older value after a newer one', () => {
  const cell = createCell(1);
  const reads: number[] = [];
  cell.subscribe(() => cell.set(3));
  cell.subscribe((value) => reads.push(value));
  cell.set(2);
  expect(reads).toEqual([3, 3]);
});

test('subscribing the same callback twice creates independent subscriptions', () => {
  const cell = createCell(1);
  const reads: number[] = [];
  const read = (value: number) => reads.push(value);
  const [, unsubscribe] = cell.subscribe(read);
  cell.subscribe(read);
  cell.set(2);
  unsubscribe();
  cell.set(3);
  expect(reads).toEqual([2, 2, 3]);
});
