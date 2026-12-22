# Field getters and setters

Each photo has one live decision. The preview changes it with `review.set(next)`. The preview and thumbnail both read it with `useValue(review)`.

## What does the app author write?

The simplest version keeps the decision until the sheet closes. The author defines the field and a button that reads and writes it.

```tsx
// from src/review.tsx
import { iso } from './__isograph/iso';
import type { Decision } from './__isograph/types';
import { createValue, useValue } from './value';

export const review = iso(`field Photo.review`)(
  () => createValue<Decision>({ kind: 'Decision.Unreviewed', value: null }),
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
```

## What changes when the photo should keep its decision?

The demo uses the following version of `src/review.tsx` in place of the one above. The field calls [`createReview(self.id)`](#who-saves-the-decision). Reading a saved decision can fail, and the setter tells the preview whether the save succeeded. Both versions use the same [constructor and hook](#what-code-does-the-app-write-once).

```tsx
// from src/review.tsx
import { useState } from 'react';
import { iso } from './__isograph/iso';
import type { Decision } from './__isograph/types';
import { createReview } from './reviews';
import { useValue } from './value';

export const review = iso(`field Photo.review`)(
  ({ self }) => createReview(self.id),
);

export const Thumbnail = iso(`field Photo.Thumbnail { review }`)(
  ({ data: { review } }) => function ThumbnailView() {
    const decision = useValue(review);
    if (decision === 'unavailable') return <span>Review unavailable</span>;
    return decision.kind === 'Decision.Reject' ? <span>{decision.value}</span> : null;
  },
);
```

The preview owns the save error. When the photographer clicks Reject, both views show “Out of focus”. Clicking Keep clears the reason in one write.

```tsx
// from src/review.tsx
const keep: Decision = { kind: 'Decision.Keep', value: null };
const reject: Decision = { kind: 'Decision.Reject', value: 'Out of focus' };

export const Preview = iso(`field Photo.Preview { review }`)(
  ({ data: { review } }) => function PreviewView() {
    const decision = useValue(review);
    const [result, setResult] = useState<'saved' | 'failed'>();
    if (decision === 'unavailable') return <p>Could not read this review.</p>;

    function save(next: Decision) {
      setResult(review.set(next));
    }

    return (
      <section>
        {decision.kind === 'Decision.Reject' && <p>{decision.value}</p>}
        {result === 'failed' && <p role="alert">Could not save. Try again.</p>}
        <button onClick={() => save(keep)}>Keep</button>
        <button onClick={() => save(reject)}>Reject</button>
      </section>
    );
  },
);
```

These examples show only the review controls. The [standalone file proposal](../language/standalone-iso.md) shows how the author could move these declarations to `photos.iso`. Today they live in TypeScript.

```ts
// from src/photos.ts
import { iso } from './__isograph/iso';

iso(`struct PhotoId(String)`);
iso(`struct Photo { id: PhotoId }`);
iso(`enum Decision { Unreviewed, Keep, Reject(String) }`);
```

## How long does an edit last?

The sheet constructs each photo once. The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L329) gives both components the same `review` object. Switching previews unsubscribes the old preview. The thumbnail keeps its subscription. The field owns no external resource and needs no destructor.

Local storage holds a saved copy for the next visit. Each sheet reads the last saved decision when it opens. Two open sheets have independent live values. If both edit the same photo, the last successful write wins. A [record cache](record-cache.md) would only share work within one construction.

## What code does the app write once?

`createValue` holds one value. The [pagination prototype](cells.md) also needs read-only projections. The photo demo only needs a getter, a setter and a subscription.

```ts
// from src/value.ts
import { useSyncExternalStore } from 'react';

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

export function useValue<T>(value: {
  readonly get: () => T;
  readonly subscribe: (notify: () => void) => () => void;
}): T {
  return useSyncExternalStore(value.subscribe, value.get);
}
```

Outside React, `get()` reads the latest value and `subscribe(notify)` returns an unsubscribe function. [React recommends defining hooks at module scope](https://react.dev/reference/eslint-plugin-react-hooks/lints/component-hook-factories). The same `useValue` hook can read any field with those two methods.

## Who saves the decision?

The app knows how to identify a photo and encode a decision. It reads local storage once per construction. [Storage writes are synchronous](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API#concepts_and_usage), so the app can save before publishing. A failed write leaves both readers on the previous value. An `onChange` listener would run too late to prevent the update.

```ts
// from src/reviews.ts
import type { Decision, PhotoId } from './__isograph/types';
import { createValue } from './value';

export function createReview(id: PhotoId) {
  const key = `isograph:photo-review:${id}`;
  const value = createValue(loadDecision(key));
  return {
    get: value.get,
    subscribe: value.subscribe,
    set(next: Decision): 'saved' | 'failed' {
      const current = value.get();
      if (current === 'unavailable') return 'failed';
      try {
        localStorage.setItem(key, JSON.stringify(next));
      } catch {
        return 'failed';
      }
      if (current.kind !== next.kind || current.value !== next.value) {
        value.set(next);
      }
      return 'saved';
    },
  };
}
```

A missing key means the photo is unreviewed. A failed read or invalid decision disables editing so a click cannot overwrite a decision the app could not read.

```ts
// from src/reviews.ts
function loadDecision(key: string): Decision | 'unavailable' {
  try {
    const text = localStorage.getItem(key);
    if (text === null) return { kind: 'Decision.Unreviewed', value: null };
    const saved: unknown = JSON.parse(text);
    if (typeof saved === 'object' && saved !== null && 'kind' in saved && 'value' in saved) {
      const { kind, value } = saved;
      if (kind === 'Decision.Reject' && typeof value === 'string') return { kind, value };
      if (kind === 'Decision.Keep' && value === null) return { kind, value };
      if (kind === 'Decision.Unreviewed' && value === null) return { kind, value };
    }
  } catch {
    return 'unavailable';
  }
  return 'unavailable';
}
```

## Why can’t we just subscribe to local storage?

The [browser’s storage event](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event) reaches other documents that share the storage area. A call to `localStorage.setItem` in this document sends no event to this document. The demo routes every edit through `review.set` so it can notify both views immediately. A direct write elsewhere bypasses that notification.

If multiple live copies must agree, the field could read storage directly. Its subscription would listen for browser events from other tabs and a local notification from the app’s writer. Its unsubscribe function would remove both listeners. [React needs a stable snapshot](https://react.dev/reference/react/useSyncExternalStore), so the getter could reuse the decoded decision while the stored string stays equal. Every snapshot check would then perform a synchronous storage read. Even that design cannot immediately detect arbitrary writes in the same document.

## Why does the component read an object?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes to a normalized record through a property setter. In i2 the resolver receives `data` once, before React renders the component. Destructuring a property getter there would capture a stale decision. Destructuring the object lets React read the current value on each render.

The [earlier design](https://github.com/isographlabs/isograph/blob/78bc93903/refactors/pending/runtime/mutable-state.md#could-isograph-supply-the-getter-and-setter) explores direct assignment and subscriptions across tabs.
