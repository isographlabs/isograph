# Field getters and setters

## What does the user write?

A component selects `Photo.review`, reads `useValue(review)` during render and calls `review.set('keep')` on click. Outside React, `review.get()` reads the decision.

```ts
// from src/review.ts
import { iso } from './__isograph/iso';

export const review = iso(`field Photo.review`)(
  ({ self }) => self.storage.createReview(self.row.id),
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

Once Isograph uses [Pico](../../../libs/pico-js/docs/contracts.md#L40-L49), a component can subscribe to a derived value such as `decision === 'keep'`. Changing `'unreviewed'` to `'reject'` leaves that result `false`, so Pico skips the callback. Pico compares derived results with `===`, so a computation that returns an equivalent object should reuse the previous object. The setter still skips equal writes because `writeSource` invalidates direct readers unconditionally.

## How does the app implement a persistent value?

Local storage owns the decision. `get()` reads it directly. One disposable `Album.storage` owns the browser listener and the callbacks for each photo ID.

The [browser excludes the window that wrote the value](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event). After a successful write, `set` calls `notify(key)` in that window. In other windows, the browser’s `storage` event calls the same function. Both tell readers to call `get()` again. A direct `localStorage.setItem` outside this API skips the local notification.

```ts
// from src/storage.ts
import { iso } from './__isograph/iso';
import type { Value } from './value';

type Decision = 'unreviewed' | 'keep' | 'reject';

export const storage = iso(`field Album.storage @disposable`)(() => {
  const listeners = new Map<string, Set<() => void>>();

  function notify(key: string) {
    listeners.get(key)?.forEach(read => read());
  }

  function onStorage(event: StorageEvent) {
    if (event.storageArea !== localStorage) return;
    if (event.key === null) listeners.forEach((_, key) => notify(key));
    else notify(event.key);
  }

  function createReview(id: string): Value<Decision> {
    const key = `isograph:photo-review:${id}`;
    function get(): Decision {
      const saved = localStorage.getItem(key);
      return saved === 'keep' || saved === 'reject' ? saved : 'unreviewed';
    }
    return {
      get,
      set(next) {
        if (get() === next) return;
        localStorage.setItem(key, next);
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
  return [{ createReview }, () => {
    window.removeEventListener('storage', onStorage);
    listeners.clear();
  }];
});
```
