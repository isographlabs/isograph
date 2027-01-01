import type { ReadonlyCell } from '@isograph/runtime';

/**
 * `getUnsafe` returns the same result until `cell` changes, as React requires.
 */
export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U> {
  let last: { readonly value: T; readonly mapped: U } | null = null;
  const map = (value: T) => {
    if (last == null || last.value !== value) {
      last = { value, mapped: f(value) };
    }
    return last.mapped;
  };
  return {
    getUnsafe: () => map(cell.getUnsafe()),
    subscribe: (onChange) => {
      const [current, cleanup] = cell.subscribe((next) => onChange(map(next)));
      return [map(current), cleanup];
    },
  };
}
