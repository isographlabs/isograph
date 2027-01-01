# Enum layers in selection sets

This doc states how a field declares that its value can be pending, failed, missing, a list or a cell, and how `Cell`, `Async`, `Result` or `Option` in front of a selection set removes these layers from what the reader gets at the fields. Only the syntax in front of a selection set and before a field is built, as [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) says. [enum-block-prs.md](./enum-block-prs.md) lists the PRs that build it.

## The fields of the examples

The type after the arrow is the declared type of the field.

```text
// The GraphQL plugin declares these.
Root.pet(id: String)  ->  Cell<Async<Result<Option<Pet>>>>
Root.pets             ->  Cell<Async<Result<Array<Pet>>>>
Pet.name              ->  Cell<Async<Result<String>>>
Pet.age               ->  Cell<Async<Result<Number>>>
Pet.tagline           ->  Cell<Async<Result<Option<String>>>>
Pet.tags              ->  Cell<Async<Result<Array<Option<String>>>>>
Pet.owner             ->  Cell<Async<Result<Option<Owner>>>>
Pet.stay              ->  Cell<Async<Result<Stay>>>
Owner.phone           ->  Cell<Async<Result<String>>>
Owner.pets            ->  Cell<Async<Result<Option<Array<Option<Pet>>>>>>
Kennel.number         ->  Cell<Async<Result<Number>>>

// The project declares these. Their functions call a REST API.
Root.settings         ->  Cell<Async<Settings>>
Settings.theme        ->  Cell<Async<String>>
Pet.chart             ->  Cell<Async<Result<Chart>>>
Chart.weight          ->  Number
Pet.microchip         ->  Option<Cell<Async<String>>>
Root.admin            ->  Access<Root>
```

