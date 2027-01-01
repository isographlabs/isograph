import { expect, test, vi } from 'vitest';
import { collectCells, flatMapCell } from '../src/cell';
import { createCell, createCellWithPromise, mapCell } from '../src/index';

test('a subscriber of a cell receives the next value', () => {
  const cell = createCell(1);
  const onChange = vi.fn();
  cell.subscribe(onChange);
  cell.set(2);
  expect(onChange.mock.calls).toEqual([[2]]);
});

test('each listener gets the current value last if a listener calls set', () => {
  const cell = createCell(1);
  const onChange = vi.fn();
  cell.subscribe((value) => {
    if (value === 2) {
      cell.set(3);
    }
  });
  cell.subscribe(onChange);
  cell.set(2);
  expect(onChange).toHaveBeenLastCalledWith(3);
});

test('the promise of each value of a cell resolves at the next set', async () => {
  const cell = createCellWithPromise((changed) => changed);
  const first = vi.fn();
  const second = vi.fn();
  Promise.resolve(cell.getUnsafe()).then(first);
  await Promise.resolve();
  expect(first).not.toHaveBeenCalled();

  cell.set((changed) => changed);
  Promise.resolve(cell.getUnsafe()).then(second);
  await Promise.resolve();
  expect(first).toHaveBeenCalledOnce();
  expect(second).not.toHaveBeenCalled();
});

test('a subscriber of a mapped cell receives the mapped next value', () => {
  const source = createCell(1);
  const onChange = vi.fn();
  mapCell(source, (value) => value * 2).subscribe(onChange);
  source.set(2);
  expect(onChange.mock.calls).toEqual([[4]]);
});

test('flatMapCell ends the subscription to the previous inner cell', () => {
  const first = createCell('Mimi');
  const second = createCell('Henry');
  const outer = createCell(first);
  const onChange = vi.fn();
  flatMapCell(outer, (inner) => inner).subscribe(onChange);
  outer.set(second);
  first.set('Kiki');
  expect(onChange.mock.calls).toEqual([['Henry']]);
});

test('flatMapCell keeps its subscription if the inner cell stays the same', () => {
  const inner = createCell('Mimi');
  const outer = createCell(1);
  const onChange = vi.fn();
  flatMapCell(outer, () => inner).subscribe(onChange);
  outer.set(2);
  inner.set('Henry');
  expect(onChange.mock.calls).toEqual([['Mimi'], ['Henry']]);
});

test('collectCells returns the same array until a cell changes', () => {
  const name = createCell('Mimi');
  const names = collectCells([name]);
  const before = names.getUnsafe();
  expect(names.getUnsafe()).toBe(before);
  name.set('Henry');
  expect(names.getUnsafe()).toEqual(['Henry']);
});
