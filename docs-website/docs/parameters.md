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
    crop: Crop
    "The size in pixels."

    format: PhotoFormat
  )
`)(({ self, parameters: [crop, format] }) => {
  const extension = format.kind === 'PhotoFormat.Jpeg' ? 'jpg' : 'webp';
  return `${self.photoUrl}/${crop.width}x${crop.height}.${extension}`;
});
```

Each parameter has a name and a type. A description after the type is optional, and the editor shows it on hover.

## Reading the arguments

The function receives the arguments in `parameters`, in the order of the declaration. You usually take the array apart in the parameter list, as above. The compiler generates the type of each argument, so TypeScript knows that `crop.width` is a number.

A field without parameters receives an empty array.

## Passing arguments

A selection passes arguments in parentheses, in the order of the parameters:

```tsx title="src/pets/Banner.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const Banner = iso(`
  field Pet.Banner(width: Number) {
    name
    small: croppedPhotoUrl(Crop { width: 320, height: 90 }, PhotoFormat.WebP)
    large: croppedPhotoUrl(Crop { width: width, height: 270 }, PhotoFormat.WebP)
  }
`)(({ data, parameters: [width] }) => {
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

- a parameter of the enclosing field, by its name, such as `width`
- a string, a number, `true` or `false`
- a list, such as `[1, 2]`
- a wrapper, such as `PetId("p1")`
- a record, such as `Crop { width: 320, height: 90 }`
- a variant of an enum, such as `PhotoFormat.WebP`, `Option.Some(5)` or `Option.None`

A selection can use only the parameters of the field, or of the `fn`, that it is in.

A selection passes every argument. There are no optional parameters and no default values. For a value that can be missing, use a parameter of the type `Option<T>` and pass `Option.None`.

The two selections above have different arguments, so Isograph calls the function of `croppedPhotoUrl` twice. Selections with equal arguments on the same record share one call. The compiler compares the arguments, so `pet(a)` and `pet(b)` are two calls, also if `a` and `b` have the same value when the app runs. Two selections of one field need different keys, so at least one of them has an alias.

## Type checking

The compiler checks each argument against the type of its parameter. For example, `pet(5)` is an error, because the parameter of `Root.pet` has the type `PetId`:

```text
A value of type `Number` does not fit `PetId`.
```

The compiler also reports a missing argument and an argument too many.

A parameter with a wrapper type keeps values apart that have the same form. With `struct PetId(String)`, neither the string `"p1"` nor another wrapper of `String` fits a `PetId`.

## Parameters of `fn`

A `fn` literal declares parameters in the same way. You pass their values from TypeScript, after the environment, and TypeScript checks them:

```ts title="src/loadBanner.ts"
import type { Environment } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import type { PetId } from './__isograph/types';

export const loadBanner = (environment: Environment, id: PetId) =>
  iso(`
    fn(id: PetId, width: Number) => pet(id) {
      Banner(width)
    }
  `)(environment, id, window.innerWidth);
```

The compiler reports a parameter of a `fn` that its selection does not use.

A `fn` can also stand [inside a selection set](./loadable-fields.md). The component then passes the arguments.
