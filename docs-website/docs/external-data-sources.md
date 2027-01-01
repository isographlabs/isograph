# Fetching data

Isograph does not know where data comes from. The function of a field gets the data and returns it. This page shows a field that gets one record from a server, a field that gets a list, and a field that receives updates.

The functions `request`, `promisedRecord` and `promisedRecords` and the component `ReadPromiseWrapper` on this page are not part of the Isograph packages. Copy them and change them to fit your server.

## A request

A promise does not tell React whether it has a value already. A `PromiseWrapper` from `@isograph/runtime` holds a promise together with its result. This function sends a request and returns a wrapper and a function that cancels the request:

```ts title="src/data/request.ts"
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, wrapPromise } from '@isograph/runtime';

export function request<T>(
  url: string,
  init?: RequestInit,
): ItemCleanupPair<PromiseWrapper<T>> {
  const controller = new AbortController();
  const promise = fetch(url, { ...init, signal: controller.signal }).then(
    async (response) => {
      if (!response.ok) {
        throw new Error(`${url} answered with status ${response.status}.`);
      }
      return (await response.json()) as T;
    },
  );
  return [wrapPromise(promise), () => controller.abort()];
}
```

`ItemCleanupPair<T>` is the type of a pair of a value and a cleanup function.

Nothing checks that the response has the type `T`. The server has to answer with the [TypeScript form](./fields.md#in-typescript) of the type, for example with `{ "kind": "Option.None", "value": null }` for a pet without an owner. If your server answers with something else, convert the response in this function or in the field.

## A field that leads to a record

```ts title="src/data/requests.ts"
import { iso } from '../__isograph/iso';
import type { Pet } from '../__isograph/types';
import { promisedRecord, promisedRecords } from './promisedRecord';
import { request } from './request';

export const pet = iso(`
  field Root.pet(id: PetId) to Pet @disposable
`)(({ parameters: { id } }) => {
  const [wrapper, cancel] = request<Pet>(`/api/pets/${id}`);
  return [promisedRecord(wrapper), cancel];
});

export const pets = iso(`
  field Root.pets to Pet @disposable
`)(() => {
  const [wrapper, cancel] = request<ReadonlyArray<Pet>>('/api/pets');
  return [promisedRecords(wrapper), cancel];
});
```

`field Root.pet(id: PetId) to Pet` says that the field leads to records of the type `Pet`. `@disposable` says that the function returns a cleanup. The cleanup cancels the request when the page is cleaned up. After the response has arrived, it does nothing.

Isograph can construct the fields that are selected under `pet` only when the pet has arrived. The field decides when that is. Its function returns an object with two functions:

```ts title="src/data/promisedRecord.ts"
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

export const promisedRecord = <R>(wrapper: PromiseWrapper<R>) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(mapPromiseWrapper(wrapper, construct)),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<C>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, read),
});

export const promisedRecords = <R>(
  wrapper: PromiseWrapper<ReadonlyArray<R>>,
) => ({
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    transpose(
      mapPromiseWrapper(wrapper, (records) =>
        joinCleanups(...records.map(construct)),
      ),
    ),
  readerSelectionSet: <C, T>(
    constructed: PromiseWrapper<ReadonlyArray<C>>,
    read: (record: C) => T,
  ) => mapPromiseWrapper(constructed, (records) => records.map(read)),
});
```

- `mergedSelectionSet` receives `construct`, which constructs the selected fields on one record. It calls `construct` on each record and returns the results with their cleanups. Isograph calls `mergedSelectionSet` once, however many components select the field.
- `readerSelectionSet` receives that result and `read`, which returns what one component selected on one record. Isograph calls it once for each distinct selection of the field, so two components that select the same fields receive the same value.

`transpose` turns a wrapper of a pair into a pair of a wrapper and a cleanup. It also covers the case in which the page is cleaned up before the response arrives.

The value of the field has the structure that these functions return. A component that selects `pet(id) { name }` receives a `PromiseWrapper` of `{ name }`, and one that selects `pets { name }` receives a `PromiseWrapper` of an array. The type `Pet` does not say that there is a wrapper or an array, so the value is wrong without an error if a type in front of a selection set, such as `Async*`, stands inside the braces of `pet` or `pets` or removes a layer there.

## Showing the value

`readPromise` returns the value of a wrapper. While the request is running it throws the promise, so React shows the fallback of the nearest `Suspense`. If the request failed, it throws the error, and the nearest error boundary shows it.

A component that calls `readPromise` therefore has to be inside the `Suspense` boundary. This small component makes that easy:

```tsx title="src/ReadPromiseWrapper.tsx"
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import type { ReactNode } from 'react';

export function ReadPromiseWrapper<T>({
  wrapper,
  children,
}: {
  readonly wrapper: PromiseWrapper<T>;
  readonly children: (value: T) => ReactNode;
}) {
  return children(readPromise(wrapper));
}
```

```tsx title="src/pets/PetList.tsx"
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const PetList = iso(`
  field Root.PetList => {
    pets {
      name
      PetCard
    }
  }
`)(({ data }) => {
  return function PetListComponent({
    onSelect,
  }: {
    readonly onSelect: (name: string) => void;
  }) {
    return (
      <Suspense fallback="Loading…">
        <ReadPromiseWrapper wrapper={data.pets}>
          {(pets) =>
            pets.map(({ name, PetCard }) => (
              <PetCard key={name} onSelect={() => onSelect(name)} />
            ))
          }
        </ReadPromiseWrapper>
      </Suspense>
    );
  };
});
```

A field that a component selects without `fn` sends its request when the page is constructed, not when the component renders. If two components select `pets`, there is one request. [Loading on demand](./loadable-fields.md) sends a request later.

Two selections of one field share a request only if they are on the same record and have equal arguments. `pet(id)` on one page and `pet(id)` on the next page are two requests. To keep responses between pages, pass a cache to each page as a [global](./parameters.md#globals). The [presidents demo](./presidents-demo.md) has three caches of one type: one that sends a request for each call, one that keeps the response of each URL, and one that keeps each record once. The setting above its log chooses the cache of the next page.

## Updates from the server

A field can return a cell, which is an object that holds a value, and change that value later. A component that reads the cell with `useCell` renders again after each change. This field listens to the location of a pet:

```ts title="src/data/location.ts"
import { createCell, type ReadonlyCell } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const location = iso(`
  field Pet.location @disposable
`)(({ self }) => {
  const cell = createCell<string | null>(null);
  const source = new EventSource(`/api/pets/${self}/location`);
  source.onmessage = (event) => cell.set(event.data);
  const location: ReadonlyCell<string | null> = cell;
  return [location, () => source.close()];
});
```

```tsx title="src/pets/PetLocation.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const PetLocation = iso(`
  field Pet.PetLocation => {
    location
  }
`)(({ data }) => {
  return function PetLocationComponent() {
    return <p>{useCell(data.location) ?? 'Unknown'}</p>;
  };
});
```

`self` is the ID of the pet, as [Types and fields](./fields.md#what-the-function-receives) explains.
