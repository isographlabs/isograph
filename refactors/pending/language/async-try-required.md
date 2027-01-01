# `async`, `try` and `required` in selection sets

This doc states how a field declares that its value can be pending, failed, missing or a list, and how the keywords `async`, `try` and `required` in front of a selection set remove these layers from what the reader gets. Nothing in this doc is built.

## The fields of the examples

The examples use these fields. The type after the arrow is the declared type of the field.

```text
// The GraphQL plugin declares these.
Root.pet(id: String)  ->  Async<Result<Option<Pet>>>
Root.pets             ->  Async<Result<Array<Pet>>>
Pet.name              ->  Async<Result<String>>
Pet.age               ->  Async<Result<Number>>
Pet.tagline           ->  Async<Result<Option<String>>>
Pet.tags              ->  Async<Result<Array<Option<String>>>>
Pet.owner             ->  Async<Result<Option<Owner>>>
Pet.stay              ->  Async<Result<Stay>>
Pet.history           ->  Async<Result<History>>
History.visits        ->  Async<Result<Number>>
Owner.phone           ->  Async<Result<String>>
Owner.pets            ->  Async<Result<Option<Array<Option<Pet>>>>>
Kennel.number         ->  Async<Result<Number>>

// The project declares these. Their functions call a REST API.
Root.settings         ->  Async<Settings>
Settings.theme        ->  Async<String>
Root.fooRest          ->  Async<Foo>
Foo.barRest           ->  Result<Option<String>>
Pet.chart             ->  Async<Result<Chart>>
Chart.weight          ->  Number
Pet.records           ->  Result<Async<Records>>
Records.lastVisit     ->  Async<Result<String>>
Pet.microchip         ->  Option<Async<String>>
Pet.passport          ->  Option<Result<Passport>>
Passport.visa         ->  Option<String>
Root.admin            ->  Access<Root>
```

The project also declares two enums:

```iso
enum Stay {
  AtHome
  Boarding(Kennel)
}

enum Access<T> {
  Denied
  Granted(T)
}
```

## Types

### A declared type

Every field has a declared type. A declared type is a named type inside any number of layers. A layer is an enum or `Array`, applied to a type argument, as in `Option<Pet>`. The named type is the type inside all layers. The layers stand in any order.

```text
String                                       // no layer, the named type is String
Async<Result<String>>                        // two layers, the named type is String
Async<Result<Stay>>                          // two layers, the named type is the enum Stay
Result<Async<Records>>                       // two layers, the named type is Records
Access<Root>                                 // one layer, the named type is Root
Async<Result<Option<Array<Option<Pet>>>>>    // five layers, the named type is Pet
```

An enum without a type argument, such as `Stay`, is a named type and not a layer.

### The built-in enums

The built-in enums for layers are `Async<T>`, `Result<T>` and `Option<T>`.

- `Async<T>` is `Pending`, or `Ready` with a value of type `T`.
- `Result<T>` is `Ok` with a value of type `T`, or `Err` with the error. `Result` has one type parameter. The error has the type `unknown`.
- `Option<T>` is `Some` with a value of type `T`, or `None`.

`built_ins.iso` declares `Async` next to the others:

```iso
enum Async<T> @readonly @description(
  "A value that can be pending. It is `Pending`, or `Ready` with a value of type `T`."
) {
  Pending
  Ready(T)
}
```

In TypeScript, a value of an enum has a `kind` and a `value`, as every enum value has today:

```ts
type Async<T> =
  | { kind: 'Async.Pending'; value: null }
  | { kind: 'Async.Ready'; value: T };

type Result<T> =
  | { kind: 'Result.Err'; value: unknown }
  | { kind: 'Result.Ok'; value: T };

type Option<T> =
  | { kind: 'Option.None'; value: null }
  | { kind: 'Option.Some'; value: T };
```

In each of the three enums, one variant holds the value of type `T`: `Ready`, `Ok` and `Some`. The other variant holds no such value: `Pending`, `Err` and `None`.

`Async<Result<T>>` takes the place of `PromiseWrapper` in what a field returns. No field returns a `PromiseWrapper`.

### Lists

`Array<T>` is a built-in entity, and it is a layer. No syntax in this doc is specific to lists.

### Other enums

A project or a plugin declares other enums, such as `Stay` and `Access<T>`. `match` and `when` work on every enum.

### What can be gone through

Every enum with a type argument, and `Array`, can be gone through to its type argument. Nothing is declared for this. It also holds for an enum that a project or a plugin declares, such as `Access<T>`.

### The three keywords

Three enums have a keyword.

- `Async` has the keyword `async`.
- `Result` has the keyword `try`.
- `Option` has the keyword `required`.

No other enum has a keyword.

### Opaque values

A field can declare its value opaque. No keyword, no name, no `match` and no `when` acts on an opaque value or goes into it. The reader gets the value as the function returned it. A field whose function returns a structure of its own, or a cell that a component writes to, declares its value opaque. The syntax for this declaration is not designed.

## `data`

The `data` of every field is one `ReadonlyCell` around the object of the field's selection set. Any change of a value inside the selection set gives a new object in this cell. A change from `Pending` to `Ready` is such a change. A change is in no declared type and has no syntax.

```tsx
import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard async* try* {
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const { name, age, tagline } = card.value.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        <small>Age: {age}</small>
        {tagline.kind === 'Option.Some' ? <span>{tagline.value}</span> : null}
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<Result<{ name: string; age: number; tagline: Option<string> }>>
>;
```

The cell holds these objects over time. The component renders once for each of them.

```ts
// before the response
{ kind: 'Async.Pending', value: null }

// the response arrived
{
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: { name: 'Makayla', age: 4, tagline: { kind: 'Option.None', value: null } },
  },
}

// a later write to the store gave the pet a tagline
{
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: { name: 'Makayla', age: 4, tagline: { kind: 'Option.Some', value: 'Naps first.' } },
  },
}
```

