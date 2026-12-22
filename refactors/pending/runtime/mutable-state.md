# Field getters and setters

A photographer opens an album and clicks Keep in the preview. The thumbnail changes to Kept. Another tab showing that photo updates too. The decision survives closing the album.

## What does the field author write?

The preview and thumbnail select the same `Photo.review`. Each component calls `useValue(review)`. Code outside React reads `review.get()`.

```tsx
// from src/review.tsx
import { useState } from 'react';
import { iso } from './__isograph/iso';
import { createReview } from './reviews';
import { useValue } from './value';

export const review = iso(`field Photo.review`)(
  ({ self }) => createReview(self.row.id, self.storage),
);

export const Preview = iso(`field Photo.Preview { review }`)(
  ({ self: { row }, data: { review } }) => function PreviewView() {
    const decision = useValue(review);
    const [error, setError] = useState<string>();
    function keep() {
      try {
        review.set({ kind: 'Decision.Keep', value: null });
        setError(undefined);
      } catch {
        setError('Could not save. Try again.');
      }
    }
    return (
      <section>
        <img src={`/api/photos/${row.id}/image`} alt={row.caption || row.name} />
        {decision == null ? <span>Review unavailable</span> : (
          <button onClick={keep}>
            {decision.kind === 'Decision.Keep' ? 'Kept' : 'Keep'}
          </button>
        )}
        {error && <p role="alert">{error}</p>}
      </section>
    );
  },
);

export const Thumbnail = iso(`field Photo.Thumbnail { review }`)(
  ({ self: { row }, data: { review } }) => function ThumbnailView() {
    const decision = useValue(review);
    return (
      <>
        <img src={`/api/photos/${row.id}/image`} alt={row.caption || row.name} width={80} />
        {decision?.kind === 'Decision.Keep' && <span>Kept</span>}
        {decision?.kind === 'Decision.Reject' && <span>{decision.value}</span>}
      </>
    );
  },
);
```

## Who opens the album?

The server supplies the photos and captions. The app passes the loaded album to `AlbumView` and keeps the same album object until the data changes. One entrypoint constructs both views for each photo. Switching albums or unmounting the sheet disposes the previous execution.

```tsx
// from src/AlbumView.tsx
import { useEffect, useState } from 'react';
import { iso } from './__isograph/iso';
import type { Album } from './__isograph/types';

export const sheet = iso(`
  field Album.sheet {
    photos {
      Preview
      Thumbnail
    }
  }
`)(({ data }) => data.photos);

export function AlbumView({ album }: { readonly album: Album }) {
  const [opened, setOpened] = useState<{
    album: Album;
    photos: ReturnType<typeof sheet>;
  }>();
  const [index, select] = useState(0);

  useEffect(() => {
    const [photos, dispose] = iso(`
      entrypoint Album.sheet
    `)(album);
    setOpened({ album, photos });
    select(0);
    return dispose;
  }, [album]);

  if (opened?.album !== album) return null;
  const selected = opened.photos[index];
  return (
    <>
      {selected && <selected.Preview />}
      {opened.photos.map(({ Thumbnail }, i) => (
        <button key={i} onClick={() => select(i)}><Thumbnail /></button>
      ))}
    </>
  );
}
```

## How does each photo get the same storage?

`Album.photos` selects `storage` once. Each live `Photo` pairs a row with that storage object. The methods on the storage object require a TypeScript backing type.

```ts
// from src/photos.ts
import { joinCleanups, type ItemCleanupPair } from '@isograph/disposable-types';
import { iso } from './__isograph/iso';
import type { PhotoRow } from './__isograph/types';
import type { AlbumStorage } from './storage';

iso(`struct Album { photos: Array<PhotoRow> }`);
iso(`struct PhotoId(String)`);
iso(`struct PhotoRow { id: PhotoId, name: String, caption: String }`);
iso(`
  enum Decision {
    Unreviewed "The photographer has yet to review this photo."
    Keep "The photo belongs in the final selection."
    Reject(String) "The photographer records why the photo was rejected."
  }
`);

export const Photo = iso(`entity Photo`)<{
  readonly row: PhotoRow;
  readonly storage: AlbumStorage;
}>();

export const photos = iso(`field Album.photos to Photo { storage }`)(
  ({ self, data }) => ({
    noSelectionSet: () => self.photos,
    mergedSelectionSet: <C>(
      construct: (photo: typeof Photo) => ItemCleanupPair<C>,
    ) => joinCleanups(
      ...self.photos.map(row => construct({ row, storage: data.storage })),
    ),
    readerSelectionSet: <C, T extends object>(
      records: ReadonlyArray<C>,
      read: (record: C) => T,
    ) => records.map(read),
  }),
);
```

