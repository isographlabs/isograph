# Local updates

A value that changes in the browser, such as a text that the user edits, belongs in a cell. A field constructs the cell, and every component that selects the field on the same record reads the same cell. When one component sets it, all of them render again.

## A cell in memory

`createCell` from `@isograph/runtime` creates a cell in memory. Its argument is the first value, and the cell has three functions:

- `getUnsafe` returns the current value. The caller does not learn about later values.
- `set` replaces the value and tells every subscriber.
- `subscribe` returns a pair of the current value and a function that ends the subscription. `onChange` receives each later value.

This field creates a cell that starts with the tagline of a pet. It has no `to`, so its function returns the cell itself. Its name is `taglineCell`, because `Pet` already has the member `tagline`:

```ts title="src/data/taglineCell.ts"
import { createCell } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const taglineCell = iso(`
  field Pet.taglineCell => {
    tagline
  }
`)(({ data }) => createCell(data.tagline));
```

One component shows the tagline, and another one changes it:

```tsx title="src/pets/TaglineText.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const TaglineText = iso(`
  field Pet.TaglineText => {
    taglineCell
  }
`)(({ data }) => {
  return function TaglineTextComponent() {
    return <p>{useCell(data.taglineCell)}</p>;
  };
});

export const TaglineInput = iso(`
  field Pet.TaglineInput => {
    taglineCell
  }
`)(({ data }) => {
  return function TaglineInputComponent() {
    return (
      <input
        value={useCell(data.taglineCell)}
        onChange={(event) => data.taglineCell.set(event.target.value)}
      />
    );
  };
});
```

`useCell` returns the value of the cell and renders the component again when that value changes.

The member `tagline` keeps the text that came from the server. A component that shows changes therefore selects `taglineCell`.

A change of the cell does not reach the server, and it is gone when the page is cleaned up. [Mutations](./mutations.md) sends a change to the server.

## Which components share a cell

Isograph constructs a field once for each record of a page, so all components on that record receive the same cell. In these cases a component receives another cell:

- The pet is in two places. If a page selects `pet(id)` and `pets`, and the pet is in both responses, Isograph has two records and constructs `taglineCell` on each of them. Isograph does not compare IDs.
- The pet is on another page.
- Another field selects `taglineCell`, and a component selects that field behind [`fn`](./loadable-fields.md#fields-that-the-page-already-has). Each call of the function constructs a new cell for that field.

To share a cell between all of them, keep the cells in a map outside the fields, with the ID of the pet as the key.

## A cell in local storage

`createLocalStorage` from `@isograph/runtime` creates cells that keep a string in the local storage of the browser. All cells with one key have one value, so the places in the list above share it. The value survives a reload, and a change in one tab reaches the other tabs.

```ts title="src/storage.ts"
import { createLocalStorage } from '@isograph/runtime';

export const createStoredCell = createLocalStorage();
```

```tsx title="src/pets/FavoriteButton.tsx"
import { useCell } from '@isograph/react';
import { applyDirectly, mapCell } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { createStoredCell } from '../storage';

export const isFavorite = iso(`
  field Pet.isFavorite to Cell<Boolean>
`)(({ self }) =>
  applyDirectly(
    mapCell(
      createStoredCell(`favorite:${self}`, 'false'),
      (stored) => stored === 'true',
    ),
  ),
);

export const toggleFavorite = iso(`
  field Pet.toggleFavorite
`)(({ self }) => {
  const stored = createStoredCell(`favorite:${self}`, 'false');
  return () => stored.set(stored.getUnsafe() === 'true' ? 'false' : 'true');
});

export const FavoriteButton = iso(`
  field Pet.FavoriteButton => {
    isFavorite
    toggleFavorite
  }
`)(({ data }) => {
  return function FavoriteButtonComponent() {
    const favorite = useCell(data.isFavorite);
    return (
      <button
        type="button"
        aria-pressed={favorite}
        onClick={data.toggleFavorite}
      >
        Favorite
      </button>
    );
  };
});
```

The storage holds strings, so `isFavorite` has the type `Cell<Boolean>` and maps the stored string to a boolean with `mapCell`. `toggleFavorite` has no `to`, and its function returns a function that writes the stored cell. Both fields create the cell with the same key, so they share its value. The second argument of `createStoredCell` is the value for a key that is not in the storage yet. Call `createLocalStorage` once in your app, because cells from two calls do not tell each other about a change in the same tab.

## Outside React

A function that is not a component calls `cell.subscribe(onChange)`. The field that subscribes declares `@disposable` and ends the subscription in its cleanup:

```ts title="src/pets/TaglineTitle.ts"
import { iso } from '../__isograph/iso';

export const TaglineTitle = iso(`
  field Pet.TaglineTitle @disposable => {
    taglineCell
  }
`)(({ data }) => {
  const show = (text: string) => {
    document.title = text;
  };
  const [text, unsubscribe] = data.taglineCell.subscribe(show);
  show(text);
  return [null, unsubscribe];
});
```
