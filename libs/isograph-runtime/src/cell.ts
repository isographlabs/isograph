export type Cell<T> = {
  readonly get: () => T;
  readonly set: (next: T) => void;
  readonly subscribe: (notify: () => void) => () => void;
};

export type ReadonlyCell<T> = Pick<Cell<T>, 'get' | 'subscribe'>;

export function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<() => void>();

  return {
    get: () => current,
    set(next) {
      if (Object.is(current, next)) return;
      current = next;
      [...listeners].forEach((notify) => notify());
    },
    subscribe(notify) {
      const listener = () => {
        if (listeners.has(listener)) notify();
      };
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