The component never holds a promise, and it subscribes to nothing except `data`.

## Fields

A field has a parent type, a name, parameters, a declared type, a selection set and a function. Every field declares its type with its layers.

- A linked client field writes the type after `to`.
- A scalar client field declares its layers too. The syntax for this is not designed.
- A plugin declares the same facts through its API. The rules in this doc do not distinguish a field of a plugin from a field of the project.

```ts
export const settings = iso(`
  field Root.settings to Async<Settings>
`)(() => …);

export const chart = iso(`
  field Pet.chart to Async<Result<Chart>>
`)(({ self }) => …);
```

Every field of the GraphQL plugin has the type `Async<Result<T>>`, or `Async<Result<Option<T>>>` where the GraphQL type can be null. A field that calls a REST API declares what holds for it. `Root.settings` cannot fail in the model of its author, so its type is `Async<Settings>`.

The function of a field returns a value of the declared type, or a cell that holds such a value. If the function returns a cell, the framework subscribes to the cell, and each change of the cell gives a new object in the `data` of every field that selects it.

```ts
// what the function of `Root.settings` returns
ReadonlyCell<Async<Settings>>

// the values of that cell over time
{ kind: 'Async.Pending', value: null }
{ kind: 'Async.Ready', value: settings }
```

The function runs once for each construction of the field. A later value reaches the readers through the cell, without a second call of the function.

## The type of a selection set

A selection set has one type. This type is a tree of objects, enums and lists.

- The selection set is an object with one key for each selection.
- For a selection, the reader gets a value of the field's declared type, with the object of the selection's braces in place of the named type. Every layer of the field stays around that object.

