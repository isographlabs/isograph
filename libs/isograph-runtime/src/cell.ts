import type { ItemCleanupPair } from '@isograph/disposable-types';

/** A value that can change. */
export type ReadonlyCell<T> = {
  /**
   * Returns the current value in a pair with a cleanup that ends the
   * subscription. `onChange` receives each later value.
   */
  readonly subscribe: (onChange: (value: T) => void) => ItemCleanupPair<T>;
  /**
   * Returns the current value. The caller does not learn that the value
   * changed later.
   */
  readonly getUnsafe: () => T;
};

export type Cell<T> = ReadonlyCell<T> & {
  readonly set: (next: T) => void;
};

/** The value of the returned cell never changes. */
export function createConstantCell<T>(value: T): ReadonlyCell<T> {
  return {
    subscribe: () => [value, () => {}],
    getUnsafe: () => value,
  };
}
