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
    return decision.kind === 'Decision.Reject' ? <span>{decision.value}</span> : null;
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

Each read checks local storage. [React requires a stable snapshot](https://react.dev/reference/react/useSyncExternalStore), so equal strings reuse the same decoded object. Only `set` writes a decision. If the write fails, the caller receives the error and subscribers receive no notification.

```ts
// from src/reviews.ts
import type { Decision, PhotoId } from './__isograph/types';

export function createReview(id: PhotoId) {
  const key = `isograph:photo-review:${id}`;
  let snapshot:
    | { readonly text: string | null; readonly decision: Decision }
    | undefined;

  return {
    get() {
      const text = localStorage.getItem(key);
      if (snapshot?.text !== text) {
        snapshot = { text, decision: readDecision(text) };
      }
      return snapshot.decision;
    },
    set(next: Decision) {
      localStorage.setItem(key, JSON.stringify(next));
      window.dispatchEvent(new Event(key));
    },
    subscribe(notify: () => void) {
      function changed(event: StorageEvent) {
        if (event.storageArea !== localStorage) return;
        if (event.key === key || event.key == null) notify();
      }

      window.addEventListener(key, notify);
      window.addEventListener('storage', changed);
      return () => {
        window.removeEventListener(key, notify);
        window.removeEventListener('storage', changed);
      };
    },
  };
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

The browser sends a [storage event](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event) to other documents on the same origin. The writer dispatches a local event for its own tab. An unrelated call to `localStorage.setItem` in the same tab cannot trigger a render there. The next `get()` still reads that change.

## Who cleans up?

`createReview` installs no listeners. Every call to `subscribe` returns a function that removes both listeners. React calls it when the component switches reviews or unmounts. The field needs no `@disposable` annotation. If construction opened a resource, the field would return its cleanup with the value.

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

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes through a property setter on a normalized record. In i2 the resolver receives `data` once. A component reads the current value during render through `useValue`. Two independently constructed reviews for the same photo share a storage key without a normalized store or [record cache](record-cache.md).
```

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes through a property setter on a normalized record. In i2 the resolver receives `data` once. A component reads the current value during render through `useValue`. Two independently constructed reviews for the same photo share a storage key without a normalized store or [record cache](record-cache.md).
