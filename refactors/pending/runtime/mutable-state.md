# Field getters and setters

Clicking Favorite on the nameplate adds a medal to the portrait. The favorite survives a reload. The − and + buttons on the portrait change the magnification. The × button resets it. Reopening the gallery resets the zoom.

## What does the app write?

The app calls `createLocalStorage()` once at startup. All pages share one browser listener. The app removes it on unmount.

```ts
// from demos/presidents/src/storage.ts
import { brand, createLocalStorage } from '@isograph/runtime';
import type { PresidentId } from './__isograph/types';

const [createStoredCell, disposeStorage] = createLocalStorage();
export { disposeStorage };

const favoritePrefix = 'presidents:favorite:';

export function favorite(id: PresidentId) {
  return createStoredCell(favoritePrefix + id, 'false');
}
```

```tsx
// from demos/presidents/src/application/App.tsx
  useEffect(() => disposeStorage, []);
```

The storage key contains a `PresidentId`. Marking Cleveland as a favorite during his second term also adds the medal to his first portrait.

```ts
// from demos/presidents/src/data-layer/fields.ts
export const isFavorite = iso(`
  field President.isFavorite
  "Both terms of the same president share one favorite."
`)(({ self }) => {
  log('constructing', `President(${self.name}).isFavorite`);
  return favorite(self.id);
});

export const zoomLevels = [1, 1.5, 2, 2.5, 3] as const;

export const zoom = iso(`
  field President.zoom
  "Reopening the portrait restores its original size."
`)(({ self }) => {
  log('constructing', `President(${self.name}).zoom`);
  return createCell<(typeof zoomLevels)[number]>(1);
});
```

`NameplateControls` and `Portrait` both select `isFavorite`. Only the large portrait has zoom controls. `ZoomablePortrait` and `ZoomControls` each select `zoom`.

```tsx
// from demos/presidents/src/application/components/NameplateControls.tsx
    const favorite = useCell(data.isFavorite) === 'true';
```

```tsx
// from demos/presidents/src/application/components/ZoomablePortrait.tsx
    const zoom = useCell(data.zoom);
```

The Favorite button calls `data.isFavorite.set(favorite ? 'false' : 'true')`. Reset zoom calls `data.zoom.set(1)`. Outside React, `data.zoom.get()` reads the current magnification.

## How do both components update?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes to a normalized record. In i2 the [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L237-L308) constructs each field once per record and passes the same cell to both readers. Each component subscribes independently. React reads the value again when the cell signals a change.

```ts
// from libs/isograph-react/src/useCell.ts
import type { ReadonlyCell } from '@isograph/runtime';
import { useSyncExternalStore } from 'react';

export function useCell<T>(cell: ReadonlyCell<T>): T {
  return useSyncExternalStore(cell.subscribe, cell.get);
}
```

<details>
<summary>How does the runtime keep zoom in memory?</summary>

The field owns the cell, which holds the current value and its subscribers. Reopening the gallery creates a new field.

```ts
// from libs/isograph-runtime/src/cell.ts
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
```

</details>

<details>
<summary>How does the runtime store a favorite?</summary>

`get()` reads directly from local storage. A missing key returns the initial string. The [browser sends storage events to other windows](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event), so `set()` also notifies readers in the writing window after a successful write. A direct call to `localStorage.setItem` skips that local notification.

Each notification starts with the current subscribers. A reader can unsubscribe and subscribe again during a callback without getting called twice for the same write.

```ts
// from libs/isograph-runtime/src/storage.ts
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
    createStoredCell,
    () => {
      window.removeEventListener('storage', onStorage);
      listeners.forEach((group) => group.clear());
      listeners.clear();
    },
  ] as const;
}
```

</details>
