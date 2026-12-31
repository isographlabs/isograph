import type { ItemCleanupPair } from '@isograph/disposable-types';

export type ReadonlyCell<T> = {
  /** `onChange` receives each later value. */
  readonly subscribe: (onChange: (value: T) => void) => ItemCleanupPair<T>;
  /** The caller does not learn that the value changed later. */
  readonly getUnsafe: () => T;
};

export type Cell<T> = ReadonlyCell<T> & {
  readonly set: (next: T) => void;
};

export function createConstantCell<T>(value: T): ReadonlyCell<T> {
  return {
    subscribe: () => [value, () => {}],
    getUnsafe: () => value,
  };
}
