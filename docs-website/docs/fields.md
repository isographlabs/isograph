# Types and fields

An Isograph project declares types, and it declares fields on those types. This page shows both.

You can write a type in a file with the extension `.iso`, or in an `iso` literal in a TypeScript file. A field needs a function, so it is always in a TypeScript or JavaScript file.

## Types

```iso title="src/data/pets.iso"
struct PetId(String)
"The server gives each pet an ID, such as p1."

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

enum Stay
"Where the pet is now."
{
  AtHome
  Boarding(Kennel)
  "The pet stays with us."
}

struct Kennel {
  number: Number
  pickup: String
  "The date in the format 2026-12-31."
}
```

- `struct PetId(String)` wraps one type. A `PetId` and a `String` are different types, so you cannot pass a name where an ID is expected.
- `struct Pet { ... }` is a record with keys.
- `enum Stay { ... }` is a list of variants. A variant can have one type in parentheses, its payload.
- Text in quotes is a description. The editor shows it on hover.
- `@id` marks the key that identifies a record. A struct has at most one. It has no effect on the generated files.

The built-in types are `String`, `Number`, `Boolean`, `Array<T>`, `Root`, `Option<T>`, `Result<T, E>` and `Never`.

- There is no null. A value that can be missing has the type `Option<T>`, an enum with the variants `Some(T)` and `None`.
- `Result<T, E>` is an enum with the variants `Ok(T)` and `Err(E)`, for something that can fail.
- `Never` is an enum without variants, so it has no values. `Result<Pet, Never>` is a result that cannot be an error.

Isograph calls every type an entity. Structs, enums and the built-in types are entities too. The error messages and the folder `__isograph/entities` use this word.

Items are separated by a comma or a line break.

### In TypeScript

The compiler writes a TypeScript type for each declaration into `__isograph/types.ts`.

- A `PetId` is a string, and a wrapper of `Number` or `Boolean` is a number or a boolean. A wrapper of any other type is an object with one key, `value`.
- A `Pet` is an object with the declared keys.
- A `Stay` is an object with a `kind` and a `value`: `{ kind: 'Stay.AtHome', value: null }` or `{ kind: 'Stay.Boarding', value: kennel }`.
- `Option<Owner>` is `{ kind: 'Option.None', value: null }` or `{ kind: 'Option.Some', value: owner }`.
- An `Array<T>` is a `ReadonlyArray<T>`.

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
  entity Moment
  "A point in time."
`)<Date>();
```

A field can now have a parameter or a value of the type `Moment`, and its function works with a `Date`. This literal has to be in a TypeScript file, and it has to be a named export, because the generated files import its type.

## Fields

A selection set can select only fields. The keys of a struct are not fields, so declare one for each key that you want to select:

```ts title="src/data/pets.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const name = iso(`
  field Pet.name to String
`)(({ self }) => applyDirectly(self.name));

export const photoUrl = iso(`
  field Pet.photoUrl to String
`)(({ self }) => applyDirectly(self.photoUrl));

export const owner = iso(`
  field Pet.owner to Option<Owner>
`)(({ self }) => applyDirectly(self.owner));

export const ownerName = iso(`
  field Owner.name to String
`)(({ self }) => applyDirectly(self.name));

export const phone = iso(`
  field Owner.phone to String
`)(({ self }) => applyDirectly(self.phone));

export const stay = iso(`
  field Pet.stay to Stay
`)(({ self }) => applyDirectly(self.stay));

export const kennelNumber = iso(`
  field Kennel.number to Number
`)(({ self }) => applyDirectly(self.number));

export const pickup = iso(`
  field Kennel.pickup to Moment
`)(({ self }) => applyDirectly(new Date(self.pickup)));

export const weekday = iso(`
  field Moment.weekday to String
`)(({ self }) =>
  applyDirectly(self.toLocaleDateString('en', { weekday: 'long' })),
);
```

`self` is the record that the field is on. In `field Kennel.pickup`, it is a `Kennel`.

Every field has to be a named export, because the generated files import it. The name of the constant does not have to be the name of the field.

### What the function receives

The function receives one object with three properties:

- `data` is a cell, which is an object that holds a value. Here the value has the selected fields. `data` is `null` if the field has no selection set. A component calls `useCell(data)`. A function that needs a value while it constructs the field calls `data.getUnsafe()`. At present the value in this cell never changes.
- `parameters` holds the [arguments](./parameters.md) of the field.
- `self` is the record. On `Root` it is `null`.

`self` gives you every key of the record, also without a selection. Use the selection set for everything that another field computes.

### Fields with `to`

`to String` states the type that the field leads to. A selection of the field can then select fields of that type, as in `pickup { weekday }`. Without braces, the selection reads the whole value.

The function of a field with `to` returns two functions, which tell Isograph how to construct the fields that are selected under it. For a value that you already have, `applyDirectly(value)` returns both. [Fetching data](./external-data-sources.md) shows a field whose value arrives later, and a field that leads to a list.

### Fields without `to`

A field without `to` returns any value. The function can return the value directly, and TypeScript infers its type. A component is such a field. This one returns a string. It selects the name of the owner with `when Some`, because a pet can be without an owner. [Enums and `match`](./match.md#when) explains `when`.

```ts title="src/pets/greeting.ts"
import { iso } from '../__isograph/iso';

export const greeting = iso(`
  field Pet.greeting {
    name
    owner {
      when Some {
        name
      }
    }
  }
`)(({ data }) => {
  const { name, owner } = data.getUnsafe();
  return owner.Some == null
    ? `Hello, ${name}`
    : `Hello, ${name}. Is ${owner.Some.name} with you?`;
});
```

A selection cannot have braces after such a field, because Isograph does not know its type.

### Fields with a cleanup

Some values have to be cleaned up: a request, a timer, a subscription. Such a field declares `@disposable`, and its function returns a pair of the value and a cleanup function:

```ts title="src/pets/TabTitle.ts"
import { iso } from '../__isograph/iso';

export const TabTitle = iso(`
  field Pet.TabTitle @disposable {
    name
  }
`)(({ data }) => {
  const previous = document.title;
  document.title = data.getUnsafe().name;
  return [
    null,
    () => {
      document.title = previous;
    },
  ];
});
```

`field Pet.TabTitle` sets the title of the browser tab for as long as the field exists. A page selects `TabTitle` and does not have to read its value. The cleanup runs when the page is cleaned up. Isograph cleans up fields in the reverse of the order in which it constructed them.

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
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';

export const total = iso(`
  field<T> Page<T>.total to Number
`)(({ self }) => applyDirectly(self.total));

export const names = iso(`
  field Page<Pet>.names
`)(({ self }) => self.items.map((pet) => pet.name));
```

- `field<T> Page<T>.total` is on every `Page`. The `<T>` after `field` declares the type parameter.
- `field Page<Pet>.names` is only on a `Page<Pet>`, so its function knows that each item is a pet.
- `field<T> T.describe` would be on every type.

[Pagination](./pagination.md#the-types) uses type parameters for a list that loads page by page.

## Rules for selections

- A selection can have an alias: `photo: photoUrl` returns the value under the key `photo`.
- Two selections in one selection set cannot have the same key. Give one of them an alias.
- The order of the selections has no meaning.
- `contact: { owner, name }` groups fields of the same record under one key.
- Two fields of one type cannot have names that differ only in case, such as `Pet.card` and `Pet.Card`. The same holds for the names of two types.