Each field whose value arrives later or changes has a `Cell` around the part that changes. Every field of the GraphQL plugin has one at the outside ([declared-type-of-a-field.md](./declared-type-of-a-field.md#the-fields-of-the-graphql-plugin)).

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

A declared type is a named type inside any number of layers. A layer is an enum, `Array` or `Cell`, applied to a type argument, as in `Option<Pet>`. The layers stand in any order. `Async<Result<Option<Array<Option<Pet>>>>>` has five layers, and its named type is `Pet`. An enum without a type argument, such as `Stay`, is a named type and not a layer.

The built-in enums for layers are `Async<T>`, `Result<T>` and `Option<T>`. `Result` has one type parameter, and `Err` holds no value. `built_ins.iso` declares `Async` next to the others:

```iso
enum Async<T> @readonly @description(
  "A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending`."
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
  | { kind: 'Result.Err'; value: null }
  | { kind: 'Result.Ok'; value: T };

type Option<T> =
  | { kind: 'Option.None'; value: null }
  | { kind: 'Option.Some'; value: T };
```

- `Ready`, `Ok` and `Some` hold the value of type `T`. `Pending`, `Err` and `None` hold no such value.
- `Async<Result<T>>` takes the place of `PromiseWrapper`. No field returns a `PromiseWrapper`.
- `Array<T>` is a built-in entity, and it is a layer.
- `Cell<T>` is a built-in entity, and it is a layer. The function of a field returns a `ReadonlyCell` at its position in the type after `to` ([declared-type-of-a-field.md](./declared-type-of-a-field.md)).
- Every enum with a type argument, `Array` and `Cell` can be gone through to its type argument. Nothing is declared for this. It also holds for an enum that a project or a plugin declares, such as `Access<T>`.
- `match` and `when` work on every enum.
- A field writes `_` for the part of its value that is opaque ([opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md)). Nothing in this doc acts on a `_` or goes into it, and the reader gets the value as the function returned it. A field whose function returns a structure of its own, or a cell that a component writes to, writes `_` for it.

## Fields

Every field declares its type with its layers. A field writes the type after `to`, and a field without `to` has the type `_`. A plugin declares the same facts through its API, and no rule in this doc distinguishes a field of a plugin from a field of the project.

```ts
export const settings = iso(`
  field Root.settings to Cell<Async<Settings>>
`)(() => …);
```

- Every field of the GraphQL plugin has the type `Cell<Async<Result<T>>>`, or `Cell<Async<Result<Option<T>>>>` where the GraphQL type can be null.
- A field that calls a REST API declares what holds for it. `Root.settings` cannot fail in the model of its author, so it has no `Result`.
- The function of a field returns a value of the declared type, with a `ReadonlyCell` exactly where the type has a `Cell`. The function of `Root.settings` returns a `ReadonlyCell<Async<Settings>>`, which holds `Pending` and later `Ready`.
- The framework subscribes to no cell. The function runs once for each construction of the field, and a later value reaches the readers through the cell.

## `data`

The `data` of a field is the object of its selection set, or the value of its block. It is a `ReadonlyCell` exactly if `Cell` is the first item in front of the selection set. With `Cell*`, each new value of a cell inside the selection set gives a new object in this cell. Without `Cell` in front, `data` is the plain object, and each field in it keeps the cells of its declared type ([cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#a-selection-set-without-cell-in-front)).

```ts
export const Theme = iso(`
  field Settings.Theme => Cell* {
    theme
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{ theme: Async<string> }>;

// the objects in the cell over time
{ theme: { kind: 'Async.Pending', value: null } }
{ theme: { kind: 'Async.Ready', value: 'dark' } }
```

A component reads the cell with `useCell` and renders once for each object. It never holds a promise.

## The type of a selection set

A selection set has one type. This type is a tree of objects, enums and lists.

- The selection set is an object with one key for each selection.
- For a selection, the reader gets a value of the field's declared type, with the object of the selection's braces in place of the named type. Every layer of the field stays around that object.
- The braces of a field are on the named type, whatever layers are around it. Nothing is written to get through a layer.

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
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

In this tree, a layer of a field's own type and a layer of a field further down are both layers of the tree, and nothing distinguishes them. A layer leaves the tree in one of three ways, and otherwise it stays where it is.

- A starred enum removes every layer of its enum.
- A name removes the one layer that it is for.
- A `match` handles one layer at its field.

## Blocks

A block is a selection set with one or more items in front of it. An item is `Cell`, `Async`, `Result` or `Option`. Each of them puts one layer of itself around the object of the block, so the items in front of a block read as the type of the block.

`Cell` is no enum. It stands in front of a block by the same rules as an enum, and every rule of this doc about an enum of a block holds for it. Two facts differ, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has their derivation and the run time.

- A `Cell` has no variants. The layer that `Cell` puts around its block is a cell, which holds a new value of the block each time a removed cell holds a new value.
- A layer can move into a cell and never out of one. An enum therefore removes a layer inside a `Cell` only if a `Cell` before it in front of the block, or a block further out, removes that cell.

An enum in front of a block either has a star or introduces a name.

```text
Cell*         Cell(*name)
Async*        Async(*name)
Result*       Result(*name)
Option*       Option(*name)
```

- A starred enum removes layers from every selection in the block.
- An enum that introduces a name removes a layer only from a selection that has its name before the field. The author chooses the name. This doc uses `*await`, `*catch` and `*nonNull`.
- The layers of the block nest in the written order, with the first enum outside. A block can mix the two forms.

```text
Async* Result* { … }                      // Async<Result<{ … }>>
Result* Async* { … }                      // Result<Async<{ … }>>
Async(*await) Result(*catch) { … }        // Async<Result<{ … }>>
Async* Result* Option(*nonNull) { … }     // Async<Result<Option<{ … }>>>
```

A block stands in three places.

- A block stands in a field declaration. It is the whole selection set of the field, and its value is the `data` of the field. The enums stand after the `=>` of the declaration, and before the braces.
- A block stands after an alias inside a selection set. The alias is needed there, because the value of the block needs a key in the object of the enclosing selection set. The selections of the block are on the current record.
- A block stands after the `=>` of a `fn`, a top-level `fn` and a nested one.

```text
field Pet.PetCard => Cell* Async* Result* { … }
field Root.favoritePet(id: String) to Pet => Cell* Async* Result* { … }
card: Async* Result* { … }
```

The parser tells a block from a field by the tokens after the first identifier.

- A block begins with an identifier that is followed by `*`, or by a parenthesis whose first token is `*`. The name of a field has no case rule, so these tokens decide. Validation then checks that the identifier is `Cell`, `Async`, `Result` or `Option`.
- A block after an alias has no `=>`. A nested `fn` is the form with `fn` and `=>`.
- A line break or a comma separates selections, so the star after an enum and the star before a name never meet.

## A starred enum

A starred enum removes every layer of its enum from the tree of its selection set, and puts one such layer around the block. It removes these layers at any depth of the selections and at any depth of the types, and it goes through every other enum and through every list on the way.

```tsx
import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard => Cell* Async* Result* {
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

`Async* Result*` removes the `Async` and the `Result` of every GraphQL field, also of `phone` below `owner`. The `Option` of a nullable field stays where it is. With `Async* Result* Option*`, the `Option`s are removed as well, and one `None` anywhere in the selection set makes the block `None`.

Under `Async* Result*`, a field with the type on the left gives the reader the type on the right. `{ … }` is the object of the field's braces.

```text
Async<Result<T>>                              T
Result<Async<T>>                              T
Async<T>                                      T
Option<Async<Result<T>>>                      Option<T>
Array<Async<Result<T>>>                       Array<T>
Async<Result<Async<Result<T>>>>               T
Access<Async<T>>                              Access<T>
Async<Result<Option<Array<Option<Pet>>>>>     Option<Array<Option<{ … }>>>
```

- The position of a layer in the type has no effect.
- A field without a layer of the enum is unchanged.
- Several layers of the same enum are all removed, and they give the block one layer. Under `Option*`, a field of the type `Option<Option<T>>` gives the reader `T`, and the block is `Option<{ … }>`.
- The same starred enum a second time in one block finds no layer. In `Option* Option* { … }`, the layer of the second one is always `Some`.

### Where the removal ends

A starred enum does not remove a layer from three places.

- A nested `fn`. A name of an enclosing block before a field in a nested `fn` is an error.
- A `_`.
- A block inside its block that has the same enum. The section `Which block removes a layer` states the rule.

```ts
export const PetsPage = iso(`
  field Root.PetsPage(id: String) => Cell* Async* Result* {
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

The enums of the field remove the layers of `pet` and of the `name` below it. In the value of a call of `loadPets`, the selections keep their layers:

```ts
pets: ReadonlyCell<
  Async<Result<ReadonlyArray<{ name: ReadonlyCell<Async<Result<string>>> }>>>
>;
```

## Names

A name is an identifier with `*` in front of it. Names stand before the field of a selection. `*_` can stand in the place of a name.

```text
alias: *name *_ *name field(arguments) { selections }
```

The entries before a field match the enums and the `Cell` layers among the layers that are left at the field, one for one, from the outside in. The entry nearest to the field is for the outermost of these layers, and the next entry is for the layer inside that one.

- The layers that are left at the field are the layers of its declared type without those that a starred enum removes.
- No entry is for a list. One entry can be for a layer around a list, and the next entry for a layer around each item.
- A name removes the layer that it is for, and the layer goes to the enum that introduced the name. A name is an error if its layer is of another enum.
- `*_` removes nothing. The layer that it is for stays at the field. `*_` can be for a layer of any enum. No enum can introduce the name `_`.
- The entries end at the last layer that a name removes. Every layer inside that one stays at the field, and nothing is written for it. An entry is an error if no layer is left for it.
- A name does not act on the selections in the braces of its field.

```ts
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result(*catch) {
    *catch *await name
    *await age
    *await *_ microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{ name: string; age: Result<number>; microchip: Option<string> }>
  >
>;
```

- In `*catch *await name`, `*await` is nearest to the field, so it is for the `Async`, and `*catch` is for the `Result`. `*await *catch name` is an error, because the outermost layer of `name` is an `Async`.
- The entries of `age` end at `*await`, so its `Result` stays.
- `Pet.microchip` has the type `Option<Cell<Async<String>>>`, and `Cell*` removes its cell. `*_` is for the `Option`, which stays, and `*await` is for the `Async` inside it.

`Owner.pets` has the type `Cell<Async<Result<Option<Array<Option<Pet>>>>>>`. Under `Cell* Async* Result*`, one `Option`, the list and the `Option` of each item are left at `pets`:

```ts
export const PetNames = iso(`
  field Owner.PetNames => Cell* Async* Result* Option(*outer) Option(*inner) {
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

`*outer` is for the `Option` around the list, and `*inner` is for the `Option` around each item. Nothing is written for the list. The two layers of the block say which one was `None`: the outer layer is `None` if the owner has no list, and the inner layer is `None` if one item is `None`. With one enum `Option(*nonNull)` and the entries `*nonNull *nonNull`, both layers go to the one `Option` of the block.

## Which block removes a layer

Several blocks can be around one selection, and more than one of them can have the same enum. Every layer is removed at most once, and it goes to exactly one block.

1. The layer that a name removes goes to the enum that introduced the name, also when a nearer block has the same enum with a name.
2. For every other layer, only the nearest block around the selection that has the enum of the layer counts. If the enum is starred there, it removes the layer, and a name of the same enum from a block further out is an error at that selection. If the enum introduces a name there, the layer stays at its field, and a starred enum of a block further out does not remove it.
3. Different enums never compete, because each removes only its own layers.
4. The layer that an enum puts around its block stays at that block. No enum of a block further out removes it.

```ts
export const PetProfile = iso(`
  field Pet.PetProfile => Cell* Async(*await) Result* Option* {
    *await name
    *await tagline
    later: Async(*awaitLater) Option(*nonNull) {
      *await age
      *awaitLater tagline
      *nonNull *awaitLater owner {
        *awaitLater phone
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
        name: string;
        tagline: string;
        later: Async<
          Option<{
            age: number;
            tagline: Option<string>;
            owner: { phone: string };
          }>
        >;
      }>
    >
  >
>;
```

- `later` has no `Result`, so the `Result*` of the field removes every `Result`, also inside `later`.
- The first `tagline` is outside `later`. The nearest block with `Option` is the field, and `Option` is starred there, so the field removes the `Option` of this `tagline`.
- The second `tagline` is inside `later`, where `Option` introduces a name, and it does not have that name. Its `Option` stays, and the `Option*` of the field does not remove it.
- `owner` has `*nonNull`, so its `Option` goes to `later`.
- `age` is inside `later`, and it has the name of the field's `Async`. Its `Async` goes to the field, so the field waits for `age`, and `later` does not.
- The `Async` and the `Option` around `later` are the layers of that block. They stay at `later`.
- If `later` had `Async*`, that enum would remove the `Async` of `age`, and `*await age` would be an error.

## The value of a block

Each enum of a block is one layer of the block. The same rule gives the value of the layer for all three enums.

- If a layer that the enum removed exists and is `Pending`, `Err` or `None`, the layer of the block has that variant.
- Otherwise the layer of the block is `Ready`, `Ok` or `Some`. Its payload is what the later enums of the block and the selection set give.
- A layer that is inside a `Pending`, an `Err` or a `None` does not exist.
- The layer of the first enum is decided first. The order of the enums decides only how the layers of the block nest, and both orders remove the same layers.
- Inside a `Cell` of the block, the value is computed from the current values each time a removed cell holds a new value. The layers of the enums before a `Cell` are decided once ([cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#run-time)).

```ts
export const Summary = iso(`
  field Pet.Summary => Cell* {
    a: Async* Result* {
      name
      chart {
        weight
      }
    }
    b: Result* Async* {
      name
      chart {
        weight
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  a: Async<Result<{ name: string; chart: { weight: number } }>>;
  b: Result<Async<{ name: string; chart: { weight: number } }>>;
}>;
```

```ts
// name is Pending, chart is Pending
a: { kind: 'Async.Pending', value: null }
b: { kind: 'Result.Ok', value: { kind: 'Async.Pending', value: null } }

// chart is Ready with Err, name is Pending
a: { kind: 'Async.Pending', value: null }
b: { kind: 'Result.Err', value: null }

// name is Ready with Ok
a: { kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }
b: { kind: 'Result.Err', value: null }
```

- While both are `Pending`, no `Result` exists, so the `Result` layer of `b` is `Ok`.
- In `a`, a pending part comes before a known error. `a` is `Pending` while `name` is `Pending`, also when `chart` has already failed.

A layer of a block can be `Ready`, `Ok` or `Some` while a layer that is left at a field is `Pending`, `Err` or `None`, and the layer of the block can change when the layer at the field changes.

```ts
export const PetName = iso(`
  field Pet.PetName => Cell* Result* {
    name
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Result<{ name: Async<string> }>>;

// name is Pending
{ kind: 'Result.Ok', value: { name: { kind: 'Async.Pending', value: null } } }

// name is Ready with Err
{ kind: 'Result.Err', value: null }
```

A failure goes to the nearest enclosing block with `Result`, also out of an inner block that has only `Async`. In `PetProfile` above, a failure of `age` makes the whole field `Err`. A block at an alias with `Async*` and `Result*` of its own keeps its waiting and its failure apart from the rest of the field:

```text
later: Async* Result* {
  age
}
```

```ts
later: Async<Result<{ age: number }>>;
```

## `match`

`match` stands before the names and the field. It replaces the selection set of the field with one arm for each variant, as today.

```text
alias: match *name *name field(arguments) { arms }
```

- Names and starred enums act first. `match` handles the outermost enum that is left at the field. That enum is a layer, or the named type itself when no layer is left and the named type is an enum.
- `match` is the one form that handles a layer at its field. The reader gets the value at the field, with a `kind` and a `value`.
- `match` on an enum that is not the outermost one left at the field is an error. That includes a layer that a starred enum or a name removed.
- `match` on a field whose outermost layer left is a `Cell` is an error, because a cell has no variants. `Cell*` in front of the selection set removes the cell ([cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#a-selection-set-without-cell-in-front)).
- A nested `match` stands directly after `=>`, as today.
- The selections in the arms are part of the tree, so the starred enums of a block remove their layers too.

```ts
export const Weight = iso(`
  field Pet.Weight => Cell* Async(*await) {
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

`*await` removes the `Async` of `chart`, and `match` is on the `Result` that is left. The block waits for `chart`, and the failure of `chart` is handled at `chart`. An author who handles the `Async` of one field at that field writes `Async` with a name, and leaves the name off that field.

`Pet.stay` has the type `Cell<Async<Result<Stay>>>`. Under `Cell* Async* Result*`, no layer is left, and `match` is on the named type:

```ts
export const StayNote = iso(`
  field Pet.StayNote => Cell* Async* Result* {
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

## `when`

`when` is one of the selections in the braces of a field, next to the others. The braces are on the named type, so `when` never acts on a layer of the field. It works where the named type itself is an enum. The reader gets one key for each `when`, and the key is `null` for another variant, as today.

```ts
export const KennelNumber = iso(`
  field Pet.KennelNumber => Cell* Async* Result* {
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
  Async<Result<{ stay: { Boarding: { number: number } | null } }>>
>;
```

- `when` on a layer is an error. In `owner { when Some { phone } }`, the braces of `owner` are on `Owner`, and `Owner` has no variant `Some`.
- A field with an `Option` has two forms. `owner { phone }` gives `Option<{ phone: … }>`, and `match owner` with the arms `None` and `Some` handles the `Option` at the field.
- A field that is declared on a layered type, such as `field Option<User>.Profile`, can no longer be selected through a field of the type `Option<User>`, because the braces of that field are on `User`.

## Lists

A selection set after a field with a list applies to each item of the list, as today. The reader gets an array with the object for each item. No `match` and no other syntax is written for a list.

A starred enum goes through a list as it goes through an enum. It removes the layer of each item, and the layers of the selections below each item.

```ts
export const PetList = iso(`
  field Root.PetList => Cell* Async* Result* {
    pets {
      name
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ pets: ReadonlyArray<{ name: string }> }>>>;
```

- `name` exists once for each pet. The block is `Pending` while the `name` of one pet is `Pending`, and it is `Err` if the `name` of one pet is `Err`.
- Under `Option*`, a block is `None` if one item of a list of the type `Array<Option<T>>` is `None`.
- An empty list has no item and no layer to remove. The block is then `Ready`, `Ok` or `Some` with an empty array.

## How the compiler computes a type

A declared type is a named entity applied to type arguments. The compiler removes the layers of a starred enum with a walk over the type arguments. The walk drops each application of that enum and keeps everything else.

```text
// Option<Array<Option<Pet>>>
Option
  Array
    Option
      Pet

// after the walk for Option*: Array<Pet>
Array
  Pet
```

- The walk continues through an enum and through `Array`, into each type argument.
- The walk ends at a struct, at an opaque entity, at a `_` and at the named type.
- The walk never reads the variants of an enum.

The compiler then puts the object of the braces in place of the named type, and does the same walk for each selection in those braces. The entries before a field are matched against the applications that are left after these walks, from the outside in, without `Array`. A name drops the application that it is matched with, and `*_` drops none.

## Run time

Nesting alone decides what is constructed, and when. The enums of a block, names, `match` and `when` decide only what the reader gets.

- All selections on one record are constructed together. The value of one selection never delays or prevents the construction of another selection on the same record, so their requests run in parallel. In a `Result*` block with two selections, the second one is constructed also when the first one is `Err`.
- What is below a field is constructed only for the current variant of each of its layers. Below a value that is `Pending`, `Err` or `None`, the selection set of the field is not constructed, because there is no record to construct it on. The arms of a `match` and the selections under a `when` are constructed only for the current variant, as today.
- When a value changes its variant, what was constructed for the old variant is cleaned up, and what belongs to the new variant is constructed.

In `PetCard` above, `name`, `age`, `tagline` and `owner` are on the same record, so their requests start at the same time. `phone` is below `owner`, so it is constructed when `owner` is `Ready`, `Ok` and `Some`.

A selection is constructed after another selection only if it is written below it. A guard is a linked client field from a type to the same type, inside an enum. The guarded selections stand below the guard.

```ts
export const admin = iso(`
  field Root.admin to Access<Root>
`)(() => …);

export const AdminPage = iso(`
  field Root.AdminPage => Cell* Async* Result* {
    match admin {
      Denied => {}
      Granted => {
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
            value: { pets: ReadonlyArray<{ name: string }> };
          };
    }>
  >
>;
```

The function of `admin` returns `Granted` with the record that it is on, or `Denied`. `pets` is constructed only when `admin` is `Granted`, so no request for it is sent before that. The enums of the field go through `Access` and remove the layers of `pets` and `name`. A guard of the type `Async<Access<Root>>` makes everything below it wait for the answer.

## Hover

Hover on an enum of a block shows the type of the block twice: without this enum, and as the block is written. Both types have the other enums of the block applied. An enum that introduces a name has the same hover.

With `Cell* Async* Result* Option*` in front of the selection set of `PetPage` above, hover on `Option*` shows:

```ts
// without Option*
ReadonlyCell<
  Async<
    Result<{
      pet: Option<{ name: string; tags: ReadonlyArray<Option<string>> }>;
    }>
  >
>;

// with Option*
ReadonlyCell<
  Async<Result<Option<{ pet: { name: string; tags: ReadonlyArray<string> } }>>>
>;
```

Hover on a name before a field shows the type that the reader gets at that field twice: without this name, and with it. In `field Owner.PetNames => Cell* Async* Result* Option(*nonNull) { … }` with the selection `*nonNull pets { name }`, hover on `*nonNull` shows:

```ts
// without *nonNull
pets: Option<ReadonlyArray<Option<{ name: string }>>>;

// with *nonNull
pets: ReadonlyArray<Option<{ name: string }>>;
```

## Quick fixes

The language server offers two quick fixes.

An enum that introduces a name does the same as its starred form if its name removes every layer of that enum in the block. The quick fix replaces the enum with its starred form and deletes the names. It is not offered while another layer of that enum in the block has no name, because the starred form would remove that layer too.

```ts
export const CallOwner = iso(`
  field Pet.CallOwner => Cell* Async* Result* Option(*nonNull) {
    *nonNull owner {
      phone
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<Option<{ owner: { phone: string } }>>>>;
```

The quick fix gives `Cell* Async* Result* Option*` in front and `owner` without the name, and the type stays the same.

An enum of a block removes nothing in three cases, and the quick fix deletes it. This quick fix changes the type, because it takes away a layer that is always `Ready`, `Ok` or `Some`.

- A starred enum that has no layer in the tree of its block, such as `Option*` in front of a selection set with only `name`.
- An enum that introduces a name, where no selection has the name.
- The same starred enum a second time in one block.

## What changes in the language and the run time

- `Result<T, E>` becomes `Result<T>`, and `Err` holds no value.
- `built_ins.iso` declares `Async<T>` and `Cell<T>`.
- `*` becomes a token of the iso parser.
- `Cell`, `Async`, `Result` or `Option`, with `*` or `(*name)`, can stand in front of a selection set, after an alias, in a field declaration and after the `=>` of a `fn`.
- A selection can have names before the field. `*_` before a field marks a layer that stays at the field.
- No field returns a `PromiseWrapper`. A field that loads data has a type with `Async`, and one that can fail has a type with `Result`.
- A field declares `Cell<T>` where its function returns a cell, and the framework subscribes to no cell.
- The `data` of a field is a cell exactly if `Cell` is the first item in front of its selection set.
- The braces after a field with a layer are on the named type. `owner { when Some { phone } }` becomes `owner { phone }` or a `match`.
- A field that is declared on a layered type cannot be selected through a field of that type.
- Hover on an enum of a block shows the type of its block without the enum and with it. Hover on a name shows the same for its field.
- The language server offers a quick fix for an enum with a name that does the same as its starred form, and for an enum of a block that removes nothing.

## Not decided

- It is not decided how an enum that a project or a plugin declares says that it can stand in front of a selection set. [pr-types-declare-that-they-stand-in-front.md](./pr-types-declare-that-they-stand-in-front.md#decisions-needed-before-the-build) has the options.
- It is not decided whether a `*_` furthest from the field is an error. Item 1 of "Not decided" in [pr-stays-entry.md](./pr-stays-entry.md#decisions-needed-before-the-build) has the options.
- It is not decided whether an enum other than `Async`, `Result` and `Option`, such as `Access`, gets an entry before a field. [pr-entry-validation.md](./pr-entry-validation.md#decisions-needed-before-the-build) says what is built.
- The rule for a type with a `Cell` and an `Array` is not written. Item 1 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided) has it, and the types of `PetsPage`, `PetNames`, `PetList` and `AdminPage` above are written without what it decides.
