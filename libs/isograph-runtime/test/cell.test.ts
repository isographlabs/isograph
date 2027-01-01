import { expect, test, vi } from 'vitest';
import { collectCells, flatMapCell } from '../src/cell';
import { createCell, mapCell, type ReadonlyCell } from '../src/index';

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

const withNextChange = (source: ReadonlyCell<string>) =>
  mapCell(source, (name, nextChange) => ({ name, changed: nextChange() }));

test('the promise of `nextChange` resolves when the source gets another value', async () => {
  const source = createCell('Kiki');
  const mapped = withNextChange(source);
  const { changed } = mapped.getUnsafe();
  const onResolve = vi.fn();
  changed.then(onResolve);

  source.set('Kiki');
  await Promise.resolve();
  expect(onResolve).not.toHaveBeenCalled();

  source.set('Rezor');
  await changed;
  expect(mapped.getUnsafe().name).toBe('Rezor');
});

test('a source that changes and changes back gives a new promise', () => {
  const source = createCell('Kiki');
  const mapped = withNextChange(source);
  const { changed } = mapped.getUnsafe();
  source.set('Rezor');
  source.set('Kiki');
  expect(mapped.getUnsafe().changed).not.toBe(changed);
});

test('a subscriber of a mapped cell with `nextChange` receives the result that `getUnsafe` returns', () => {
  const source = createCell('Kiki');
  const mapped = withNextChange(source);
  const onChange = vi.fn();
  mapped.subscribe(onChange);
  source.set('Rezor');
  expect(onChange.mock.lastCall?.[0]).toBe(mapped.getUnsafe());
});
