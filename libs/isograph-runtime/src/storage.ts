import type { Cell } from './cell';

export function createLocalStorage() {
  const listeners = new Map<string, Set<() => void>>();

  function notify(key: string | null) {
    const pending =
      key == null
        ? [...listeners.values()].flatMap((group) => [...group])
        : [...(listeners.get(key) ?? [])];
    pending.forEach((read) => read());
  }

  function onStorage(event: StorageEvent) {
    if (event.storageArea === localStorage) notify(event.key);
  }

  function createStoredCell(key: string, initial: string): Cell<string> {
    const getUnsafe = () => localStorage.getItem(key) ?? initial;
    return {
      getUnsafe,
      set(next) {
        localStorage.setItem(key, next);
        // The writing window gets no storage event. Notify its readers only
        // after setItem succeeds. A failed write leaves storage unchanged.
        notify(key);
      },
      subscribe(onChange) {
        if (listeners.size === 0) {
          window.addEventListener('storage', onStorage);
        }
        const group = listeners.get(key) ?? new Set<() => void>();
        listeners.set(key, group);
        const listener = () => {
          if (group.has(listener)) onChange(getUnsafe());
        };
        group.add(listener);
        return [
          getUnsafe(),
          () => {
            if (group.delete(listener) && group.size === 0) {
              listeners.delete(key);
              if (listeners.size === 0) {
                window.removeEventListener('storage', onStorage);
              }
            }
          },
        ];
      },
    };
  }

  return createStoredCell;
}
