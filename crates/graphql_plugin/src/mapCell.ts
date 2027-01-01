import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';

/**
 * `getUnsafe` returns the same result until `cell` changes, as React requires.
 */
export function mapCell<T, U>(
  cell: ReadonlyCell<PromiseWrapper<T>>,
  f: (value: T) => U,
): ReadonlyCell<PromiseWrapper<U>> {
  let last: readonly [PromiseWrapper<T>, PromiseWrapper<U>] | null = null;
  const map = (wrapper: PromiseWrapper<T>) => {
    if (last?.[0] !== wrapper) {
      last = [wrapper, mapPromiseWrapper(wrapper, f)];
    }
    return last[1];
  };
  return {
    getUnsafe: () => map(cell.getUnsafe()),
    subscribe: (onChange) => {
      const [current, cleanup] = cell.subscribe((next) => onChange(map(next)));
      return [map(current), cleanup];
    },
  };
}
