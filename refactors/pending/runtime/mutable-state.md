# Field getters and setters

The photographer rejects Lake, closes the sheet and reloads the page. Lake still says “Out of focus” in both the preview and the thumbnail. Clicking Keep clears the reason in the same write.

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes to a normalized record through a setter on an `@updatable` selection. In i2, [the executor](../../../libs/isograph-runtime/src/executionPlan.ts#L266-L282) constructs a field once and [copies its result](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L329) into each reader. Both components select `Photo.review`. If the field returned the decision itself, the two components would keep the value they received at construction.

The app creates one observable value with `createValue(initial)`. Components read it with `useValue(review)`. A button calls `review.set(next)`. Other callers can read `review.get()` between renders or register a listener with `review.subscribe(notify)`.

## What does the field author write?

The demo saves one decision per stable `PhotoId` in [local storage](https://html.spec.whatwg.org/multipage/webstorage.html#the-localstorage-attribute). The field loads the decision once and wraps the setter to save each change.

```tsx
// from refactors/pending/runtime/mutable-state.md
import { useState, useSyncExternalStore } from 'react';
import { iso } from './__isograph/iso';
import type { Decision, PhotoId } from './__isograph/types';

iso(`struct PhotoId(String)`);
iso(`struct Photo { id: PhotoId }`);
iso(`enum Decision { Unreviewed, Keep, Reject(String) }`);

export const review = iso(`field Photo.review`)(({ self }) => createReview(self.id));

function createReview(id: PhotoId) {
  const key = `isograph:photo-review:${id}`;
  const value = createValue(loadDecision(key));
  return {
    get: value.get,
    subscribe: value.subscribe,
    set(next: Decision): 'saved' | 'failed' {
      try {
        localStorage.setItem(key, JSON.stringify(next));
      } catch {
        return 'failed';
      }
      const current = value.get();
      if (current === 'unavailable' || current.kind !== next.kind || current.value !== next.value) {
        value.set(next);
      }
      return 'saved';
    },
  };
}
```

An `onChange` callback that runs after a write would be too late to prevent a failed save from reaching readers. For effects that can run afterward, `subscribe` already does the job. A field with no persistence can return `createValue(initial)` directly.

## How do components use the field?

```tsx
// from refactors/pending/runtime/mutable-state.md
export const Thumbnail = iso(`field Photo.Thumbnail { review }`)(
  ({ data: { review } }) => function ThumbnailView() {
    const decision = useValue(review);
    if (decision === 'unavailable') return <span>Review unavailable</span>;
    return decision.kind === 'Decision.Reject' ? <span>{decision.value}</span> : null;
  },
);

export const Preview = iso(`field Photo.Preview { review }`)(
  ({ data: { review } }) => function PreviewView() {
    const decision = useValue(review);
    const [save, setSave] = useState<'saved' | 'failed' | 'idle'>('idle');
    if (decision === 'unavailable') return <p>Could not read this review.</p>;
    return (
      <section>
        {decision.kind === 'Decision.Reject' && <p>{decision.value}</p>}
        {save === 'failed' && <p role="alert">Could not save. Try again.</p>}
        <button onClick={() => setSave(review.set({ kind: 'Decision.Keep', value: null }))}>
          Keep
        </button>
        <button onClick={() => setSave(review.set({ kind: 'Decision.Reject', value: 'Out of focus' }))}>
          Reject
        </button>
      </section>
    );
  },
);
```

## What does the constructor do?

`createValue` implements the writable part of a [cell](cells.md). The photo demo needs one value. The pagination prototype also needs read-only projections.

```tsx
// from refactors/pending/runtime/mutable-state.md
function createValue<T>(initial: T) {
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

function useValue<T>(value: {
  readonly get: () => T;
  readonly subscribe: (notify: () => void) => () => void;
}): T {
  return useSyncExternalStore(value.subscribe, value.get);
}
```

[React recommends defining hooks at module scope](https://react.dev/reference/eslint-plugin-react-hooks/lints/component-hook-factories). With `useValue(review)`, the hook stays fixed when the selected photo changes. React subscribes to the new value and unsubscribes from the old one. A caller outside React can use the same constructor.

## When do readers see the change?

Each click writes one complete decision. If the [write fails](https://html.spec.whatwg.org/multipage/webstorage.html#dom-storage-setitem), the preview shows an error and both views keep the previous decision. After a successful write, `set` replaces the snapshot before it notifies listeners. A subsequent `get()` sees the new value immediately. [React](https://react.dev/reference/react/useSyncExternalStore) decides when to render.

A missing key means the photo is unreviewed. If the browser blocks access or the saved value is malformed, the preview shows an error and hides the controls. Opening the sheet again retries the read.

## How long does an edit last?

The demo constructs each photo once per sheet. Switching previews unsubscribes the old preview. The thumbnail still reads the same decision. The field owns no external subscription and needs no destructor. A new execution creates a new field and reads the saved decision for that ID. Clearing the site’s data removes the saved decisions.

Two independent constructions with the same ID read the same key. Each has its own snapshot and listeners. An edit in another tab or another live construction becomes visible on reconstruction. The last successful write wins. V0 has no live synchronization across constructions, batching or normalized store. The [record cache](record-cache.md) concerns sharing construction work on one parent.

## How does the app read a saved decision?

The app validates the stored JSON because an older version of the demo may have written a different shape. Only the demo knows the storage format.

```tsx
// from refactors/pending/runtime/mutable-state.md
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

## Could the author assign to the field directly?

The [earlier proposal](https://github.com/isographlabs/isograph/blob/78bc93903/refactors/pending/runtime/mutable-state.md#could-isograph-supply-the-getter-and-setter) lets a field declare `@mutable` and a selection request `@updatable`. A getter on `data.review` could read the latest decision. A setter could replace it. Both operations would still need a subscription to update the UI.

The [Card resolver](../../../demos/presidents/src/application/components/Card.tsx#L8-L32) receives its data before React renders the component. Destructuring `review` there would invoke a property getter once and capture a stale decision. In v0 the resolver captures the object and React calls `review.get` during render. This works with the current compiler and runtime.

## What did we defer?

The [earlier note example](https://github.com/isographlabs/isograph/blob/78bc93903/refactors/pending/runtime/mutable-state.md#where-does-the-value-live) describes live updates across tabs and drafts that can conflict with a remote edit. A batch could stage several in-memory changes before notifying readers, but separate storage writes can fail independently. The demo only needs one write per action.