The braces of a field are on the named type, whatever layers are around it. Nothing is written to get through a layer.

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) {
    pet(id) {
      name
      tags
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  pet: Async<
    Result<
      Option<{
        name: Async<Result<string>>;
        tags: Async<Result<ReadonlyArray<Option<string>>>>;
      }>
    >
  >;
}>;
```

`pet` has the type `Async<Result<Option<Pet>>>`. The braces `{ name tags }` are on `Pet`, and their object takes the place of `Pet`. In this tree, a layer of a field's own type and a layer of a field further down are both layers of the tree, and nothing distinguishes them.

A layer leaves the tree in one of three ways, and otherwise it stays where it is.

- A starred keyword removes every layer of its enum.
- A name removes the one layer that it is for.
- A `match` handles one layer at its field.

## Blocks and keywords

A block is a selection set with keywords in front of it. The keywords are `async`, `try` and `required`. Each keyword puts one layer around the object of the block.

- `async` puts an `Async` around the object of the block.
- `try` puts a `Result` around the object of the block.
- `required` puts an `Option` around the object of the block.

### The two forms of a keyword

A keyword either has a star or introduces a name.

```text
async*        async(*name) =>
try*          try(*name) =>
required*     required(*name) =>
```

- A starred keyword removes layers from every selection in the block.
- A keyword that introduces a name is followed by `=>`. It removes a layer only from a selection that has its name in front of the field. The author chooses the name. This doc uses `*await` for `async`, `*catch` for `try` and `*nonNull` for `required`.

A block can have several keywords. The layers of the block nest in the written order, with the first keyword outside. A block can mix starred keywords and keywords that introduce a name.

```text
async* { … }                                    // Async<{ … }>
async* try* { … }                               // Async<Result<{ … }>>
try* async* { … }                               // Result<Async<{ … }>>
async* try* required* { … }                     // Async<Result<Option<{ … }>>>
async(*await) => { … }                          // Async<{ … }>
async(*await) => try(*catch) => { … }           // Async<Result<{ … }>>
async* try* required(*nonNull) => { … }         // Async<Result<Option<{ … }>>>
```

### The two places of a block

A block stands after an alias inside a selection set. The alias is required there, because the value of the block needs a key in the object of the enclosing selection set. The value of the block is at that alias, and its selections are on the current record.

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) {
    card: async* try* {
      pet(id) {
        name
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  card: Async<Result<{ pet: Option<{ name: string }> }>>;
}>;
```

A block also stands directly on a field. The keywords come after the parameters and the `to` of the declaration, and before the braces. No alias is written there, because the block is the whole selection set of the field. The value of the block is the object in `data`.

```text
field Pet.PetCard async* try* { … }
field Root.favoritePet(id: String) to Pet async* try* { … }
field Pet.PetCard async(*await) => try(*catch) => { … }
```

```ts
data: ReadonlyCell<Async<Result<{ … }>>>;
```

## A starred keyword

A starred keyword removes every layer of its enum from the tree of its selection set, and puts one such layer around the block. It removes these layers at any depth of the selections and at any depth of the types. It goes through every other enum and through every list on the way.

The selection set of `PetPage` above has this type with `required*`:

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) required* {
    pet(id) {
      name
      tags
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Option<{
    pet: Async<
      Result<{
        name: Async<Result<string>>;
        tags: Async<Result<ReadonlyArray<string>>>;
      }>
    >;
  }>
>;
```

`required*` removed the `Option` of `pet`, which is inside an `Async` and a `Result`, and the `Option` of each item of `tags`, which is inside an `Async`, a `Result` and a list.

With `async* try* required*`, no layer of the three enums is left in the tree:

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) async* try* required* {
    pet(id) {
      name
      tags
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<{ pet: { name: string; tags: ReadonlyArray<string> } }>>>
>;
```

### What the reader gets at a field

Under `async* try*`, a field with the type on the left gives the reader the type on the right. `{ … }` is the object of the field's braces.

```text
Async<Result<T>>                              T
Result<Async<T>>                              T
Option<Async<Result<T>>>                      Option<T>
Array<Async<Result<T>>>                       Array<T>
Async<Result<Async<Result<T>>>>               T
Access<Async<T>>                              Access<T>
Async<Result<Option<Array<Option<Pet>>>>>     Option<Array<Option<{ … }>>>
```

The position of a layer in the type has no effect. `Pet.records` has the `Result` outside the `Async`, and both are removed:

```ts
export const Paperwork = iso(`
  field Pet.Paperwork async* try* {
    records {
      lastVisit
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ records: { lastVisit: string } }>>>;
```

Several layers of the same enum in one type are all removed, and they give the block one layer. Under `required*`, a field of the type `Option<Option<T>>` gives the reader `T`, and the block is `Option<{ … }>`. `Owner.pets` has one `Option` around the list and one `Option` around each item:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required* {
    pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<{ pets: ReadonlyArray<{ name: string }> }>>>
>;
```

The block is `None` if the owner has no list, and it is `None` if one item of the list is `None`.

A second starred keyword of the same kind in the same block finds no layer. In `required* required* { … }`, the first keyword removes every `Option`, and the layer of the second keyword is always `Some`.

### Where the removal ends

A starred keyword does not remove a layer from three places.

It does not go into a nested `fn`:

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) async* try* {
    pet(id) {
      name
    }
    loadPets: fn() => {
      pets {
        name
      }
    }
  }
`)(({ data }) => …);
```

The keywords remove the layers of `pet` and of the `name` below it. They remove nothing from `pets` or from the `name` below `pets`. In the value of a call of `loadPets`, these two selections keep their layers:

```ts
pets: Async<Result<ReadonlyArray<{ name: Async<Result<string>> }>>>;
```

A name of an enclosing block in a nested `fn` is an error:

```ts
export const PetPage = iso(`
  field Root.PetPage async(*await) => {
    loadPets: fn() => {
      *await pets {
        name
      }
    }
  }
`)(({ data }) => …);
```

It does not go into an opaque value.

It does not go into a block inside its block that has the same keyword. That block removes the layers of its own selections. A keyword that the inner block does not have still goes into it.

```ts
export const PetProfile = iso(`
  field Pet.PetProfile async* try* {
    name
    later: async* {
      tagline
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<{ name: string; later: Async<{ tagline: Option<string> }> }>>
>;
```

`later` has `async`, so it removes the `Async` of `tagline`, and the `async*` of the field does not. `later` has no `try`, so the `try*` of the field removes the `Result` of `tagline`. Nothing removes the `Option` of `tagline`.

## Names

A name is an identifier with `*` in front of it. Names stand before the field of a selection. `*_` can stand in the place of a name.

```text
alias: *name *_ *name field(arguments) { selections }
```

The entries before a field match the enums among the layers that are left at the field, one for one, from the outside in. The entry nearest to the field is for the outermost of these enums, and the next entry is for the enum inside that one.

- The layers that are left at the field are the layers of its declared type without those that a starred keyword removes. The section `Which block removes a layer` says which starred keyword removes which layer.
- No entry is for a list. Nothing is written for it. One entry can be for a layer around a list, and the next entry for a layer around each item.
- A name removes the layer that it is for. That layer must be of the enum of the keyword that introduced the name: an `Async` for `async`, a `Result` for `try` and an `Option` for `required`. The layer goes to the keyword that introduced the name, so with two `async` blocks around a selection, the name decides which block gets the layer.
- `*_` removes nothing. The layer that it is for stays at the field. `*_` can be for a layer of any enum. No keyword can introduce the name `_`.
- The entries end at the last layer that a name removes. Every layer inside that one stays at the field, and nothing is written for it.
- A name does not act on the selections in the braces of its field.

```ts
export const PetCard = iso(`
  field Pet.PetCard async(*await) => try(*catch) => {
    *catch *await name
    *catch *await age
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ name: string; age: number }>>>;
```

`name` has the type `Async<Result<String>>`. `*await` is nearest to the field, so it is for the `Async`, and `*catch` is for the `Result`.

The order of the entries follows the type. `*await *catch name` is an error. The entry nearest to the field is then a name of `try`, and the outermost layer of `name` is an `Async`.

A field keeps every layer that no name removes:

```ts
export const PetCard = iso(`
  field Pet.PetCard async(*await) => {
    *await name
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ name: Result<string> }>>;
```

The entries end at `*await`. The `Result` is inside the `Async`, so it stays, and nothing is written for it.

`*_` is for a layer that stays while a name removes a layer inside it. `Pet.microchip` has the type `Option<Async<String>>`:

```ts
export const Microchip = iso(`
  field Pet.Microchip async(*await) => {
    *await *_ microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ microchip: Option<string> }>>;
```

`*_` is nearest to the field, so it is for the `Option`, which stays. `*await` is for the `Async` inside it.

A name is an error if the layer that it is for is of another enum. An entry is an error if no layer is left for it. In this field, `name` has no `Option`, and the layer that `*nonNull` is for is an `Async`:

```ts
export const PetCard = iso(`
  field Pet.PetCard required(*nonNull) => {
    *nonNull name
  }
`)(({ data }) => …);
```

### One layer of several

`Owner.pets` has the type `Async<Result<Option<Array<Option<Pet>>>>>`. One `Option` is outside the list, and one `Option` is around each item. Under `async* try*`, these two and the list are the layers that are left at `pets`. The entry nearest to the field is for the `Option` around the list, and the next entry is for the `Option` around each item. No entry is for the list between them.

This field removes the outer `Option` alone:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    *nonNull pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<{ pets: ReadonlyArray<Option<{ name: string }>> }>>>
>;
```

The block is `None` if the owner has no list. An item that is `None` stays `None` in the array.

This field removes the `Option` of each item alone. `*_` is for the `Option` around the list, which stays:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    *nonNull *_ pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<{ pets: Option<ReadonlyArray<{ name: string }>> }>>>
>;
```

The block is `None` if the owner has a list and one item of it is `None`. If the owner has no list, `pets` is `None`, and the block is `Some`.

The same name at two entries removes two layers, and both go to the one layer of its keyword:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    *nonNull *nonNull pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<{ pets: ReadonlyArray<{ name: string }> }>>>
>;
```

With two `required` keywords, each `Option` goes to a layer of its own, and the two layers of the block say which one was `None`. `*outer` is nearest to the field, so it is for the `Option` around the list, and `*inner` is for the `Option` around each item:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*outer) => required(*inner) => {
    *inner *outer pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<Option<Option<{ pets: ReadonlyArray<{ name: string }> }>>>>
>;
```

```ts
// the owner has no list
{ kind: 'Option.None', value: null }

// the owner has a list, and one item is None
{ kind: 'Option.Some', value: { kind: 'Option.None', value: null } }

// the owner has a list, and every item is Some
{
  kind: 'Option.Some',
  value: { kind: 'Option.Some', value: { pets: [{ name: 'Henry' }, { name: 'Kiki' }] } },
}
```

These three values are the `Option<Option<…>>` inside the `Async` and the `Result` of `data`.

### One layer stays at its field

A field without a name keeps its layers. In this field, the block waits for `name`, and it does not wait for `chart`:

```ts
export const PetCard = iso(`
  field Pet.PetCard async(*await) => try(*catch) => {
    *catch *await name
    chart {
      weight
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<{ name: string; chart: Async<Result<{ weight: number }>> }>>
>;
```

## Which block removes a layer

Several blocks can be around one selection, and more than one of them can have a keyword of the same kind. Every layer is removed at most once, and it goes to exactly one block. Four rules decide which block that is.

1. The layer that a name removes goes to the keyword that introduced the name, also when a nearer block has a keyword of the same kind that introduces a name.
2. For every other layer, only the nearest block around the selection that has a keyword of that kind counts. If that keyword is starred, it removes the layer. The layer is then not left at its field. A name of a keyword of the same kind from a block further out cannot remove it, and that name is an error there. If that keyword introduces a name, the layer stays at its field, and a starred keyword of a block further out does not remove it.
3. Keywords of different kinds never compete, because each removes only the layers of its own enum.
4. The layer that a keyword puts around its block stays at that block. No keyword of a block further out removes it.

In this field, the field and `withOwner` both have `required*`:

```ts
export const PetContact = iso(`
  field Pet.PetContact async* try* required* {
    tagline
    withOwner: required* {
      owner {
        phone
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<
      Option<{
        tagline: string;
        withOwner: Option<{ owner: { phone: string } }>;
      }>
    >
  >
>;
```

- `tagline` is outside `withOwner`, so its `Option` goes to the field.
- `owner` is inside `withOwner`, so its `Option` goes to `withOwner`. The `required*` of the field removes nothing from inside `withOwner`.
- The `Option` around `withOwner` is the layer of that block. It stays at `withOwner`, and the `required*` of the field does not remove it.

```ts
// tagline is None
{ kind: 'Option.None', value: null }

// tagline is Some, owner is None
{
  kind: 'Option.Some',
  value: { tagline: 'Naps first.', withOwner: { kind: 'Option.None', value: null } },
}
```

These two values are the `Option` inside the `Async` and the `Result` of `data`. A pet without an owner makes `withOwner` `None`, and the field stays `Some`.

In this field, both the field and `contact` have `required`, and `contact` introduces a name:

```ts
export const PetContact = iso(`
  field Pet.PetContact async* try* required* {
    tagline
    contact: required(*nonNull) => {
      tagline
      *nonNull owner {
        phone
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<
      Option<{
        tagline: string;
        contact: Option<{
          tagline: Option<string>;
          owner: { phone: string };
        }>;
      }>
    >
  >
>;
```

- The first `tagline` is outside `contact`. The nearest block with `required` is the field, and its keyword is starred, so the `Option` goes to the field.
- `owner` has the name `*nonNull`, so its `Option` goes to `contact`.
- The second `tagline` is inside `contact` and has no name. The nearest block with `required` is `contact`, and its keyword introduces a name, so the `Option` stays. The `required*` of the field does not remove it.
- `contact` has neither `async` nor `try`, so the keywords of the field remove every `Async` and every `Result` inside it.

In this field, both the field and `later` have an `async` that introduces a name, and a name of the field moves a layer past the nearer block:

```ts
export const PetProfile = iso(`
  field Pet.PetProfile async(*await) => try* {
    *await name
    later: async(*awaitLater) => {
      *awaitLater tagline
      *await age
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      name: string;
      later: Async<{ tagline: Option<string>; age: number }>;
    }>
  >
>;
```

- `later` has no `try`, so the `try*` of the field removes the `Result` of `tagline` and of `age`. The outermost layer that is left at each of them is its `Async`.
- `age` is inside `later`, and it has the name of the field's `async`. Its `Async` goes to the field, so the field waits for `age`, and `later` does not.
- `tagline` has the name of the `async` of `later`, so its `Async` goes to `later`. Nothing removes its `Option`.

If `later` had `async*` instead, that keyword would remove the `Async` of `age`, and `*await age` would be an error.

## The value of a block

Each keyword of a block is one layer of the block. The value of that layer follows from the layers that the keyword removed.

- If a removed layer exists and is `Pending`, `Err` or `None`, the layer of the block has that variant.
- Otherwise the layer of the block is `Ready`, `Ok` or `Some`. Its payload is what the later keywords of the block and the selection set give.
- A layer that is inside a `Pending`, an `Err` or a `None` does not exist. For `name: Async<Result<String>>`, there is no `Result` while the `Async` is `Pending`.

The same rule holds for all three keywords. No enum has a rule of its own.

- An `async` layer is `Pending` while one `Async` that it removed is `Pending`. Otherwise it is `Ready`.
- A `try` layer is `Err` if one `Result` that it removed is `Err`. Otherwise it is `Ok`.
- A `required` layer is `None` if one `Option` that it removed is `None`. Otherwise it is `Some`.

The layer of the first keyword is decided first. The value is computed from the current values each time one of them changes.

### A layer inside another layer

`Pet.microchip` has the type `Option<Async<String>>`. `async*` removes the `Async` from inside the `Option`.

```ts
export const Microchip = iso(`
  field Pet.Microchip async* {
    microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ microchip: Option<string> }>>;
```

```ts
// microchip is None
{ kind: 'Async.Ready', value: { microchip: { kind: 'Option.None', value: null } } }

// microchip is Some with Pending
{ kind: 'Async.Pending', value: null }

// microchip is Some with Ready
{
  kind: 'Async.Ready',
  value: { microchip: { kind: 'Option.Some', value: '985112004531' } },
}
```

While `microchip` is `None`, there is no `Async`, so the block is `Ready`. The `None` is the value of `microchip` as it is.

### A pending part comes before a known error

Under `async* try*`, the `Async` is outside the `Result`. While one part is `Pending`, the block is `Pending`, also when another part has already failed.

```ts
export const Summary = iso(`
  field Pet.Summary async* try* {
    name
    chart {
      weight
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ name: string; chart: { weight: number } }>>>;
```

```ts
// name is Pending, chart is Pending
{ kind: 'Async.Pending', value: null }

// chart is Ready with Err, name is Pending
{ kind: 'Async.Pending', value: null }

// name is Ready with Ok
{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: error } }
```

### The order of the keywords

The order of the keywords decides only how the layers of the block nest. Both orders remove the same layers.

```ts
export const Names = iso(`
  field Pet.Names {
    a: async* try* {
      name
    }
    b: try* async* {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  a: Async<Result<{ name: string }>>;
  b: Result<Async<{ name: string }>>;
}>;
```

```ts
// name is Pending
a: { kind: 'Async.Pending', value: null }
b: { kind: 'Result.Ok', value: { kind: 'Async.Pending', value: null } }

// name is Ready with Err
a: { kind: 'Async.Ready', value: { kind: 'Result.Err', value: error } }
b: { kind: 'Result.Err', value: error }

// name is Ready with Ok
a: { kind: 'Async.Ready', value: { kind: 'Result.Ok', value: { name: 'Mimi' } } }
b: { kind: 'Result.Ok', value: { kind: 'Async.Ready', value: { name: 'Mimi' } } }
```

While `name` is `Pending`, its `Result` does not exist, so the `try` layer of `b` is `Ok`. It becomes `Err` when `name` fails.

### A layer that is left at a field

A layer of a block can be `Ok`, `Some` or `Ready` while a layer that is left at a field is `Pending`, `Err` or `None`. The layer of the block can change when the layer at the field changes.

```ts
export const PetCard = iso(`
  field Pet.PetCard try* {
    name
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Result<{ name: Async<string> }>>;
```

```ts
// name is Pending
{ kind: 'Result.Ok', value: { name: { kind: 'Async.Pending', value: null } } }

// name is Ready with Err
{ kind: 'Result.Err', value: error }

// name is Ready with Ok
{ kind: 'Result.Ok', value: { name: { kind: 'Async.Ready', value: 'Mimi' } } }
```

The same holds for a layer that is left at a field above the removed one. `Pet.passport` has the type `Option<Result<Passport>>`, and `Passport.visa` has the type `Option<String>`.

```ts
export const Travel = iso(`
  field Pet.Travel required* {
    passport {
      visa
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Option<{ passport: Result<{ visa: string }> }>>;
```

```ts
// passport is None
{ kind: 'Option.None', value: null }

// passport is Some with Err
{ kind: 'Option.Some', value: { passport: { kind: 'Result.Err', value: error } } }

// passport is Some with Ok, visa is None
{ kind: 'Option.None', value: null }

// passport is Some with Ok, visa is Some
{
  kind: 'Option.Some',
  value: { passport: { kind: 'Result.Ok', value: { visa: 'EU' } } },
}
```

While `passport` is `Some` with `Err`, `visa` does not exist, so the block is `Some`. With `try* required*`, the `Result` of `passport` is removed as well, and no layer is left at a field.

### A failure goes to the nearest enclosing `try`

A `Result` goes to the nearest enclosing block that has a `try`, also out of an inner block that has only `async`. In `PetProfile` above, the `Result` of `tagline` goes to the field, and the `Async` of `tagline` goes to `later`.

```ts
// name is Ready with Ok, tagline is Pending
{
  kind: 'Async.Ready',
  value: {
    kind: 'Result.Ok',
    value: { name: 'Mimi', later: { kind: 'Async.Pending', value: null } },
  },
}

// tagline is Ready with Err
{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: error } }
```

If `tagline` fails, the whole profile is `Err`. To keep the failure in its part, the inner block gets a `try` of its own:

```text
later: async* try* {
  tagline
}
```

```ts
later: Async<Result<{ tagline: Option<string> }>>;
```

## `match`

`match` stands before the names and the field. It replaces the selection set of the field with one arm for each variant, as today.

```text
alias: match *name *name field(arguments) { arms }
```

Names and starred keywords act first. `match` handles the outermost enum that is left at the field. That enum is a layer, or the named type itself when no layer is left and the named type is an enum. `match` never handles another layer. The reader gets the value at the field, with a `kind` and a `value`. `match` is the one form that handles a layer at its field.

Without a keyword and without a name, `match` is on the field's own outer layer:

```ts
export const FooPanel = iso(`
  field Root.FooPanel {
    match fooRest {
      Pending => {}
      Ready => {
        barRest
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  fooRest:
    | { kind: 'Async.Pending'; value: {} }
    | { kind: 'Async.Ready'; value: { barRest: Result<Option<string>> } };
}>;
```

A name can stand between `match` and the field. Here `*await` removes the `Async` of `chart`, and `match` is on the `Result` that is left:

```ts
export const Weight = iso(`
  field Pet.Weight async(*await) => {
    match *await chart {
      Err => {}
      Ok => {
        weight
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<{
    chart:
      | { kind: 'Result.Err'; value: {} }
      | { kind: 'Result.Ok'; value: { weight: number } };
  }>
>;
```

The block waits for `chart`, and the failure of `chart` is handled at `chart`.

A nested `match` stands directly after `=>`, as today. Without a name, the `Async` of `chart` is handled at the field, and no block waits for it:

```ts
export const Weight = iso(`
  field Pet.Weight {
    match chart {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          weight
        }
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  chart:
    | { kind: 'Async.Pending'; value: {} }
    | {
        kind: 'Async.Ready';
        value:
          | { kind: 'Result.Err'; value: {} }
          | { kind: 'Result.Ok'; value: { weight: number } };
      };
}>;
```

`match` on a layer that is not the outermost one is an error. In this field, the outermost enum of `chart` is an `Async`, and the arms are those of a `Result`:

```ts
export const Weight = iso(`
  field Pet.Weight {
    match chart {
      Err => {}
      Ok => {
        weight
      }
    }
  }
`)(({ data }) => …);
```

Under starred keywords, `match` is on what they left. The selections in the arms are part of the tree, so the starred keywords remove their layers too.

```ts
export const StayNote = iso(`
  field Pet.StayNote async* try* {
    match stay {
      AtHome => {}
      Boarding => {
        number
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      stay:
        | { kind: 'Stay.AtHome'; value: {} }
        | { kind: 'Stay.Boarding'; value: { number: number } };
    }>
  >
>;
```

A `match` on a layer that a keyword removed is an error. In this field, `async*` removed the `Async` of `stay`:

```ts
export const StayNote = iso(`
  field Pet.StayNote async* try* {
    match stay {
      Pending => {}
      Ready => {}
    }
  }
`)(({ data }) => …);
```

An author who handles the `Async` of one field at that field writes `async` with a name, and leaves the name off that field.

## `when`

`when` is one of the selections in the braces of a field, next to the others. The braces are on the named type, so `when` never acts on a layer of the field. `when` works where the named type itself is an enum. The reader gets one key for each `when`, and the key is `null` for another variant, as today.

```ts
export const StayNote = iso(`
  field Pet.StayNote async* try* {
    name
    stay {
      when Boarding {
        number
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<Result<{ name: string; stay: { Boarding: { number: number } | null } }>>
>;
```

`when` on a layer is an error. In this field, the braces of `owner` are on `Owner`, and `Owner` has no variant `Some`:

```ts
export const CallOwner = iso(`
  field Pet.CallOwner async* try* {
    owner {
      when Some {
        phone
      }
    }
  }
`)(({ data }) => …);
```

A field with an `Option` has two forms. The `Option` stays around the object:

```text
owner { phone }
```

```ts
owner: Option<{ phone: string }>;
```

Or `match` handles the `Option` at the field:

```text
match owner {
  None => {}
  Some => { phone }
}
```

```ts
owner:
  | { kind: 'Option.None'; value: {} }
  | { kind: 'Option.Some'; value: { phone: string } };
```

A field that is declared on a layered type, such as `field Option<User>.Profile`, can no longer be selected through a field of the type `Option<User>`, because the braces of that field are on `User`.

## Lists

A selection set after a field with a list applies to each item of the list, as today. The reader gets an array with the object for each item. No `match` and no other syntax is written for a list.

A keyword goes through a list as it goes through an enum. It removes the layer of each item, and the layers of the selections below each item.

```ts
export const PetList = iso(`
  field Root.PetList async* try* {
    pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: string }> }>>>;
```

`pets: Async<Result<Array<Pet>>>` gives its `Async` and its `Result` to the block, and the list stays at the field. `name` exists once for each pet. The block is `Pending` while the `name` of one pet is `Pending`, and it is `Err` if the `name` of one pet is `Err`.

A layer inside the list of a field's own type is removed in the same way:

```ts
export const Tags = iso(`
  field Pet.Tags async* try* required* {
    tags
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<Option<{ tags: ReadonlyArray<string> }>>>>;
```

The block is `None` if one tag is `None`. An empty list has no item and no layer to remove, so the block is `Some` with an empty array.

## The GraphQL case

Every GraphQL field is `Async<Result<T>>` or `Async<Result<Option<T>>>`. `async* try*` removes the `Async` and the `Result` of every field, and the `Option` of a nullable field stays where it is.

### `async* try*`

```tsx
import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard async* try* {
    name
    age
    tagline
    owner {
      phone
    }
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const { name, age, tagline, owner } = card.value.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        <small>Age: {age}</small>
        {tagline.kind === 'Option.Some' ? <span>{tagline.value}</span> : null}
        {owner.kind === 'Option.Some' ? (
          <a href={`tel:${owner.value.phone}`}>Call the owner</a>
        ) : null}
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      name: string;
      age: number;
      tagline: Option<string>;
      owner: Option<{ phone: string }>;
    }>
  >
>;
```

### `async* try* required*`

Every field is required. One `None` anywhere in the selection set makes the whole value `None`.

```tsx
export const PetContact = iso(`
  field Pet.PetContact async* try* required* {
    name
    tagline
    owner {
      phone
    }
  }
`)(({ data }) => {
  return function PetContactComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const pet = card.value.value;
    if (pet.kind === 'Option.None') {
      return <p>This pet has no tagline or no owner.</p>;
    }
    const { name, tagline, owner } = pet.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        <span>{tagline}</span>
        <a href={`tel:${owner.phone}`}>Call the owner</a>
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<Option<{ name: string; tagline: string; owner: { phone: string } }>>
  >
>;
```

### `async* try* required(*nonNull) =>`

Only the selections with `*nonNull` are required.

```tsx
export const PetContact = iso(`
  field Pet.PetContact async* try* required(*nonNull) => {
    name
    tagline
    *nonNull owner {
      phone
    }
  }
`)(({ data }) => {
  return function PetContactComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const pet = card.value.value;
    if (pet.kind === 'Option.None') {
      return <p>This pet has no owner.</p>;
    }
    const { name, tagline, owner } = pet.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        {tagline.kind === 'Option.Some' ? <span>{tagline.value}</span> : null}
        <a href={`tel:${owner.phone}`}>Call the owner</a>
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<
      Option<{
        name: string;
        tagline: Option<string>;
        owner: { phone: string };
      }>
    >
  >
>;
```

The two starred keywords remove the `Async` and the `Result` of `owner`, and `*nonNull` removes its `Option`. `tagline` has no name, so its `Option` stays.

### A `required*` block at an alias

A part of the selection set is required, and its value is at an alias.

```tsx
export const PetCard = iso(`
  field Pet.PetCard async* try* {
    name
    tagline
    withOwner: required* {
      owner {
        phone
      }
    }
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const { name, tagline, withOwner } = card.value.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        {tagline.kind === 'Option.Some' ? <span>{tagline.value}</span> : null}
        {withOwner.kind === 'Option.Some' ? (
          <a href={`tel:${withOwner.value.owner.phone}`}>Call the owner</a>
        ) : null}
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      name: string;
      tagline: Option<string>;
      withOwner: Option<{ owner: { phone: string } }>;
    }>
  >
>;
```

The keywords of the field remove the `Async` and the `Result` of `owner` and of `phone`, because `withOwner` has neither `async` nor `try`. `withOwner` removes the `Option` of `owner`. `tagline` is outside `withOwner`, so its `Option` stays.

### A part that loads later

A block at an alias with `async` and `try` of its own keeps its waiting and its failure apart from the rest of the field.

```tsx
export const PetCard = iso(`
  field Pet.PetCard async* try* {
    name
    later: async* try* {
      history {
        visits
      }
    }
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The pet could not be loaded.</p>;
    }
    const { name, later } = card.value.value;
    return (
      <div className="card">
        <strong>{name}</strong>
        {later.kind === 'Async.Pending' ? (
          <small>Loading the visits</small>
        ) : later.value.kind === 'Result.Err' ? (
          <small>The visits could not be loaded.</small>
        ) : (
          <small>Visits: {later.value.value.history.visits}</small>
        )}
      </div>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      name: string;
      later: Async<Result<{ history: { visits: number } }>>;
    }>
  >
>;
```

The card shows the name when `name` is `Ready`, also while `history` or `visits` is `Pending`.

### GraphQL fields and REST fields in one selection set

The same keywords work for fields with other layers. A keyword removes its layers where they exist, and a field without such a layer is unchanged.

```tsx
export const HomePage = iso(`
  field Root.HomePage(id: String) async* try* {
    settings {
      theme
    }
    pet(id) {
      name
    }
    fooRest {
      barRest
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const page = useCell(data);
    if (page.kind === 'Async.Pending') {
      return <p>Loading</p>;
    }
    if (page.value.kind === 'Result.Err') {
      return <p>The page could not be loaded.</p>;
    }
    const { settings, pet, fooRest } = page.value.value;
    return (
      <main className={settings.theme}>
        <h1>{pet.kind === 'Option.Some' ? pet.value.name : 'No pet'}</h1>
        {fooRest.barRest.kind === 'Option.Some' ? (
          <p>{fooRest.barRest.value}</p>
        ) : null}
      </main>
    );
  };
});
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      settings: { theme: string };
      pet: Option<{ name: string }>;
      fooRest: { barRest: Option<string> };
    }>
  >
>;
```

- `settings: Async<Settings>` and `theme: Async<String>` give their `Async` to the block. They have no `Result`.
- `pet: Async<Result<Option<Pet>>>` gives its `Async` and its `Result` to the block. The `Option` stays around `{ name }`.
- `fooRest: Async<Foo>` gives its `Async` to the block.
- `barRest: Result<Option<String>>` gives its `Result` to the block. It has no `Async`. The `Option` stays.

## How the compiler computes a type

A declared type is a named entity applied to type arguments. The compiler removes the layers of a keyword with a walk over the type arguments. The walk drops each application of the keyword's enum and keeps everything else.

```text
// Option<Array<Option<Pet>>>
Option
  Array
    Option
      Pet

// after the walk for required*: Array<Pet>
Array
  Pet
```

- The walk continues through an enum and through `Array`, into each type argument.
- The walk ends at a struct, at an opaque entity and at the named type.
- The walk never reads the variants of an enum.

The compiler then puts the object of the braces in place of the named type, and does the same walk for each selection in those braces. The entries before a field are matched against the applications that are left after these walks, from the outside in, without `Array`. A name drops the application that it is matched with, and `*_` drops none.

## Run time

### What is constructed

Nesting alone decides what is constructed, and when.

- All selections on one record are constructed together. The value of one selection never delays or prevents the construction of another selection on the same record. The requests of these selections therefore run in parallel.
- What is below a field is constructed only for the current variant of each of its layers. Below a value that is `Pending`, `Err` or `None`, the selection set of the field is not constructed, because there is no record to construct it on. The arms of a `match` and the selections under a `when` are constructed only for the current variant, as today.
- When a value changes its variant, what was constructed for the old variant is cleaned up, and what belongs to the new variant is constructed.

In `HomePage` above, `settings`, `pet` and `fooRest` are on the same record, so their three requests start at the same time. `theme` is below `settings`, so it is constructed when `settings` is `Ready`. If `pet` fails, `settings` and `fooRest` are constructed all the same.

### What the reader gets

Keywords, names, `match` and `when` decide only what the reader gets. They never change what is constructed or when. In a `try*` block with two selections, the second one is constructed also when the first one is `Err`, and the block is `Err`.

When a value changes, the cell in `data` holds a new object. The functions of the fields that are already constructed do not run again.

### One selection waits for another

A selection is constructed after another selection only if it is written below it. A guard is a linked client field from a type to the same type, inside an enum. The guarded selections stand below the guard.

```ts
export const admin = iso(`
  field Root.admin to Access<Root>
`)(() => …);
```

The function of `admin` returns `Granted` with the record that it is on, or `Denied`.

```ts
export const AdminPage = iso(`
  field Root.AdminPage async* try* {
    match admin {
      Denied => {}
      Granted => {
        settings {
          theme
        }
        pets {
          name
        }
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      admin:
        | { kind: 'Access.Denied'; value: {} }
        | {
            kind: 'Access.Granted';
            value: {
              settings: { theme: string };
              pets: ReadonlyArray<{ name: string }>;
            };
          };
    }>
  >
>;
```

`settings` and `pets` are below `admin`. They are constructed only when `admin` is `Granted`, so no request for them is sent before that. The keywords of the field go through `Access` and remove the layers of `settings`, `theme`, `pets` and `name`. A guard of the type `Async<Access<Root>>` makes everything below it wait for the answer.

Without a `match`, the `Access` stays around the object of the braces:

```text
admin {
  settings {
    theme
  }
}
```

```ts
admin: Access<{ settings: { theme: string } }>;
```

## Hover

The editor shows what a keyword does on hover.

Hover on a keyword of a block shows the type of the block twice: without this keyword, and as the block is written. Both types have the other keywords of the block applied, so the difference between them is what this keyword removes and the layer that it puts around the block.

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) async* try* required* {
    pet(id) {
      name
      tags
    }
  }
`)(({ data }) => …);
```

Hover on `required*` shows:

```ts
// without required*
Async<
  Result<{
    pet: Option<{ name: string; tags: ReadonlyArray<Option<string>> }>;
  }>
>;

// with required*
Async<Result<Option<{ pet: { name: string; tags: ReadonlyArray<string> } }>>>;
```

Hover on `async*` in the same field shows:

```ts
// without async*
Result<
  Option<{
    pet: Async<{ name: Async<string>; tags: Async<ReadonlyArray<string>> }>;
  }>
>;

// with async*
Async<Result<Option<{ pet: { name: string; tags: ReadonlyArray<string> } }>>>;
```

A keyword that introduces a name has the same hover. The type with the keyword depends on the selections that have its name.

Hover on a name before a field shows the type that the reader gets at that field twice: without this name, and with it.

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    *nonNull pets {
      name
    }
  }
`)(({ data }) => …);
```

Hover on `*nonNull` before `pets` shows:

```ts
// without *nonNull
pets: Option<ReadonlyArray<Option<{ name: string }>>>;

// with *nonNull
pets: ReadonlyArray<Option<{ name: string }>>;
```

## Quick fixes

The language server offers a quick fix where a block can be written in a shorter form that gives the reader the same type and the same values.

### A name that removes everything

A keyword that introduces a name does the same as its starred form if its name removes every layer of the keyword's enum in the block. The quick fix replaces the keyword with its starred form and deletes the names.

In this field, `owner` has the only `Option` of the selection set, and the name removes it:

```ts
export const CallOwner = iso(`
  field Pet.CallOwner async* try* required(*nonNull) => {
    *nonNull owner {
      phone
    }
  }
`)(({ data }) => …);
```

The quick fix gives:

```ts
export const CallOwner = iso(`
  field Pet.CallOwner async* try* required* {
    owner {
      phone
    }
  }
`)(({ data }) => …);
```

Both forms have this type:

```ts
data: ReadonlyCell<Async<Result<Option<{ owner: { phone: string } }>>>>;
```

No quick fix is offered for `PetContact` above. There `tagline` has an `Option` without the name, so the starred form would remove one more layer.

### A keyword that removes nothing

A keyword removes nothing in three cases. In each of them the layer that the keyword puts around the block is always `Ready`, `Ok` or `Some`, and the quick fix deletes the keyword.

- A starred keyword whose enum is nowhere in the tree of its block.
- A keyword that introduces a name, where no selection has the name.
- The second of two starred keywords of the same kind in one block.

In this field, no selection has an `Option`:

```ts
export const PetCard = iso(`
  field Pet.PetCard async* try* required* {
    name
    age
  }
`)(({ data }) => …);
```

The quick fix gives:

```ts
export const PetCard = iso(`
  field Pet.PetCard async* try* {
    name
    age
  }
`)(({ data }) => …);
```

```ts
// before the quick fix
data: ReadonlyCell<Async<Result<Option<{ name: string; age: number }>>>>;

// after the quick fix
data: ReadonlyCell<Async<Result<{ name: string; age: number }>>>;
```

This quick fix changes the type, because it takes away a layer that is always `Some`. The component has to stop reading through that layer.

## What changes in the language and the run time

- `Result<T, E>` becomes `Result<T>`.
- `built_ins.iso` declares `Async<T>`.
- `*` becomes a token of the iso parser.
- A selection can have names before the field.
- `*_` before a field marks a layer that stays at the field.
- A selection set can have keywords in front of it, after an alias and in a field declaration.
- `async`, `try` and `required` are keywords.
- No field returns a `PromiseWrapper`. A field that loads data has a type with `Async`, and one that can fail has a type with `Result`.
- The framework subscribes to a cell that the function of a field returns.
- The object in `data` can change without a second call of a function.
- The braces after a field with a layer are on the named type. `owner { when Some { phone } }` becomes `owner { phone }` or a `match`.
- A field that is declared on a layered type cannot be selected through a field of that type.
- Hover on a keyword shows the type of its block without the keyword and with it. Hover on a name shows the same for its field.
- The language server offers a quick fix for a keyword with a name that does the same as its starred form, and for a keyword that removes nothing.

## Not decided

- No syntax declares a value opaque yet.
- No syntax declares the layers of a scalar client field yet.
- It is not decided whether the keywords can stand on a `fn`, and whether a call of a `fn` returns a cell.
- It is not decided which error a `try` layer has when two of the `Result`s that it removed are `Err`.
- An enum that a project or a plugin declares has no keyword yet.
- It is not decided whether a `*_` furthest from the field is an error. The layer that it is for stays without it.
- It is not decided whether an enum without a keyword, such as `Access`, gets an entry. As the rule stands, it does, and it needs `*_` when a name is for a layer inside it.
