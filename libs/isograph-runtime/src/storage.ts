import type { Value } from './value';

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

  function createStoredValue(key: string, initial: string): Value<string> {
    const get = () => localStorage.getItem(key) ?? initial;
    return {
      get,
      set(next) {
        if (get() === next) return;
        localStorage.setItem(key, next);
        // The writing window gets no storage event. Notify its readers only
        // after setItem succeeds. A failed write leaves storage unchanged.
        notify(key);
      },
      subscribe(read) {
        const group = listeners.get(key) ?? new Set<() => void>();
        listeners.set(key, group);
        const listener = () => {
          if (group.has(listener)) read();
        };
        group.add(listener);
        return () => {
          if (group.delete(listener) && group.size === 0) listeners.delete(key);
        };
      },
    };
  }

  window.addEventListener('storage', onStorage);
  return [
    createStoredValue,
    () => {
      window.removeEventListener('storage', onStorage);
      listeners.forEach((group) => group.clear());
      listeners.clear();
    },
  ] as const;
}
