# Mutable state

In v0 each photo owns one review decision. Clicking Reject changes that decision immediately. The preview and the thumbnail both display “Out of focus”. Clicking Keep replaces the decision and clears the reason in the same write.

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes to a normalized record through a setter on an `@updatable` selection. In i2, [the executor](../../../libs/isograph-runtime/src/executionPlan.ts#L266-L282) constructs a field once and [copies its result](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L329) into each reader. The two components can share one object with a getter, a setter and a subscription. The app supplies that object.

## What does the author write?

```tsx
// from refactors/pending/runtime/mutable-state.md
import { useSyncExternalStore } from 'react';
import { iso } from './__isograph/iso';
import type { Decision } from './__isograph/types';

iso(`enum Decision { Unreviewed, Keep, Reject(String) }`);

export const review = iso(`field Photo.review`)(() => {
  let current: Decision = { kind: 'Decision.Unreviewed', value: null };
  const listeners = new Set<() => void>();
  return {
    get: (): Decision => current,
    set(next: Decision) {
      if (current.kind === next.kind && current.value === next.value) return;
      current = next;
      listeners.forEach((notify) => notify());
    },
    subscribe(notify: () => void) {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    },
  };
});

export const Thumbnail = iso(`field Photo.Thumbnail { review }`)(
  ({ data: { review } }) => function ThumbnailView() {
    const decision = useSyncExternalStore(review.subscribe, review.get);
    return decision.kind === 'Decision.Reject' ? <span>{decision.value}</span> : null;
  },
);

export const Preview = iso(`field Photo.Preview { review }`)(
  ({ data: { review } }) => function PreviewView() {
    const decision = useSyncExternalStore(review.subscribe, review.get);
    return (
      <section>
        {decision.kind === 'Decision.Reject' && <p>{decision.value}</p>}
        <button onClick={() => review.set({ kind: 'Decision.Keep', value: null })}>
          Keep
        </button>
        <button onClick={() => review.set({ kind: 'Decision.Reject', value: 'Out of focus' })}>
          Reject
        </button>
      </section>
    );
  },
);
```

The example shows only the review controls. Both components can write because both select the same object. A read-only component can receive a narrower object if the app needs to restrict writes.

## When do readers see the change?

`set` replaces the entire decision before calling listeners. A subsequent `get()` sees the new value immediately, even inside the same event handler. [React](https://react.dev/reference/react/useSyncExternalStore) decides when to render. Reading `review.get()` once in the field constructor would leave the component with a stale snapshot.

One click issues one write. The reason belongs to the `Reject` variant, so the UI cannot observe a kept photo with a stale rejection reason. Two calls to `set` publish two changes if both values differ. A subscriber can observe the intermediate state.

## How long does an edit last?

The sheet constructs one record per photo. Switching the preview only changes which photo is visible. React unsubscribes the old preview and the thumbnail continues to read the same decision. Reopening the preview shows the edit. A new execution starts unreviewed. Nothing persists to disk.

Two independently constructed photos with the same ID have separate decisions. The [record cache](record-cache.md) concerns sharing a field construction on one parent. Sharing an edit across independent paths would require the app to supply the same object or look it up by ID. V0 needs neither a record cache nor a store.

## What did we defer?

- A batch could stage writes by object identity, let the callback read its pending writes and publish all changes before notifying subscribers. That would work without normalization, but arbitrary setters can perform irreversible work. The demo needs a single assignment.
- The [earlier local storage example](https://github.com/isographlabs/isograph/blob/78bc93903/refactors/pending/runtime/mutable-state.md#what-happens-on-save) covers persistence failures, cross-tab changes and sharing by ID. Independent writes to storage can fail partway through a batch.
- The [framework getter proposal](https://github.com/isographlabs/isograph/blob/78bc93903/refactors/pending/runtime/mutable-state.md#could-isograph-supply-the-getter-and-setter) would require a way to subscribe React components automatically. The explicit subscription above works with ordinary fields.

## Who owns pagination?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts#L204-L258) keeps page references in the pagination hook. In i2 each list should own its pages, cursor, pending requests, retries and row cleanups. A component owns the list if unmounting should reset it. A route owns it if navigating back should restore it.

Loading page three in Gallery should leave a picker on page one. A request cache could share a page fetch without sharing the scroll position. Sharing an edit between independently constructed rows would require a shared owner for that value.

[The prototype](https://github.com/isographlabs/isograph/pull/1194) constructs one controller per field. Two aliases can share that controller because the compiler merges identical calls. Independent lists need separate instances. Changing filters disposes the previous list. A late response must release its resources without appending rows. A retry uses the failed page’s cursor.
