# Field getters and setters

A photographer keeps a photo in the preview. The thumbnail and any other tab showing that photo update immediately. Reopening the album restores the decision from local storage.

## What does the field author write?

```tsx
// from src/review.tsx
import { iso } from './__isograph/iso';
import { createReview } from './reviews';
import { useValue } from './value';

export const review = iso(`field Photo.review`)(
  ({ self }) => createReview(self.id),
);

export const Preview = iso(`field Photo.Preview { review }`)(
  ({ data: { review } }) => function PreviewView() {
    const decision = useValue(review);
    if (decision == null) return <span>Review unavailable</span>;
    return (
      <button onClick={() => review.set({ kind: 'Decision.Keep', value: null })}>
        {decision.kind === 'Decision.Keep' ? 'Kept' : 'Keep'}
      </button>
    );
  },
);

export const Thumbnail = iso(`field Photo.Thumbnail { review }`)(
  ({ data: { review } }) => function ThumbnailView() {
    const decision = useValue(review);
    return decision?.kind === 'Decision.Reject' ? <span>{decision.value}</span> : null;
  },
);
```

The album server stores photos and captions in SQLite. Reviews belong to the browser profile and origin. A different port, host or browser has its own reviews.

```ts
// from src/photos.ts
import { iso } from './__isograph/iso';

iso(`
  struct PhotoId(String)
  "The album database assigns each imported photo a permanent ID."
`);

iso(`
  enum Decision {
    Unreviewed "The photographer has yet to review this photo."
    Keep "The photo belongs in the final selection."
    Reject(String) "The photographer records why the photo was rejected."
  }
`);

iso(`
  struct Photo {
    id: PhotoId
    name: String
    caption: String
  }
  "Deleting an imported photo leaves the original file on disk."
`);
```

## How does a review work?

The photo ID determines the storage key. A missing key means the photographer has yet to review the photo.

```ts
// from src/reviews.ts
import type { Decision, PhotoId } from './__isograph/types';
import { storedValue } from './storage';

export function createReview(id: PhotoId) {
  return storedValue(`isograph:photo-review:${id}`, readDecision);
}

function readDecision(text: string | null): Decision {
  if (text == null) return { kind: 'Decision.Unreviewed', value: null };
  const saved: unknown = JSON.parse(text);
  if (
    typeof saved === 'object' &&
    saved != null &&
    'kind' in saved &&
    'value' in saved
  ) {
    const { kind, value } = saved;
    if (kind === 'Decision.Reject' && typeof value === 'string')
      return { kind, value };
    if (
      value == null &&
      (kind === 'Decision.Keep' || kind === 'Decision.Unreviewed')
    ) {
      return { kind, value: null };
    }
  }
  throw new Error('Invalid photo review.');
}
```

## How long does an edit last?

A decision survives a reload. Two independent entrypoints for the same photo read the same key. The browser sends a [storage event](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event) to other tabs on the same origin. The writer calls the subscribers for that key directly. An unrelated call to `localStorage.setItem` in the same tab sends no event to that tab.

## Who cleans up?

The first subscriber installs one browser listener. The last unsubscribe removes it. Clearing storage in another tab invalidates every key. `createReview` acquires no resources, so the field needs no `@disposable` annotation.

Each read checks local storage. [React requires a stable snapshot](https://react.dev/reference/react/useSyncExternalStore), so equal strings reuse the same decoded object. A blocked read or corrupt entry returns `null`. A failed write throws before any subscriber receives a notification.

```ts
// from src/storage.ts
const readers = new Map<string, Set<() => void>>();

function notify(key: string) {
  readers.get(key)?.forEach((read) => read());
}

function onStorage(event: StorageEvent) {
  if (event.storageArea !== localStorage) return;
  if (event.key == null) readers.forEach((_, key) => notify(key));
  else notify(event.key);
}

function subscribe(key: string, read: () => void) {
  if (readers.size === 0) window.addEventListener('storage', onStorage);
  const group = readers.get(key) ?? new Set<() => void>();
  readers.set(key, group);
  group.add(read);
  return () => {
    group.delete(read);
    if (group.size === 0) readers.delete(key);
    if (readers.size === 0) window.removeEventListener('storage', onStorage);
  };
}

export function storedValue<T>(
  key: string,
  decode: (text: string | null) => T,
) {
  let snapshot: { readonly text: string | null; readonly value: T } | undefined;
  return {
    get() {
      try {
        const text = localStorage.getItem(key);
        if (snapshot?.text !== text) snapshot = { text, value: decode(text) };
        return snapshot.value;
      } catch {
        return null;
      }
    },
    set(value: T) {
      localStorage.setItem(key, JSON.stringify(value));
      notify(key);
    },
    subscribe: (read: () => void) => subscribe(key, read),
  };
}
```

React unsubscribes when a reader unmounts or changes photos.

```ts
// from src/value.ts
import { useSyncExternalStore } from 'react';

export function useValue<T>(value: {
  readonly get: () => T;
  readonly subscribe: (notify: () => void) => () => void;
}): T {
  return useSyncExternalStore(value.subscribe, value.get);
}
```

## What if edits only need to last until the sheet closes?

The field can return `createValue<Decision>({ kind: 'Decision.Unreviewed', value: null })` instead of `createReview(self.id)`. The components stay the same. The local storage version never creates this in-memory value.

```ts
// from src/value.ts
export function createValue<T>(initial: T) {
  let current = initial;
  const listeners = new Set<() => void>();
  return {
    get: () => current,
    set(next: T) {
      if (Object.is(current, next)) return;
      current = next;
      listeners.forEach((notify) => notify());
    },
    subscribe(notify: () => void) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
  };
}
```

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes through a property setter on a normalized record. In i2 the resolver receives `data` once. The component reads the current value during render through `useValue`.
