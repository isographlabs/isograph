# Local updates

A value that changes in the browser, such as a text that the user edits, belongs in a cell. A field constructs the cell, and every component that selects the field reads the same cell. When one component sets it, all of them render again.

## A cell in memory

Isograph exports the type `Cell`, but no function that creates one. This is such a function:

```ts title="src/data/createCell.ts"
import type { Cell } from '@isograph/runtime';

export function createCell<T>(initial: T): Cell<T> {
  let current = initial;
  const listeners = new Set<(value: T) => void>();

  return {
    getUnsafe: () => current,
    set(next) {
      current = next;
      listeners.forEach((onChange) => onChange(next));
    },
    subscribe(onChange) {
      listeners.add(onChange);
      return [current, () => listeners.delete(onChange)];
    },
  };
}
```

- `getUnsafe` returns the current value. The caller does not learn about later values.
- `set` replaces the value and tells every subscriber.
- `subscribe` returns the current value and a function that ends the subscription.

This field creates a cell for the tagline of a pet. It has no `to`, so its function returns the cell itself:

```ts title="src/data/tagline.ts"
import { iso } from '../__isograph/iso';
import { createCell } from './createCell';

export const tagline = iso(`
  field Pet.tagline
`)(({ self }) => createCell(self.tagline));
```

One component shows the tagline, and another one changes it:

```tsx title="src/pets/TaglineText.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const TaglineText = iso(`
  field Pet.TaglineText {
    tagline
  }
`)(({ data }) => {
  return function TaglineTextComponent() {
    const { tagline } = useCell(data);
    return <p>{useCell(tagline)}</p>;
  };
});

export const TaglineInput = iso(`
  field Pet.TaglineInput {
    tagline
  }
`)(({ data }) => {
  return function TaglineInputComponent() {
    const { tagline } = useCell(data);
    return (
      <input
        value={useCell(tagline)}
        onChange={(event) => tagline.set(event.target.value)}
      />
    );
  };
});
```

Each component calls `useCell` twice. The first call reads the selected fields, and the second one reads the tagline.

A change of the cell does not reach the server, and it is gone when the page is cleaned up. [Mutations](./mutations.md) sends a change to the server.

## Which components share a cell

Isograph constructs a field once for each record of a page, so all components on that record receive the same cell. In these cases a component receives another cell:

- The pet is in two places. If a page selects `pet(id)` and `pets`, and the pet is in both responses, Isograph has two records and constructs `tagline` on each of them. Isograph does not compare IDs.
- The pet is on another page.
- The component selects the field behind [`fn`](./loadable-fields.md). Each call constructs new fields, also those that the page has already constructed.

To share a cell between all of them, keep the cells in a map outside the fields, with the ID of the pet as the key.

## A cell in local storage

`createLocalStorage` from `@isograph/runtime` creates cells that keep a string in the local storage of the browser. All cells with one key have one value, so the places in the list above share it. The value survives a reload, and a change in one tab reaches the other tabs.

```ts title="src/storage.ts"
import { createLocalStorage } from '@isograph/runtime';

const [createStoredCell, disposeStorage] = createLocalStorage();
export { createStoredCell, disposeStorage };
```

```tsx title="src/pets/FavoriteButton.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';
import { createStoredCell } from '../storage';

export const isFavorite = iso(`
  field Pet.isFavorite
`)(({ self }) => createStoredCell(`favorite:${self.id}`, 'false'));

export const FavoriteButton = iso(`
  field Pet.FavoriteButton {
    isFavorite
  }
`)(({ data }) => {
  return function FavoriteButtonComponent() {
    const { isFavorite } = useCell(data);
    const favorite = useCell(isFavorite) === 'true';
    return (
      <button
        type="button"
        aria-pressed={favorite}
        onClick={() => isFavorite.set(favorite ? 'false' : 'true')}
      >
        Favorite
      </button>
    );
  };
});
```

The second argument of `createStoredCell` is the value for a key that is not in the storage yet. Call `createLocalStorage` once in your app, because it listens to an event of the window. `disposeStorage` removes the listener.

## Outside React

A function that is not a component calls `cell.subscribe(onChange)`. The call returns a pair of the current value and a cleanup, and `onChange` receives each later value. The field that subscribes declares `@disposable` and ends the subscription in its cleanup:

```ts title="src/pets/TaglineTitle.ts"
import { iso } from '../__isograph/iso';

export const TaglineTitle = iso(`
  field Pet.TaglineTitle @disposable {
    tagline
  }
`)(({ data }) => {
  const show = (text: string) => {
    document.title = text;
  };
  const [text, unsubscribe] = data.getUnsafe().tagline.subscribe(show);
  show(text);
  return [null, unsubscribe];
});
```
