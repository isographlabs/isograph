# Field getters and setters

## What does the user write?

A component selects `Photo.review`, reads `useValue(review)` during render and calls `review.set('keep')` on click. Outside React, `review.get()` reads the decision.

```ts
// from src/review.ts
import { iso } from './__isograph/iso';
import { createLocalStorage } from './storage';

export const storage = iso(`field Album.storage @disposable`)(createLocalStorage);

export const review = iso(`field Photo.review`)(
  ({ self }) => self.storage.storedValue(`review:${self.row.id}`, 'unreviewed'),
);
```

## What does Isograph do?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes to a normalized record. In i2 the [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L208-L316) constructs `Photo.review` once per photo record and passes the result to both readers. When the source signals a change, React reads the value again without rerunning the field.

## What needs to be implemented?

The core package defines `Value<T>`. Until the value changes, repeated calls to `get()` must return [the same value under `Object.is`](https://react.dev/reference/react/useSyncExternalStore). An object update replaces the object.

```ts
// from src/value.ts
export type Value<T> = {
  readonly get: () => T;
  readonly set: (next: T) => void;
  readonly subscribe: (notify: () => void) => () => void;
};
```

The React package needs one hook. React unsubscribes when the component unmounts or switches to another value.

```ts
// from src/useValue.ts
import { useSyncExternalStore } from 'react';
import type { Value } from './value';

export function useValue<T>(value: Value<T>): T {
  return useSyncExternalStore(value.subscribe, value.get);
}
```

With [Pico](../../../libs/pico-js/docs/contracts.md#L40-L49), a component could subscribe to `decision === 'keep'`. Changing `'unreviewed'` to `'reject'` leaves that result `false`, so Pico can skip the callback. The source still has to report changes to Pico.

## How does the app implement a persistent value?

`createLocalStorage()` returns a storage adapter and a cleanup function. The app creates one adapter per entrypoint and passes it to each record that needs storage. The adapter owns one browser listener and a set of callbacks per key.

`storedValue(key, initial)` reads the string from local storage on each `get()`. A missing key returns `initial` without writing it. Structured data can be parsed after the read. Parsing an object on every `get()` would break React’s snapshot identity check.

The [browser excludes the window that wrote the value](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event). After a successful write, `set` calls `notify(key)` in that window. In other windows, the browser’s `storage` event calls the same function. Both tell readers to call `get()` again. A direct `localStorage.setItem` outside this API skips the local notification.

```ts
// from src/storage.ts
import type { Value } from './value';

export function createLocalStorage() {
  const listeners = new Map<string, Set<() => void>>();

  function notify(key: string) {
    listeners.get(key)?.forEach(read => read());
  }

  function onStorage(event: StorageEvent) {
    if (event.storageArea !== localStorage) return;
    if (event.key === null) listeners.forEach((_, key) => notify(key));
    else notify(event.key);
  }

  function storedValue(key: string, initial: string): Value<string> {
    const get = () => localStorage.getItem(key) ?? initial;
    return {
      get,
      set(next) {
        if (get() === next) return;
        // setItem can throw. A failed write must leave subscribers alone.
        localStorage.setItem(key, next);
        // The browser sends storage events only to other windows, so
        // subscribers in this window need a direct notification.
        notify(key);
      },
      subscribe(read) {
        const group = listeners.get(key) ?? new Set<() => void>();
        listeners.set(key, group);
        group.add(read);
        return () => {
          group.delete(read);
          if (group.size === 0) listeners.delete(key);
        };
      },
    };
  }

  window.addEventListener('storage', onStorage);
  return [{ storedValue }, () => {
    window.removeEventListener('storage', onStorage);
    listeners.clear();
  }] as const;
}
```
