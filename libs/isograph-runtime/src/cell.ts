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

export type Cell<T> = ReadonlyCell<T> & { readonly set: (next: T) => void };

/** The value of the returned cell never changes. */
export function createConstantCell<T>(value: T): ReadonlyCell<T> {
  return {
    subscribe: () => [value, () => {}],
    getUnsafe: () => value,
  };
}

export function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<() => void>();

  return {
    getUnsafe: () => current,
    set(next) {
      if (Object.is(current, next)) return;
      current = next;
      [...listeners].forEach((notify) => notify());
    },
    subscribe(onChange) {
      // A listener can write to the cell during a notification. The listeners
      // after it receive the value of that write, and not an older one.
      const listener = () => {
        if (listeners.has(listener)) onChange(current);
      };
      listeners.add(listener);
      return [current, () => listeners.delete(listener)];
    },
  };
}
