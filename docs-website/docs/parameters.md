# Parameters

A field can have parameters. A selection of the field passes one argument for each parameter.

```iso title="src/data/photos.iso"
enum PhotoFormat {
  Jpeg
  WebP
}

struct Crop {
  width: Number
  height: Number
}
```

```ts title="src/data/photos.ts"
import { iso } from '../__isograph/iso';

export const croppedPhotoUrl = iso(`
  field Pet.croppedPhotoUrl(
    crop: Crop @description("The size in pixels.")
    format: PhotoFormat
  ) => {
    photoUrl
  }
`)(({ data, parameters: { crop, format } }) => {
  const { photoUrl } = data.getUnsafe();
  const extension = format.kind === 'PhotoFormat.Jpeg' ? 'jpg' : 'webp';
  return `${photoUrl}/${crop.width}x${crop.height}.${extension}`;
});
```

Each parameter has a name and a type. `@description` is optional, and the editor shows it on hover.

## Reading the arguments

The function receives the arguments in `parameters`, an object with one property for each parameter. The compiler generates the type of each property, so TypeScript knows that `crop.width` is a number.

A field without parameters receives an empty object.

## Passing arguments

A selection passes arguments in parentheses, in the order of the parameters:

```tsx title="src/pets/Banner.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const Banner = iso(`
  field Pet.Banner(width: Number) => {
    name
    small: croppedPhotoUrl(Crop { width: 320, height: 90 }, PhotoFormat.WebP)
    large: croppedPhotoUrl(Crop { width: width, height: 270 }, PhotoFormat.WebP)
  }
`)(({ data, parameters: { width } }) => {
  return function BannerComponent() {
    const { name, small, large } = useCell(data);
    return (
      <img
        src={large}
        srcSet={`${small} 320w, ${large} ${width}w`}
        alt={name}
      />
    );
  };
});
```

An argument is one of these values:

- a parameter of the enclosing field or `fn`, by its name, such as `width`
- a string, a number, `true` or `false`
- a list, such as `[1, 2]`
- a wrapper, such as `PetId("p1")`
- a record, such as `Crop { width: 320, height: 90 }`
- a variant of an enum, such as `PhotoFormat.WebP`, `Option.Some(5)` or `Option.None`

A selection of a field can use the parameters of that field. A selection of a `fn` can use the parameters of that `fn`. If the `fn` is in a selection set, it can also use the parameters of the field around it.

A selection passes every argument, except for [globals](#globals). There are no optional parameters and no default values. For a value that can be missing, use a parameter of the type `Option<T>` and pass `Option.None`.

The two selections above have different arguments, so Isograph calls the function of `croppedPhotoUrl` twice. Selections with equal arguments on the same record share one call. The compiler compares the arguments, so `pet(a)` and `pet(b)` are two calls, also if `a` and `b` have the same value when the app runs. Two selections of one field need different keys, so at least one of them has an alias.

## Type checking

The compiler checks each argument against the type of its parameter. For example, `pet(5)` is an error, because the parameter of `Root.pet` has the type `PetId`:

```text
A value of type `Number` does not fit `PetId`.
```

The compiler also reports a missing argument and an argument too many.

A parameter with a wrapper type keeps values apart that have the same form. With `struct PetId(String)`, neither the string `"p1"` nor another wrapper of `String` fits a `PetId`.

## Parameters of `fn`

A `fn` literal declares parameters in the same way. The function that it gives you takes the object of [globals](#globals) first, which is `{}` for a page without a global. One argument for each parameter without `@global` follows, in the order of the declaration. TypeScript checks them:

```ts title="src/loadBanner.ts"
import { iso } from './__isograph/iso';
import type { PetId } from './__isograph/types';

export const loadBanner = (id: PetId) =>
  iso(`
    fn(id: PetId, width: Number) => pet(id) {
      Banner(width)
    }
  `)({}, id, window.innerWidth);
```

The compiler reports a parameter of a `fn` that its selection does not use.

A `fn` can also stand [inside a selection set](./loadable-fields.md). The component then passes the arguments.

## Globals

The directive `@global` marks a parameter that the app passes once, where it starts the page. Use it for a value that is the same in the whole page and that fields deep in the page need.

The example is a cache that keeps responses after a page is closed, so that the next page does not request them again:

```ts title="src/data/responseCache.ts"
import type { PromiseWrapper } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { request } from './request';

export type ResponseCache = {
  readonly fetch: <T>(url: string) => PromiseWrapper<T>;
};

export const ResponseCache = iso(`
  entity ResponseCache
`)<ResponseCache>();

export function createResponseCache(): ResponseCache {
  const responses = new Map<string, PromiseWrapper<unknown>>();
  return {
    fetch<T>(url: string) {
      let wrapper = responses.get(url);
      if (wrapper == null) {
        [wrapper] = request<unknown>(url);
        responses.set(url, wrapper);
        wrapper.promise.catch(() => responses.delete(url));
      }
      return wrapper as PromiseWrapper<T>;
    },
  };
}
```

`Root.pet` from [Fetching data](./external-data-sources.md#a-field-that-leads-to-a-record) can use the cache. It is no longer `@disposable`. The request continues when the page closes, because another page can need the response:

```ts
export const pet = iso(`
  field Root.pet(id: PetId, cache: ResponseCache @global) to Pet
`)(({ parameters: { id, cache } }) =>
  promisedRecord(cache.fetch<Pet>(`/api/pets/${id}`)),
);
```

The function receives a global in `parameters`, like an argument. A selection does not pass it, so the selection `pet(id)` in `PetPage` stays the same. The [start of the page](./index.md#starting-the-app) passes the cache:

```ts
const cache = createResponseCache();

const loadPetPage = iso(`fn(id: PetId) => PetPage(id)`);

const [PetPage, cleanup] = loadPetPage({ cache }, brand<PetId>('p1'));
```

The first argument of the function of a `fn` literal has one property for each global that the page reaches, directly or through other fields. TypeScript reports a property that is missing. With this `Root.pet`, `loadBanner` above has to pass `{ cache }` too, because its `fn` selects `pet`.

- A `fn` in a selection set uses the globals of the page again. The component does not pass them: it calls the function of `loadPet: fn(id: PetId) => pet(id)` with the ID only.
- A field or a `fn` can reach only one type for each global. If one field declares `cache: ResponseCache @global` and another one declares `cache: String @global`, the compiler reports an error at each declaration that reaches both.
- The type of a global cannot contain a type parameter.
- In the literal that declares it, a global is a parameter like the others, so a selection of that literal can pass it as an argument.
- A `fn` can declare a global of its own. The app passes `width` in the first argument of ``iso(`fn(id: PetId, width: Number @global) => pet(id) { Banner(width) }`)``. The selection passes `width` on to `Banner`, whose parameter has no `@global`.