The [executor](../../../libs/isograph-runtime/src/executionPlan.ts#L294-L316) constructs the fields selected on each row once. `joinCleanups` gives the executor one cleanup for all rows.

## What does the album own?

`Album.storage` owns one browser listener and the subscribers for each key. A successful write notifies the readers in this album directly. The browser sends [storage events](https://developer.mozilla.org/en-US/docs/Web/API/Window/storage_event) to other tabs on the same origin. Clearing storage in another tab affects every key.

```ts
// from src/storage.ts
import { iso } from './__isograph/iso';

export type AlbumStorage = ReturnType<typeof storage>[0];

export const storage = iso(`field Album.storage @disposable`)(() => {
  const readers = new Map<string, Set<() => void>>();

  function notify(key: string) {
    readers.get(key)?.forEach(read => read());
  }

  function onStorage(event: StorageEvent) {
    if (event.storageArea !== localStorage) return;
    if (event.key == null) readers.forEach((_, key) => notify(key));
    else notify(event.key);
  }

  const albumStorage = {
    get(key: string) {
      try {
        return localStorage.getItem(key);
      } catch {
        return undefined;
      }
    },
    set(key: string, text: string) {
      localStorage.setItem(key, text);
      notify(key);
    },
    subscribe(key: string, read: () => void) {
      const group = readers.get(key) ?? new Set<() => void>();
      readers.set(key, group);
      group.add(read);
      return () => {
        group.delete(read);
        if (group.size === 0) readers.delete(key);
      };
    },
  };

  window.addEventListener('storage', onStorage);
  return [albumStorage, () => {
    window.removeEventListener('storage', onStorage);
    readers.forEach(group => group.clear());
    readers.clear();
  }];
});
```

Disposing the entrypoint removes the listener and clears every subscription, even if a component has yet to unsubscribe. The app opens one album at a time per tab. A write through a separate entrypoint or an unrelated call to `localStorage.setItem` in the same tab sends no event to this album.

## What does a review store?

The browser stores each decision under the photo’s permanent ID. A different origin or browser profile has separate reviews. A missing key means Unreviewed. A blocked read or invalid entry makes the review unavailable. If a write fails, the browser throws before any reader receives a notification.

```ts
// from src/reviews.ts
import type { Decision, PhotoId } from './__isograph/types';
import type { AlbumStorage } from './storage';

export function createReview(id: PhotoId, storage: AlbumStorage) {
  const key = `isograph:photo-review:${id}`;
  const getSnapshot = () => storage.get(key);
  return {
    get: () => readDecision(getSnapshot()),
    set: (next: Decision) => storage.set(key, JSON.stringify(next)),
    subscribe: (read: () => void) => storage.subscribe(key, read),
    getSnapshot,
    decode: readDecision,
  };
}

function readDecision(text: string | null | undefined): Decision | null {
  if (text === undefined) return null;
  if (text === null) return { kind: 'Decision.Unreviewed', value: null };
  try {
    const saved: unknown = JSON.parse(text);
    if (saved != null && typeof saved === 'object' && 'kind' in saved && 'value' in saved) {
      const { kind, value } = saved;
      if (kind === 'Decision.Reject' && typeof value === 'string')
        return { kind, value };
      if (value === null && (kind === 'Decision.Keep' || kind === 'Decision.Unreviewed'))
        return { kind, value };
    }
  } catch {
    return null;
  }
  return null;
}
```

## What does React subscribe to?

[React compares snapshots by identity](https://react.dev/reference/react/useSyncExternalStore). The hook subscribes to the raw string and decodes it after React compares it. React unsubscribes when a reader changes photos or unmounts.

```ts
// from src/value.ts
import { useSyncExternalStore } from 'react';

export function useValue<S, T>(value: {
  readonly subscribe: (read: () => void) => () => void;
  readonly getSnapshot: () => S;
  readonly decode: (snapshot: S) => T;
}): T {
  const snapshot = useSyncExternalStore(value.subscribe, value.getSnapshot);
  return value.decode(snapshot);
}
```

## What if an edit should last only until the sheet closes?

The field can return `createValue<Decision>({ kind: 'Decision.Unreviewed', value: null })`. The value itself is already a stable snapshot.

```ts
// from src/value.ts
export function createValue<T>(initial: T) {
  let current = initial;
  const listeners = new Set<() => void>();
  const get = () => current;
  return {
    get,
    getSnapshot: get,
    decode: (value: T) => value,
    set(next: T) {
      if (Object.is(current, next)) return;
      current = next;
      listeners.forEach(read => read());
    },
    subscribe(read: () => void) {
      listeners.add(read);
      return () => { listeners.delete(read); };
    },
  };
}
```

[Upstream](https://github.com/isographlabs/isograph/blob/b8be8ba38/libs/isograph-react/src/core/startUpdate.ts#L193-L219) writes through a property setter on a normalized record. In i2 the resolver receives `data` once. The component reads the current value during render through `useValue`.
