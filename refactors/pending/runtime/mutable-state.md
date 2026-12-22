# Mutable state

Saving a note in Gallery should update the preview in another panel, survive a reload and leave both components mounted. The editor keeps its draft in React state.

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) gives a selection marked `@updatable` a property setter. An assignment writes to a normalized record. In i2, [the executor](../../../libs/isograph-runtime/src/executionPlan.ts#L266-L282) constructs each field once and [copies its result](../../../libs/isograph-runtime/src/executionPlan.ts#L321-L329) into each reader. Replacing a string in the executor would leave every existing copy stale.

We should expose two ordinary fields. The preview selects `note`. Only the editor selects `setNote`. A setter function can report a failed save. A property assignment such as `data.note = draft` discards the setter’s return value.

## What does the author write?

```tsx
// from refactors/pending/runtime/mutable-state.md
export const note = iso(`field President.note @disposable`)(
  ({ self }) => notes.read(self.number),
);

export const setNote = iso(`field President.setNote @disposable`)(
  ({ self }) => notes.writer(self.number),
);

export const NotePreview = iso(`field President.NotePreview { note }`)(
  ({ data }) => function Preview() {
    const saved = useSyncExternalStore(data.note.subscribe, data.note.get);
    if (saved === unavailable) return <p>Could not read the saved note.</p>;
    return <p>{saved ?? 'No note yet.'}</p>;
  },
);

export const NoteEditor = iso(`field President.NoteEditor { note, setNote }`)(
  ({ data }) => function Editor() {
    const saved = useSyncExternalStore(data.note.subscribe, data.note.get);
    return <Draft saved={saved} save={data.setNote} />;
  },
);
```

The app supplies `Draft` and a `notes` object with the following interface. The component gets the first member of each pair. The execution owns the cleanup.

```ts
// from refactors/pending/runtime/mutable-state.md
import type { ItemCleanupPair } from '@isograph/disposable-types';

const unavailable = Symbol('unavailable');
type SavedNote = string | null | typeof unavailable;
type Note = {
  readonly get: () => SavedNote;
  readonly subscribe: (notify: () => void) => () => void;
};
type SaveNote = (text: string | null) => 'saved' | 'failed' | 'disposed';
type Notes = {
  readonly read: (number: number) => ItemCleanupPair<Note>;
  readonly writer: (number: number) => ItemCleanupPair<SaveNote>;
};
```

The getter reads the current snapshot, even between renders. A missing note yields `null`, an empty note yields `""` and a blocked read yields `unavailable`. The snapshot stays stable between changes, as [React requires](https://react.dev/reference/react/useSyncExternalStore).

The four fields compile with [existing opaque field types](../../../crates/typescript_artifacts/src/output_type.rs#L58-L69) and declarations for `notes` and `Draft`. The generated plan constructs one `note` for both components. Only the editor receives `setNote`. The storage behavior below is a proposal.

## What happens on Save?

Suppose the saved note for Washington says “First term”. The editor changes its draft to “Both terms”. The preview still says “First term”.

- The editor calls `data.setNote("Both terms")` to save or `data.setNote(null)` to delete. The writer checks that its execution still owns it. After cleanup it returns `'disposed'` without touching storage.
- The app calls `localStorage.setItem` for the key corresponding to presidency 1. A delete calls `removeItem`. If the browser rejects the write, the setter returns `'failed'`. The editor keeps the draft and offers Retry. The preview still says “First term”.
- On success the app updates the saved snapshot before notifying subscribers. Each subscriber can immediately read “Both terms”. The setter returns `'saved'` and the editor clears its draft. Saving the same text again need not notify anyone.

`Draft` stays mounted if storage becomes unavailable. With no draft, the input follows the saved value. During an edit, it remembers the original text. If another tab changes that text, the editor offers Reload or Overwrite. [Web Storage](https://html.spec.whatwg.org/multipage/webstorage.html#the-localstorage-attribute) has no atomic compare-and-set. An edit the browser has yet to report can still be overwritten.

## Where does the value live?

One `Notes` object per document indexes notes by presidency number. Cleveland’s 22nd and 24th presidencies have different notes. A note about the person would need a person ID.

The first reader or writer loads the text from local storage. Subsequent readers share the in-memory snapshot and listener list. A failed read publishes `unavailable`. The editor keeps the draft and disables Save until a successful read.

The browser sends [storage events](https://html.spec.whatwg.org/multipage/webstorage.html#concept-storage-broadcast) to other documents. The writer notifies its own document directly. On a remote change, the app rereads the key because another write may have overtaken the event. A clear invalidates every active key.

React unsubscribes on unmount. Each field cleanup releases its claim. The app drops the entry once the last claim and subscription are gone, and removes the storage listener when no entries remain. Reopening the page reloads the saved text.

## Could Isograph supply the getter and setter?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L57-L98) collects writes in `startUpdate` and then notifies readers. In i2 a proposed `@mutable` field could give the author the following experience.

```text
// from refactors/pending/runtime/mutable-state.md
field User.hasBeenFriendedInSession @mutable
field User.FriendBadge { hasBeenFriendedInSession }
field User.FriendButton { hasBeenFriendedInSession @updatable }
```

The field function supplies the initial value once. Each construction owns the current value and its listeners. Both components get a getter. Only the button gets a setter. A click reads the latest value before toggling it, so two clicks before the next render cancel each other. The setter publishes the new value before notifying listeners. Cleanup disables the setter.

The hard part is `data.hasBeenFriendedInSession` returning a Boolean directly. The [Card resolver](../../../demos/presidents/src/application/components/Card.tsx#L8-L32) closes over its data before React ever calls the component. A getter would keep reads current but could never schedule a render by itself.

A generated React wrapper could subscribe to every selected mutable field in a fixed order. That requires identifying which opaque fields return components and rerenders them when unused selections change. Subscribing only to properties read during render would also require tracking conditional reads across renders.

This can work for an opaque session flag. A field with a `to` target would also need rules for constructing the replacement record and disposing the old selections. For a saved note, the app still needs to choose the key, handle failures and process external writes. Explicit fields let us try all three with the current compiler.

## Does this require a record cache?

The app only shares the note. A direct lookup and a neighbor lookup can construct Washington independently and still return the same saved text. A per-execution value can instead live on `self` and disappear with its owner.

The [record cache](record-cache.md) would share the construction of `president(1)` and `president(number)` on the same parent when `number` is 1. That can avoid a request. It cannot tell that a neighbor lookup reaches Washington, or make an edit survive navigation. Conversely, sharing a note by ID leaves both requests intact. Either feature can ship independently.

## Who owns pagination?

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/loadable-hooks/useConnectionSpecPagination.ts#L204-L258) keeps page references in the pagination hook. In i2 each list should own its pages, cursor, pending requests, retries and row cleanups. A component owns the list if unmounting should reset it. A route owns it if navigating back should restore it.

Loading page three in Gallery should leave a picker on page one. Saving Washington’s note should update both. A request cache can share a page fetch. The store can share the note. Neither decides how far a reader has scrolled.

[The prototype](https://github.com/isographlabs/isograph/pull/1194) constructs one controller per field. Two aliases can share that controller because the compiler merges identical calls. Independent lists need separate instances. Changing filters disposes the previous list. A late response must release its resources without appending rows. A retry uses the failed page’s cursor.

## How does this relate to cells?

An application can use a cell for the snapshot and listeners. The setter decides whether a write should reach that cell. A local draft needs only React state. The [pagination example](pagination-prototype.md) uses cells to publish newly constructed rows and explains who releases them.
