# Introduction

Isograph is a framework for TypeScript apps that are built from many small parts, such as React components. Each part is a field. It lists the other fields that it needs, and Isograph constructs those first and passes their values in.

## Why Isograph

A component needs data. If a parent passes that data down, the parent has to know what each of its children needs. When a child needs one more property, somebody has to change the parent, and the parent of the parent. When a child stops needing a property, nobody knows whether it is safe to remove.

In Isograph, each component states the data that it needs, next to its code. A parent selects a child by name and receives a component that already has its data.

## The parts

An `iso` literal is a call of the function `iso` with a template string, such as ``iso(`field Pet.name to String`)``. The text is written in the language of Isograph. The examples below contain several of these literals.

Isograph consists of these parts:

- The compiler reads the `iso` literals in your source files. It checks them and writes TypeScript files into a folder named `__isograph`.
- A plugin for Babel or SWC replaces the `iso` calls when you build the app.
- The runtime, `@isograph/runtime`, constructs fields from the generated files. `@isograph/react` adds hooks for React.
- The editor extension shows errors, completion, hover and go to definition inside `iso` literals.

Isograph does not send requests. A field is a function that you write, and that function can call any API. [Fetching data](./external-data-sources.md) shows how.

## Fields

This is a React component that shows the photo of a pet:

```tsx title="src/pets/Avatar.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const Avatar = iso(`
  field Pet.Avatar {
    name
    photoUrl
  }
`)(({ data }) => {
  return function AvatarComponent() {
    const { name, photoUrl } = useCell(data);
    return <img src={photoUrl} alt={name} width={48} />;
  };
});
```

The literal declares a field named `Avatar` on the type `Pet`. The braces after the name are its selection set. They say that `Avatar` needs the fields `name` and `photoUrl` of the same pet. [Types and fields](./fields.md) declares `Pet`, `name` and `photoUrl`.

The function after the literal constructs the value of the field. Isograph calls it once for each pet that needs an `Avatar`. Here the value is a React component. It can be anything: a string, a function, an object or a promise.

`data` holds the selected fields. The compiler generates its type, so TypeScript knows that `name` is a string. `data` is a cell, which is an object that holds a value. The hook `useCell` returns the value of a cell.

Another component can select `Avatar` like any other field of a pet:

```tsx title="src/pets/PetCard.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard {
    Avatar
    name
  }
`)(({ data }) => {
  return function PetCardComponent({
    onSelect,
  }: {
    readonly onSelect: () => void;
  }) {
    const { Avatar, name } = useCell(data);
    return (
      <button type="button" onClick={onSelect}>
        <Avatar />
        {name}
      </button>
    );
  };
});
```

- `PetCard` does not import `Avatar`. It selects `Avatar` by name.
- `PetCard` does not know what `Avatar` selects, and it cannot read it. When `Avatar` needs another field, only `Avatar.tsx` changes.
- `PetCard` and `Avatar` both select `name`. Isograph constructs `name` once for each pet and passes the same value to both.
- The component takes ordinary React props, such as `onSelect`.

## Pages

`Root` is the type where an app starts. A page is a field on `Root`:

```tsx title="src/pets/PetPage.tsx"
import { useCell } from '@isograph/react';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const PetPage = iso(`
  field Root.PetPage(id: PetId) {
    pet(id) {
      PetCard
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const { pet } = useCell(data);
    return (
      <Suspense fallback="Loading…">
        <ReadPromiseWrapper wrapper={pet}>
          {({ PetCard }) => <PetCard onSelect={() => {}} />}
        </ReadPromiseWrapper>
      </Suspense>
    );
  };
});
```

`pet(id)` selects the field `Root.pet` and passes it an [argument](./parameters.md). The braces after it select fields of that pet. The function of `Root.pet` sends a request, so its value is a wrapper around a promise. [Fetching data](./external-data-sources.md) contains the source of `Root.pet` and of `ReadPromiseWrapper`.

## Starting the app

A literal that starts with `fn` gives you a function that constructs a field:

```tsx title="src/main.tsx"
import { brand, createNoopStore, type Environment } from '@isograph/runtime';
import { createRoot } from 'react-dom/client';
import { iso } from './__isograph/iso';
import type { PetId } from './__isograph/types';

const environment: Environment = { store: createNoopStore() };

const loadPetPage = iso(`fn(id: PetId) => PetPage(id)`);

const [PetPage, cleanup] = loadPetPage(environment, brand<PetId>('p1'));

const root = createRoot(document.getElementById('root')!);
root.render(<PetPage />);

export function closePage() {
  root.unmount();
  cleanup();
}
```

The first argument is the environment. The arguments for the parameters of the `fn` follow. `brand<PetId>` gives the string `'p1'` the type `PetId`, because TypeScript does not accept a plain string here. The call constructs `PetPage` and every field that it needs, directly or through another field. This starts the request for the pet before React renders anything.

The call returns a pair. The first item is the value of the field. The second item is a cleanup function. It cleans up every field that the call constructed, for example by cancelling a request that has not ended. Call it when you remove the page.

The environment holds a store. `createNoopStore()` returns a store that keeps nothing, so each call of `loadPetPage` constructs everything again. It is the only store in `@isograph/runtime`.

:::note
Run the cleanup exactly once. If you run it in an effect of React, do not use `React.StrictMode`. In development it runs the cleanup of every effect once after mounting. The page then shows fields that are already cleaned up, and the second run of the cleanup can throw an error.
:::

## Where to go next

- [The quickstart](./quickstart.md) runs an app. This version of Isograph is not published yet, so you run it from the repository.
- [Types and fields](./fields.md) declares the types and the fields that the examples above select.
- [Fetching data](./external-data-sources.md) gets data from a server.
- [Match](./match.md) selects different fields for each case of an enum.
- [Loading on demand](./loadable-fields.md) constructs a field after a click.
- The [presidents demo](./presidents-demo.md) is a complete app.
- The [mental model](./design-docs/mental-model.md) defines each term.

You can ask questions in the [Discord](https://discord.gg/qcHUxb6deQ).

## License

Isograph is open source under the MIT license.
