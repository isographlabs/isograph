import type { Cell } from '@isograph/runtime';

export function createWritableCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<(value: T) => void>();
  return {
    getUnsafe: () => current,
    set: (next) => {
      current = next;
      for (const onChange of [...listeners]) {
        if (listeners.has(onChange)) {
          onChange(next);
        }
      }
    },
    subscribe: (onChange) => {
      listeners.add(onChange);
      return [current, () => listeners.delete(onChange)];
    },
  };
}
