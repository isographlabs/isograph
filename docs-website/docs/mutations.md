# Mutations

Isograph has no special form for a mutation. A mutation is a field whose function sends a change to a server. A component selects it behind `fn`, so the request is sent when the component calls the function.

## The field

This field changes the tagline of a pet:

```ts title="src/data/saveTagline.ts"
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';
import { request } from './request';

export const saveTagline = iso(`
  field Pet.saveTagline(text: String)
`)(({ self, parameters: { text } }) => {
  const [{ promise }] = request<Pet>(`/api/pets/${self}`, {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ tagline: text }),
  });
  return promise;
});
```

- The field is on `Pet`, so `self` is the ID of the pet. The component does not pass it.
- The function returns the promise of the response. [Fetching data](./external-data-sources.md) contains `request`.
- The field does not declare `@disposable` and does not use the function that cancels the request. Otherwise the request would be cancelled when the user leaves the page, and you would not know whether the server had already applied the change.

## Calling it

The form selects `taglineCell`. This is the field from [Local updates](./local-updates.md#a-cell-in-memory), and its value is a cell with the text.

```tsx title="src/pets/TaglineForm.tsx"
import { useCell } from '@isograph/react';
import { useState } from 'react';
import { iso } from '../__isograph/iso';

type Status = 'Editing' | 'Saving' | 'Saved' | 'Failed';

export const TaglineForm = iso(`
  field Pet.TaglineForm => {
    taglineCell
    loadSaveTagline: fn(text: String) => saveTagline(text)
  }
`)(({ data }) => {
  return function TaglineFormComponent() {
    const { taglineCell, loadSaveTagline } = useCell(data);
    const [text, setText] = useState(() => taglineCell.getUnsafe());
    const [status, setStatus] = useState<Status>('Editing');

    async function submit() {
      setStatus('Saving');
      const [response, cleanup] = loadSaveTagline(text);
      try {
        const pet = await response;
        taglineCell.set(pet.tagline);
        setStatus('Saved');
      } catch {
        setStatus('Failed');
      } finally {
        cleanup();
      }
    }

    return (
      <>
        <input value={text} onChange={(event) => setText(event.target.value)} />
        <button type="button" disabled={status === 'Saving'} onClick={submit}>
          Save
        </button>
        {status === 'Saved' && <p>The tagline is saved.</p>}
        {status === 'Failed' && <p>The tagline was not saved. Try again.</p>}
      </>
    );
  };
});
```

`loadSaveTagline(text)` constructs `saveTagline` and with that sends the request. Each call sends one. Do not select `saveTagline` without `fn`, because the request would then be sent when the page is constructed.

The call returns a pair of the value of the field and a cleanup, as described in [Loading on demand](./loadable-fields.md#what-a-call-returns). The value is the promise that the function of `saveTagline` returns. The cleanup cancels nothing here, because the field is not `@disposable`. The form still calls it after the request has ended. Otherwise the page keeps the cleanup of each call until the page itself is cleaned up.

## Showing the change

Isograph does not keep a store of records. It does not look at the response of a mutation, and it does not update other fields. A component shows the change in one of these ways:

- It uses a cell. The form sets the cell to the tagline in the response, and every component on this pet that reads the cell renders again.
- It sends another request. A component can [refetch](./refetching.md) a field, for example a list from which the pet should now be missing.

The component sets the cell, and not the function of `saveTagline`. If `saveTagline` selected `taglineCell`, each call of `loadSaveTagline` would construct a new cell for it, and no component reads that cell. [Loading on demand](./loadable-fields.md#fields-that-the-page-already-has) has the rule.

### Before the response arrives

To show the change at once, set the cell before the request ends, and restore the earlier value if it fails:

```tsx title="src/pets/PraiseButton.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const PraiseButton = iso(`
  field Pet.PraiseButton => {
    taglineCell
    loadSaveTagline: fn(text: String) => saveTagline(text)
  }
`)(({ data }) => {
  return function PraiseButtonComponent() {
    const { taglineCell, loadSaveTagline } = useCell(data);

    async function praise() {
      const previous = taglineCell.getUnsafe();
      const next = 'The best pet of all';
      taglineCell.set(next);
      const [response, cleanup] = loadSaveTagline(next);
      try {
        await response;
      } catch {
        taglineCell.set(previous);
      } finally {
        cleanup();
      }
    }

    return (
      <button type="button" onClick={praise}>
        Praise
      </button>
    );
  };
});
```

Two mutations that run at the same time can restore a value that is out of date. Disable the button while a request is running if that matters in your app.
