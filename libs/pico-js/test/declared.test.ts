import { afterEach, expect, expectTypeOf, test } from 'vitest';
import {
  createDerivedNode,
  createSourceNode,
  disposeAll,
  endWriteBatch,
  readDerivedOutsideComputation as get,
  releaseRetain,
  retainDerivedNode,
  startWriteBatch,
  writeSource,
} from '../src';

afterEach(disposeAll);

test('fixed reads preserve types, order, duplicates, and prior snapshots across disposal', () => {
  const a = createSourceNode(2);
  const b = createSourceNode('six');
  const history: Array<readonly [number, string, number]> = [];
  const node = createDerivedNode({ reads: [a, b, a] }, (values) => {
    expectTypeOf(values).toEqualTypeOf<readonly [number, string, number]>();
    history.push(values);
    return values[0] + values[1].length + values[2];
  });
  expect(get(node)).toBe(7);
  writeSource(a, 4);
  expect(get(node)).toBe(11);
  disposeAll();
  writeSource(b, 'x');
  expect(get(node)).toBe(9);
  expect(history).toEqual([
    [2, 'six', 2],
    [4, 'six', 4],
    [4, 'x', 4],
  ]);
});

test('a batch can switch an optional derived dependency and read its latest value', () => {
  const choose = createSourceNode(true);
  const left = createSourceNode(2);
  const right = createSourceNode(7);
  const twice = createDerivedNode({ reads: [right] }, ([x]) => 2 * x);
  let runs = 0;
  const chosen = createDerivedNode(
    { reads: [choose], mayRead: [left, twice] },
    ([useLeft], read) => {
      runs++;
      return useLeft ? read(left) : read(twice);
    },
  );
  const seen: number[] = [];
  const retain = retainDerivedNode(chosen, (value) => seen.push(value));
  writeSource(right, 9);
  expect(runs).toBe(1);
  startWriteBatch();
  writeSource(choose, false);
  writeSource(right, 10);
  endWriteBatch();
  expect(seen).toEqual([20]);
  writeSource(left, 3);
  expect(runs).toBe(2);
  releaseRetain(retain);
});

test('empty arrays compute once while retained', () => {
  const node = createDerivedNode({}, (values) => values.length);
  expect(get(node)).toBe(0);
  expect(get(node)).toBe(0);
});
