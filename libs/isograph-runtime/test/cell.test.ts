import { expect, test, vi } from 'vitest';
import { createCell, mapCell } from '../src/index';

test('a subscriber of a cell receives the next value', () => {
  const cell = createCell(1);
  const onChange = vi.fn();
  cell.subscribe(onChange);
  cell.set(2);
  expect(onChange.mock.calls).toEqual([[2]]);
});

test('a subscriber of a mapped cell receives the mapped next value', () => {
  const source = createCell(1);
  const onChange = vi.fn();
  mapCell(source, (value) => value * 2).subscribe(onChange);
  source.set(2);
  expect(onChange.mock.calls).toEqual([[4]]);
});
