# Types and fields

An Isograph project declares types, and it declares fields on those types. This page shows both.

You can write a type in a file with the extension `.iso`, or in an `iso` literal in a TypeScript file. A field needs a function, so it is always in a TypeScript or JavaScript file.

## Types

```iso title="src/data/pets.iso"
struct PetId(String) @description(
  "The server gives each pet an ID, such as p1."
)

struct Pet {
  id: PetId @id
  name: String
  photoUrl: String
  tagline: String
  stay: Stay
  owner: Option<Owner>
}

struct Owner {
  name: String
  phone: String
}

enum Stay @description("Where the pet is now.") {
  AtHome
  Boarding(Kennel) @description("The pet stays with us.")
}

struct Kennel {
  number: Number
  pickup: String @description("The date in the format 2026-12-31.")
}
```

- `struct PetId(String)` wraps one type. A `PetId` and a `String` are different types, so you cannot pass a name where an ID is expected.
- `struct Pet { ... }` is a record. It has members, such as `name`.
- `enum Stay { ... }` is a list of variants. A variant can have one type in parentheses, its payload.
- `@description` gives a declaration, a member, a variant or a parameter a description. The editor shows it on hover.
- `@id` marks the member that identifies a record. A struct has at most one. [What the function receives](#what-the-function-receives) explains its effect.
- `@unwrappable` makes an unwrap of an enum possible. [Your own enums](./unwrapping.md#your-own-enums) has an example.

Items are separated by a comma or a line break. In a `.iso` file, `// text` and `/* text */` are comments. They can stand before, between and after the declarations, but not inside one.

The built-in types are `String`, `Number`, `Boolean`, `Array<T>`, `Cell<T>`, `InfalliblePromise<T>`, `Root`, `Unit`, `Option<T>`, `Result<T>`, `Async<T>`, `Never` and `SourcePosition`.

- There is no null. A value that can be missing has the type `Option<T>`, an enum with the variants `Some(T)` and `None`.
- `Result<T>` is an enum with the variants `Ok(T)` and `Err`, for something that can fail.
- `Async<T>` is an enum with the variants `Ready(T)` and `Pending(InfalliblePromise<Unit>)`, for a value that can still be loading. In a field of the type `Cell<Async<T>>`, the promise resolves when the cell gets another value.
- `InfalliblePromise<T>` is a promise that resolves with a value of the type `T` and never rejects. A promise that can fail is an `InfalliblePromise<Result<T>>`.
- `Never` is an enum without variants, so it has no values.
- `Unit` has one value. It is the payload of a variant that declares none, such as `AtHome`.

Isograph calls every type an entity. Structs, enums and the built-in types are entities too. The error messages and the folder `__isograph/entities` use this word.

### In TypeScript

The compiler writes a TypeScript type for each declaration into `__isograph/types.ts`.

- A `PetId` is a string, and a wrapper of `Number` or `Boolean` is a number or a boolean. A wrapper of any other type is an object with one property, `value`.
- A `Pet` is an object with the declared members.
- A `Stay` is an object with a `kind` and a `value`: `{ kind: 'Stay.AtHome', value: null }` or `{ kind: 'Stay.Boarding', value: kennel }`.
- `Option<Owner>` is `{ kind: 'Option.None', value: null }` or `{ kind: 'Option.Some', value: owner }`.
- An `Array<T>` is a `ReadonlyArray<T>`.
- A `Cell<T>` is a `ReadonlyCell<T>` of `@isograph/runtime`.
- An `InfalliblePromise<T>` is an `InfalliblePromise<T>` of `@isograph/runtime`. An ordinary `Promise<T>` is a type error in its place.

TypeScript does not accept a plain string as a `PetId`. The function `brand` converts it. It does not change the value. You also need `brand` for an object that you write yourself, if its type is a struct or an enum with type parameters, such as `Option<T>`. An enum without type parameters, such as `Stay`, needs no `brand`.

```ts title="src/data/firstPet.ts"
import { brand } from '@isograph/runtime';
import type { Option, Owner, PetId, Stay } from '../__isograph/types';

export const firstPet = brand<PetId>('p1');

export const firstOwner = brand<Option<Owner>>({
  kind: 'Option.Some',
  value: brand<Owner>({ name: 'Maria', phone: '555 0100' }),
});

export const firstStay: Stay = { kind: 'Stay.AtHome', value: null };
```

### Types that TypeScript defines

`entity` declares a type that Isograph knows only by name. You supply its TypeScript type, which is `Date` here:

```ts title="src/data/moment.ts"
import { iso } from '../__isograph/iso';

export const Moment = iso(`
  entity Moment @description("A point in time.")
`)<Date>();
```

A field can now have a parameter or a value of the type `Moment`, and its function works with a `Date`. This literal has to be in a TypeScript file, and the file has to export it, because the generated files import its type.

## Fields

A selection set can select the members of a struct. `Pet` has the member `name`, so `{ name }` works on every pet without another declaration.

You declare a field for everything that a function computes or requests. These two fields turn the date of a `Kennel` into the name of a day:

```ts title="src/data/pickup.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const pickupTime = iso(`
  field Kennel.pickupTime to Moment => {
    pickup
  }
`)(({ data }) => applyDirectly(new Date(data.pickup)));

export const weekday = iso(`
  field Moment.weekday to String
`)(({ self }) =>
  applyDirectly(
    self.toLocaleDateString('en', { weekday: 'long', timeZone: 'UTC' }),
  ),
);
```

You select a field in the same way as a member. A field cannot have the name of a member of the same type.

The file has to export every field, because the generated files import it. The name of the constant does not have to be the name of the field.

### What the function receives

The function receives one object with three properties:

- `data` is an object with what the field selects. It is `null` if the field has no selection set.
- `parameters` is an object with the [arguments](./parameters.md) of the field.
- `self` identifies the record that the field is on.

What `self` is depends on the type of the record:

- If the type is a struct with an `@id`, `self` is the ID. In a field on `Pet`, `self` is a `PetId`. A function that needs another member of the pet selects it.
- If the type has no `@id`, `self` is the whole record. In `field Moment.weekday`, `self` is a `Date`.
- On `Root` and on `Unit`, `self` is `null`.

### Fields with `to`

`to String` states the type that the field leads to. A selection of the field can then select from that type, as in `pickupTime { weekday }`. Without braces, the selection reads the whole value. `Cell<T>` in this type says that the value is a cell. The function of `field Root.favoritePet to Cell<Pet>` returns `applyDirectly(cell)`. A selection from the pet in the cell needs an unwrap of `Cell`, as in `=> Cell* { favoritePet { name } }`. [Unwrapping fields](./unwrapping.md) explains unwraps.

The function of a field with `to`, except for `to _`, returns two functions, which tell Isograph how to construct what is selected under it. For a value that you already have, `applyDirectly(value)` returns both. [Fetching data](./external-data-sources.md) shows a field whose value arrives later, and a field that leads to a list.

A member works like a field with `to`. If the type of a field or a member is a list, as in `children: Array<Category>`, the braces select from each item, and the selection gives an array.

### Fields without `to`

A field without `to` returns any value, and its type is `_`. The function can return the value directly, and TypeScript infers its type. A component is such a field. This one returns a string. It selects the name of the owner with `when Some`, because a pet can be without an owner. [Enums and `match`](./match.md#when) explains `when`.

```ts title="src/pets/greeting.ts"
import { iso } from '../__isograph/iso';

export const greeting = iso(`
  field Pet.greeting => {
    name
    owner {
      when Some {
        name
      }
    }
  }
`)(({ data }) =>
  data.owner.Some == null
    ? `Hello, ${data.name}`
    : `Hello, ${data.name}. Is ${data.owner.Some.name} with you?`,
);
```

A selection cannot have braces after such a field, because Isograph does not know its type.

### `_` in the type after `to`

`_` is the part of a value whose type only TypeScript knows. It can stand alone after `to` or as a type argument. `to _` means the same as no `to`. `to Cell<Async<Result<_>>>` says that the value is a cell, that its content arrives later and that loading it can fail. This field loads the code of a component:

```ts title="src/pets/careGuide.ts"
import { applyDirectly, wrapPromise } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { loaded } from '../data/latestRecord';

export const careGuide = iso(`
  field Pet.careGuide to Cell<Async<Result<_>>>
`)(() => {
  const guide = import('./CareGuidePanel').then(
    (module) => module.CareGuidePanel,
  );
  return applyDirectly(loaded(wrapPromise(guide)));
});
```

[Pagination](./pagination.md#the-field) contains `loaded`, which returns a cell of an `Async` with a `Result` in it, as the type after `to` says. TypeScript takes the type in place of the `_` from the function, so a component that selects `careGuide` gets the type of `CareGuidePanel`. You can't select anything on a `_`, and `_` can't stand in any other type, such as the type of a parameter.

### Fields with a cleanup

Some values have to be cleaned up: a request, a timer, a subscription. Such a field declares `@disposable`, and its function returns a pair of the value and a cleanup function:

```ts title="src/pets/tabTitle.ts"
import { iso } from '../__isograph/iso';

export const tabTitle = iso(`
  field Pet.tabTitle @disposable => {
    name
  }
`)(({ data }) => {
  const previous = document.title;
  document.title = data.name;
  return [
    null,
    () => {
      document.title = previous;
    },
  ];
});
```

`field Pet.tabTitle` sets the title of the browser tab for as long as the field exists. A page selects `tabTitle` and does not have to read its value. The cleanup runs when the page is cleaned up. Isograph cleans up fields in the reverse of the order in which it constructed them.

### Fields that select themselves

A field can select itself on another record, for example on the children of a category. It cannot select itself on the same record. The compiler reports that as an error.

If the function computes its value from the selected value of the same field, it needs a return type, because TypeScript cannot infer the type of a function from itself. [Troubleshooting](./troubleshooting.md#function-implicitly-has-return-type-any-because-it-does-not-have-a-return-type-annotation) has an example.

## Type parameters

A struct or an enum can have type parameters. A field on such a type says which records it is on:

```iso title="src/data/page.iso"
struct Page<T> {
  items: Array<T>
  total: Number
}
```

```ts title="src/data/page.ts"
import { iso } from '../__isograph/iso';

export const isComplete = iso(`
  field<T> Page<T>.isComplete => {
    items
    total
  }
`)(({ data }) => data.items.length === data.total);

export const names = iso(`
  field Page<Pet>.names => {
    items {
      name
    }
  }
`)(({ data }) => data.items.map(({ name }) => name));
```

- `field<T> Page<T>.isComplete` is on every `Page`. The `<T>` after `field` declares the type parameter.
- `field Page<Pet>.names` is only on a `Page<Pet>`, so it can select the name of each item.
- `field<T> T.describe` would be on every type. The type of its `self` is `unknown`.

[Pagination](./pagination.md#the-types) uses type parameters for a list that loads page by page.

## Rules for selections

- A selection can have an alias: `photo: photoUrl` returns the value under the key `photo`.
- Two selections in one selection set cannot have the same key. Give one of them an alias.
- The order of the selections has no meaning.
- `contact: { owner, name }` groups selections from the same record under one key.
- Two fields or members of one type cannot have names that differ only in case, such as `Pet.card` and `Pet.Card`. The same holds for the names of two types.
