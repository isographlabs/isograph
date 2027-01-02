# An unwrap removes layers from its fields

This doc states how the type of a field says with layers that its value can be pending, failed or missing, or that it changes, and how an unwrap removes such layers from the fields, so that they are around `data` and the reader handles them once. [unwrap-prs.md](./unwrap-prs.md) lists the PRs that build it. The opaque type `_`, the syntax of unwraps and of the entries before a field, the type `Cell<T>` and the check of the unwraps are built, as the docs in `refactors/past/async-enum` say: [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), [pr-unwrap-validation.md](../../past/async-enum/pr-unwrap-validation.md), [pr-no-type-introduces-underscore.md](../../past/async-enum/pr-no-type-introduces-underscore.md) and, for the `data` without a cell around it, [pr-data-without-a-constant-cell.md](../../past/async-enum/pr-data-without-a-constant-cell.md). The check of the entries before a field and the `Cell` in the type of each field whose value changes are on `i2` too ([pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) and [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md)). So is the removal of layers, in the generated types and in the values ([pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md) and [pr-unwraps-in-types-and-plans.md](../../past/async-enum/pr-unwraps-in-types-and-plans.md)), and `@unwrappable` ([pr-types-declare-that-they-are-unwrappable.md](../../past/async-enum/pr-types-declare-that-they-are-unwrappable.md)). The rules for a list, for a member of a struct and for a `Cell` inside an enum are on `i2` too ([pr-braces-are-on-each-item-of-a-list.md](../../past/async-enum/pr-braces-are-on-each-item-of-a-list.md), [pr-unwraps-go-through-lists.md](../../past/async-enum/pr-unwraps-go-through-lists.md) and [pr-member-braces-select-from-the-value-in-a-cell.md](../../past/async-enum/pr-member-braces-select-from-the-value-in-a-cell.md)), and so are the hover and the list in the type of a field of the GraphQL plugin ([pr-graphql-list-fields-declare-their-list.md](../../past/async-enum/pr-graphql-list-fields-declare-their-list.md)). Not on `i2` is the section "Quick fixes".

## Types

A type is a named type inside any number of layers. A layer is an enum, `Cell` or `Array`, applied to a type argument, as in `Option<Pet>`. The layers stand in any order. `Cell<Async<Result<Option<Pet>>>>` has four layers, and its named type is `Pet`. The layers end at a struct, at every other opaque entity, at an enum without a type argument, such as `Stay`, and at a `_`. Nothing reads the variants of an enum to find a layer.

The built-in enums for layers are `Async<T>`, `Result<T>` and `Option<T>`. In TypeScript, a value of an enum has a `kind` and a `value`.

```ts
type Async<T> =
  | { kind: 'Async.Pending'; value: InfalliblePromise<null> }
  | { kind: 'Async.Ready'; value: T };
```

- `Result<T>` has `Result.Err` and `Result.Ok`, and `Option<T>` has `Option.None` and `Option.Some`, in the same form. `Ready`, `Ok` and `Some` hold the value of the type `T`. `Pending` holds a promise that resolves when its cell gets another value, and that never rejects ([suspend-on-pending.md](../../past/async-enum/suspend-on-pending.md)). `Err` and `None` hold no value.
- A field that loads data has a type with `Async`, and one that can fail has a type with `Result`. `Async<Result<T>>` takes the place of `PromiseWrapper`, and no field returns a `PromiseWrapper`.
- `Cell<T>` is a normal type. `built_ins.iso` declares it as `entity Cell<T> @readonly @provided`, among the provided types. It can be written wherever a type can be written, which is after `to` and in the type of a member, of a parameter and of a payload. In TypeScript it is the `ReadonlyCell<T>` of `@isograph/runtime`. `Cell<Cell<T>>` is valid, and its value is a cell that holds a cell.
- A field is on a record by the type of the record as it is, with its `Cell` layers. `field Option<Pet>.describe` is not on a record of the type `Option<Cell<Pet>>`. `field<T> Option<T>.describe` is on it, with `Cell<Pet>` for `T`.
- `_` is the opaque type. It is written only in the type after `to` of a field, alone or inside layers, as in `to Async<Result<_>>`, and a field without `to` has the type `_`. The compiler knows nothing about the value at a `_`, and TypeScript takes its type from the function of the field. Nothing in this doc acts on a `_` or goes into it, also not on a cell that is part of it. With `field Pet.zoom to Option<_>`, whose `_` is a cell that a component writes to, the reader gets that cell and calls `set` on it. The compiler holds the type after `to` in an enum of its own, `FieldType`, and only this enum can hold a `_` ([opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md)).

## Fields

Every field declares its type with its layers. A field with a function writes the type after `to`. A member of a struct is a field, and its type is the one that the struct writes for it. A plugin declares the same facts through its API. No rule in this doc distinguishes these fields.

```ts
export const favoritePet = iso(`
  field Root.favoritePet to Cell<Pet>
`)(() => …);
```

```iso
struct Kennel {
  number: Number
  weight: Option<Cell<Number>>
  favorite: Cell<Pet>
}
```

- A `Cell` stands around the part of a value that arrives later or changes. The user can choose another favorite pet, so the type of `Root.favoritePet` has a `Cell` at its outside. A kennel has a scale or it has none, and only the weight on the scale changes, so the `Cell` of `Kennel.weight` is inside its `Option`.
- The function of a field returns a value of its declared type, and TypeScript checks it. The function of a field with `to Cell<Pet>` returns a cell of a pet ([pr-cell-fields-return-a-plain-cell.md](../../past/async-enum/pr-cell-fields-return-a-plain-cell.md)).
- The reader of a field gets a `ReadonlyCell` exactly where the type has a `Cell`. The executor never inspects a value to find out whether it is a cell, and it subscribes to no cell. The function of a field runs once for each construction of the field, and a later value reaches the readers through a cell.
- Every field of the GraphQL plugin is one cell of the store around `Async<Result<…>>`. `Pet.name: String!` has the type `Cell<Async<Result<String>>>`, and the nullable `Pet.tagline: String` has the type `Cell<Async<Result<Option<String>>>>`.
- A field that calls a REST API declares what holds for it. A field `Root.settings to Cell<Async<Settings>>` cannot fail in the model of its author, so it has no `Result`.
- A component is a field with the type `_`. Its function returns the component, and no cell is made for it.

## The type of a selection set

The `data` of a field is the object of its selection set, with one key for each selection. The executor builds this object once and puts no cell around it.

- At the key of a selection, the reader gets a value of the field's declared type, with every layer of that type that no unwrap removes. The named type is the record, and at a `_` it is the value as the function returned it.
- No layer is hidden from the author. The braces after a field, as in `favoritePet { name }`, are on the type that the field has at that place, which is its declared type without the layers that an unwrap removes. Nothing goes through a layer that stays.
- A layer that stays is handled with a `match`, one for each enum layer. A `Cell` has no `match`. The braces after a field with a `Cell` that stays are on the cell, so they can select a field that is declared on every type or on `Cell<T>`, and its function receives the cell. To select from the value in the cell, an unwrap of `Cell` has to remove it.
- The braces after an arm of a `match` are on the payload of the variant as it is at that place.
- The rule is the same for a field with a function and for a member of a struct, because a member is a field.
- A reader that wants the object of the braces inside its layers as one value writes unwraps before the field, as in `Cell* Result* Async* Option* pet(id) { name }`.
- A field that is declared on a type with a layer, such as `field Option<Owner>.Profile`, is selected in the braces of a field of the type `Option<Owner>`, as today.

```text
// Root.favoritePet: Cell<Pet>
// Root.pet(id: String): Cell<Async<Result<Option<Pet>>>>
// Pet.name: Cell<Async<Result<String>>>

=> { favoritePet }
data: { favoritePet: ReadonlyCell<Pet> }

=> { favoritePet { name } }
An error. The braces are on the cell, and `name` is no field of `Cell<Pet>`.

=> Cell* { favoritePet { name } }
data: ReadonlyCell<{ favoritePet: { name: Async<Result<string>> } }>

=> Cell* Async* Result* { pet(id) { name } }
An error. `name` is no field of `Option<Pet>`.

=> Cell* Async* Result* Option* { pet(id) { name } }
data: ReadonlyCell<Async<Result<Option<{ pet: { name: string } }>>>>

=> Cell* Async* Result* { match pet(id) { None => {} Some => { name } } }
data: ReadonlyCell<Async<Result<{ pet: { kind: 'Option.None'; value: {} } | { kind: 'Option.Some'; value: { name: string } } }>>>
```

A component that subscribes to one field by itself writes `Cell` with a name, and the `Cell` of each field without an entry stays.

```tsx
export const HomePage = iso(`
  field Root.HomePage => Cell(*live) {
    *live favoritePet {
      name
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<{ favoritePet: { name: ReadonlyCell<Async<Result<string>>> } }>
  return function HomePageComponent() {
    const { favoritePet } = useCell(data);
    const name = useCell(favoritePet.name);
    return <Name name={name} />;
  };
});
```

`Cell*` removes the cell of `favoritePet`, and `name` keeps the cell of its field, so the component subscribes to each of them by itself. The type of a selection set is a tree of objects, enums and cells, with the layers of each field at its key.

The types of `data` in this doc are written without `readonly` and with the keys in written order. The generated types have `readonly` and order the keys by name.

## Unwraps

`Cell*` and `Async(*await)` before a selection are unwraps, as in `Cell* Async(*await) *await name` and `Cell* Async(*await) { … }`. They unwrap the selected field and the fields in the braces. A selection can have several unwraps, and an unwrap has one of two forms.

- A starred unwrap is the type with a star, as in `Cell*`.
- An unwrap that introduces a name is the type with the name in parentheses, as in `Async(*await)`. An entry is that name before a field, as in `*await name`. The author chooses the name, and this doc uses `*await`, `*catch`, `*nonNull` and `*live`.

One selection can have unwraps of both forms, also two unwraps of one type, one starred and one with a name. A name that an unwrap introduces is an error if an unwrap of the same selection, or of a selection around it, already introduces that name. Rule 4 of [pr-unwrap-validation.md](../../past/async-enum/pr-unwrap-validation.md) has the message. A name therefore refers to one unwrap, and no rule says which of two unwraps a name refers to.

Which type can be an unwrap is a fact of the entity definition, and one memo returns it for one entity name ([pr-unwrap-validation.md](../../past/async-enum/pr-unwrap-validation.md)). An enum declares it with `@unwrappable`, as [pr-types-declare-that-they-are-unwrappable.md](../../past/async-enum/pr-types-declare-that-they-are-unwrappable.md) says, and the compiler knows it of `Cell`.

The starred form and the form with a name follow the same rules for every type that can be an unwrap. `Cell` is one of these types, and the section "`Cell`" has the two facts in which it differs from an enum.

Unwraps stand in three places.

- They stand after the `=>` of a field declaration. The value of the selection set is then the `data` of the field.
- They stand after the `=>` of a `fn`, a top-level `fn` and a nested one. The value of the selection set is then the value of the `fn`.
- They stand before a selection inside a selection set, after its alias if it has one ([pr-unwraps-before-a-selection.md](../../past/async-enum/pr-unwraps-before-a-selection.md)). Before braces the alias is needed, because the value of the inner selection set needs a key in the object of the enclosing one. The selections in these braces are on the current record.

```text
field Pet.PetCard => Cell* Async* Result* { … }
loadDetails: fn() => Cell* Async* Result* { … }
card: Async* Result* { … }
```

## What an unwrap removes

For each layer of the type of a field, exactly one of two things holds.

- An unwrap removes the layer. The layer is then around the value of the selection after the unwrap, which is `data` for the selection set of a field, and no longer at the field.
- The layer stays. The field keeps it, and the reader gets it at `data.name`.

```text
// Pet.name: Cell<Async<String>>

=> { name }
data: { name: ReadonlyCell<Async<string>> }

=> Cell* { name }
data: ReadonlyCell<{ name: Async<string> }>

=> Cell* Async* { name }
data: ReadonlyCell<Async<{ name: string }>>
```

In the first literal, both layers of `name` stay. In the second, `Cell*` removes the `Cell`, and the `Async` stays. In the third, the two unwraps remove both.

The unwraps around a field are in scope at that field, up to the nearest `fn`. Nothing is in scope past a `fn`, so no unwrap removes a layer of a field inside a nested `fn`, and no name is in scope there.

```text
// Pet.name: Cell<Async<String>>
// Pet.age: Cell<Async<Number>>

=> Cell* Async* { name, loadAge: fn() => { age } }
data: ReadonlyCell<Async<{ name: string; loadAge: () => ItemCleanupPair<{ age: ReadonlyCell<Async<number>> }> }>>
```

Two rules say what an unwrap that is in scope can remove, one for a `Cell` and one for an enum.

1. A layer inside a `Cell` is removed only together with that `Cell`, by an unwrap of `Cell` that is written before the unwrap that removes the layer, on the same selection set or on one further out. `Cell* Async* { name }` above is valid for that reason.

```text
// Pet.name: Cell<Async<String>>

=> Async* { name }
An error. The `Async` of `name` is inside a `Cell` that stays.

=> Async* Cell* { name }
An error. `data` would be an Async<ReadonlyCell<…>>, so the `Async` would have to come out of the cell first.
```

2. Every layer inside an enum layer can be removed while the enum layer stays.

```text
// Pet.nickname: Option<Cell<String>>

=> Cell* { nickname }
data: ReadonlyCell<{ nickname: Option<string> }>
```

The written order of the unwraps is the order of the layers around `data`, from the outside in. So `Cell*` is written before `Async*` above, and `data` is a `ReadonlyCell` exactly if `Cell` is the first unwrap of the field.

## A starred unwrap

A starred unwrap removes every layer of its type from the tree of the selection after it, at any depth of the selections and at any depth of the types, and puts one such layer around the value of that selection. The rules below are written for a selection set, and are the same for a selection of any other kind. The sections "What an unwrap removes", "Entries" and "Which unwrap removes a layer" say which layers it does not remove.

```tsx
// Pet.name: Cell<Async<Result<String>>>
// Pet.age: Cell<Async<Result<Number>>>
// Pet.tagline: Cell<Async<Result<Option<String>>>>
// Pet.owner: Cell<Async<Result<Option<Owner>>>>
// Owner.phone: Cell<Async<Result<String>>>
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async* Result* {
    name
    age
    tagline
    match owner {
      None => {}
      Some => {
        phone
      }
    }
  }
`)(({ data }) => {
  // data: ReadonlyCell<Async<Result<{ name: string; age: number; tagline: Option<string>; owner: { kind: 'Option.None'; value: {} } | { kind: 'Option.Some'; value: { phone: string } } }>>>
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

`Cell* Async* Result*` removes the `Cell`, the `Async` and the `Result` of every field, also of `phone` below `owner`. The `Option` of a nullable field stays, so `owner` has a `match`. With `Option*` as a fourth unwrap, the `Option`s are removed as well, `owner` is written as `owner { phone }`, and one `None` anywhere in the selection set makes the selection set `None`.

- The position of a layer in the type has no effect. Under `Cell* Async* Result*`, `Cell<Async<Result<T>>>` and `Cell<Result<Async<T>>>` both give the reader `T`.
- Several layers of one type are all removed, and they give the selection set one layer. `Cell<Async<Result<Cell<Async<Result<T>>>>>>` gives `T` as well.
- A starred unwrap does not change a field that has no layer of its type.
- The same starred unwrap a second time in one selection set finds no layer. In `Option* Option* { … }`, the layer of the second one is always `Some`, and in `Cell* Cell* { … }`, the cell of the second one never changes.

## Entries

An entry is `*name` or `*_`. The entries of a selection stand before its field, and after `match` if the selection has one.

```text
alias: match *name *_ *name field(arguments) { selections }
```

The entries before a field are for its enum layers and its `Cell` layers, one for one, from the outside in, without the layers that a starred unwrap removes. The entry nearest to the field is for the outermost of these layers, and the next entry is for the layer inside that one.

- `*name` removes the layer that it is for, and the layer goes to the unwrap that introduced the name. It is an error if the layer is of another type.
- The entries end at the last layer that an entry removes. Every layer inside that one stays, and nothing is written for it. An entry is an error if no layer is left for it.
- An entry does not act on the selections in the braces of its field.
- Two entries with one name before a field remove two layers, and both go to the one layer of the selection set. A selection set can also have two unwraps of one enum, with two names, as in `Option(*outer) Option(*inner)`. The two layers of the selection set then say which of the two removed layers was `None`.
- `*_` removes nothing. The layer that it is for stays, so that an entry further from the field can be for a layer inside that one. It can be for a layer of any type, also for a `Cell`, and no type can introduce the name `_`. It is never for a layer whose type is starred. A `*_` whose layer would stay without it changes nothing. It is valid, and nothing is reported for it ([pr-stays-entry.md](./pr-stays-entry.md)).

```ts
// Pet.name: Cell<Async<Result<String>>>
// Pet.age: Cell<Async<Result<Number>>>
// data: ReadonlyCell<Async<Result<{ name: string; age: Result<number> }>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Cell* Async(*await) Result(*catch) {
    *catch *await name
    *await age
  }
`)(({ data }) => …);
```

- `Cell*` removes the `Cell` of both fields, so no entry is for it.
- In `*catch *await name`, `*await` is nearest to the field, so it is for the `Async`, and `*catch` is for the `Result`. `*await *catch name` is an error, because the `Async` is outside the `Result`.
- The entries of `age` end at `*await`, so its `Result` stays.

An entry with a name wins over a star. At a layer whose type is starred, an entry is for the layer only if it has a name that an unwrap of this type introduced. Otherwise the starred unwrap removes the layer, and the entry is for a layer further in. In `=> Cell* Async* Async(*await) { *await name }`, `*await` takes the `Async` of `name`, and `Async*` removes only the `Async` layers that have no entry. With a field `name` of the type `Async<String>`, `=> Async* { *_ name }` is an error, because `Async*` removes the `Async` and no layer is left for `*_`. The section "Which layer an entry is for" of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md#which-layer-an-entry-is-for) is the one place that says which layer each entry is for.

## Which unwrap removes a layer

Several selection sets around one selection can have unwraps, also of the same type. Every layer is removed at most once, and it goes to exactly one selection set.

1. The layer that an entry removes goes to the unwrap that introduced the name of the entry, whatever unwraps a nearer selection set has.
2. For a layer without an entry, only the nearest selection set around the selection that has an unwrap of the layer's type counts. If that unwrap is starred, it removes the layer. If it introduces a name, the layer stays, and a starred unwrap further out does not remove it.
3. Different types never compete, because each removes only its own layers. Rule 1 of the section "What an unwrap removes" is the one place where `Cell` and the other types depend on each other.
4. The layer that an unwrap puts around its selection set stays there. No unwrap further out removes it.

```ts
// Pet.name and Pet.age as above
// Pet.tagline: Cell<Async<Result<Option<String>>>>
// Pet.owner: Cell<Async<Result<Option<Owner>>>>
// Owner.phone: Cell<Async<Result<String>>>
// data: ReadonlyCell<Async<Result<Option<{ name: string; tagline: string; later: Async<Option<{ age: number; tagline: Option<string>; owner: { phone: string } }>> }>>>>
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

- `later` has no unwrap of `Cell` and none of `Result`, so the `Cell*` and the `Result*` of the field remove every `Cell` and every `Result`, also inside `later`.
- The first `tagline` is outside `later`. The nearest selection set with an unwrap of `Option` is the field, and `Option` is starred there, so the field removes the `Option` of this `tagline`.
- The second `tagline` is inside `later`, where `Option` only introduces a name, and it has no entry with that name. Its `Option` stays, and the `Option*` of the field does not remove it.
- `owner` has `*nonNull`, so its `Option` goes to `later`.
- `age` is inside `later`, and it has the entry with the name of the field's `Async`. Its `Async` goes to the field, so the field waits for `age`, and `later` does not.
- The `Async` and the `Option` around `later` are the layers of that selection set, and they stay at `later`.

## The value of an unwrapped selection set

Each unwrap is one layer of the selection set. One rule gives the value of the layer for every enum.

- If a layer that the unwrap removed exists and is `Pending`, `Err` or `None`, the layer of the selection set has that variant.
- Otherwise the layer of the selection set is `Ready`, `Ok` or `Some`. Its payload is what the later unwraps and the object of the selection set give.
- A layer that is inside a `Pending`, an `Err` or a `None` does not exist.
- The layer of the first unwrap is decided first. Two orders of the same unwraps remove the same layers.
- The layer of a `Cell` is a cell. The layers of the unwraps before a `Cell` are decided once, when the field is constructed. The layers of the unwraps after it are decided again, from the current values, each time a removed cell holds a new value.
- A layer that an unwrap puts around a selection set can therefore be `Ready`, `Ok` or `Some` while a layer that stays at a field is `Pending`, `Err` or `None`, and the layer of the selection set can change when the layer at the field changes.

In the following example the author supplies `Pet.age` and can return `Result.Err`. A GraphQL request failure belongs to its request record.

```ts
// Pet.name: Cell<Async<Result<String>>>
// Pet.age: Cell<Async<Result<Number>>>
// data: ReadonlyCell<{ a: Async<Result<{ name: string; age: number }>>; b: Result<Async<{ name: string; age: number }>> }>
export const Summary = iso(`
  field Pet.Summary => Cell* {
    a: Async* Result* {
      name
      age
    }
    b: Result* Async* {
      name
      age
    }
  }
`)(({ data }) => …);
```

```ts
// name is Pending, age is Pending
a: { kind: 'Async.Pending', value: promiseOfAge }
b: { kind: 'Result.Ok', value: { kind: 'Async.Pending', value: promiseOfAge } }

// age is Ready with Err, name is Pending
a: { kind: 'Async.Pending', value: promiseOfName }
b: { kind: 'Result.Err', value: null }

// name is Ready with Ok
a: { kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }
b: { kind: 'Result.Err', value: null }
```

- While both are `Pending`, no `Result` exists, so the `Result` layer of `b` is `Ok`.
- In `a`, a pending part comes before a known error. `a` is `Pending` while `name` is `Pending`, also when `age` has already failed.

A failure goes to the nearest enclosing selection set with an unwrap of `Result`, also out of an inner selection set that has only an unwrap of `Async`. In `PetProfile` above, an `Err` returned by an author-defined `age` makes the whole field `Err`. With `Async*` and `Result*` of its own, a selection set after an alias keeps its waiting and its failure apart from the rest of the field.

## `Cell`

`Cell` is the normal type of the section "Types", and an unwrap of `Cell` follows the rules of every unwrap. `Cell*` removes every `Cell` layer of every selection of its selection set, and an author writes it to get one cell of plain values. `Cell(*live)` removes a `Cell` layer only where `*live` stands before a field. With `Cell(*live) { *live name, age }` and the fields of `PetDetails`, the reader gets a `ReadonlyCell<{ name: Async<Result<string>>; age: ReadonlyCell<Async<Result<number>>> }>` and calls `useCell` on `age` by itself. Exactly two facts differ from an enum.

1. A `Cell` has no variants. The layer that `Cell` puts around its selection set is a cell, which holds a new value of the selection set each time a removed cell holds a new value. A `match` and a `when` on a `Cell` that stays are an error.
2. A layer can move into a cell and never out of one. Rule 1 of the section "What an unwrap removes" states what that allows.

The second fact follows from what the removal of a layer needs. An unwrap that removes a layer `L` from a field moves `L` outward, past every layer that stays outside `L` and past every layer that a later unwrap puts inside `L`. Each such move needs a function from `A<L<X>>` to `L<A<X>>`.

- `A` and `L` are enums, and the function exists. From `Async<Result<X>>` to `Result<Async<X>>`, it gives `Ok(Pending)` for `Pending`, `Err` for `Ready(Err)` and `Ok(Ready(x))` for `Ready(Ok(x))`. So the unwraps of two enums can stand in either order.
- `A` is an enum and `L` is a `Cell`, and the function exists. From `Option<Cell<X>>` to `Cell<Option<X>>`, it gives a cell that always holds `None` for `None`, and for `Some(c)` a cell that holds `Some` of what `c` holds.
- `A` is a `Cell` and `L` is an enum, and no function exists. From `Cell<Async<X>>` to `Async<Cell<X>>`, it would have to decide once whether the value is pending, from a cell whose content changes later.
- `A` and `L` are `Cell`s. A function that exchanges the two exists, and the rule holds all the same, so a `Cell` inside a `Cell` has no rule of its own. For a field `motto` of the type `Cell<Cell<String>>`, `{ motto }`, `Cell* { motto }`, `Cell(*live) { *live motto }` and `Cell(*live) { *_ *live motto }` are valid. `Cell(*live) { *live *_ motto }` is an error, because the outer cell stays and the inner one is removed.

A `Cell` is around a layer if it is a layer of the same field outside that layer, or a removed layer of a field whose braces the selection is inside. A `Cell` that stays is not around the selections in the braces on it. The `Cell` that an unwrap puts around a selection set inside another one is no layer of a field, so the rule is not about it. With `Settings.theme` of the type `Async<String>` and `Settings.volume` of the type `Cell<Number>`, `Async(*await) { later: Cell* { *await theme, volume } }` is an `Async<{ later: ReadonlyCell<{ theme: string; volume: number }> }>`. The error of the rule is at the entry or at the field whose layer cannot be removed, and [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) has its message.

## `match`

`match` stands before the entries and the field. It replaces the selection set of the field with one arm for each variant, as today.

- Starred unwraps and entries act first. `match` handles the outermost enum that stays at the field. That enum is a layer, or the named type itself when no layer stays and the named type is an enum, such as `Stay`.
- `match` is the one form that handles a layer at its field. The reader gets the value at the field, with a `kind` and a `value`.
- `match` on an enum that is not the outermost one that stays at the field is an error. That includes a layer that a starred unwrap or an entry removed.
- `match` on a field whose outermost layer that stays is a `Cell` is an error, because a cell has no variants. With an unwrap of `Cell`, the cell is removed, and the `match` is on the layer inside it. [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md) has the message.
- The braces after an arm are on the payload of the variant as it is at that place, and a `match` directly after `=>` is on the outermost enum of that payload.
- A nested `match` stands directly after `=>`, as today.
- The selections in the arms are part of the tree, so the starred unwraps around the `match` remove their layers too.
- A pattern of a `match` that writes a layer, as in `Cell => { … }` and in the nested `Ready(Ok) => { … }`, is not designed.

```ts
// Pet.chart: Cell<Async<Result<Chart>>>
// Chart.weight: Number
// data: ReadonlyCell<Async<{ chart: { kind: 'Result.Err'; value: {} } | { kind: 'Result.Ok'; value: { weight: number } } }>>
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

`Cell*` removes the cell of `chart`, `*await` removes its `Async`, and `match` is on the `Result` that stays. The selection set waits for `chart`, and the failure of `chart` is handled at `chart`. An author who handles the `Async` of one field at that field writes an unwrap of `Async` with a name, and writes no entry before that field.

## `when`

`when` is one of the selections in the braces of a field, next to the others. The braces are on the type that the field has at that place, and `when` works where that type is an enum, as today. The reader gets one key for each `when`, and the key is `null` for another variant, as today.

```iso
enum Stay {
  AtHome
  Boarding(Kennel)
}
```

```ts
// Pet.stay: Cell<Async<Result<Stay>>>
// data: ReadonlyCell<Async<Result<{ stay: { Boarding: { number: number } | null } }>>>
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

- `when` works on an enum layer that stays, as on every enum. With `Pet.owner: Option<Owner>`, `owner { when Some { phone } }` gives the reader `{ owner: { Some: { phone: … } | null } }`.
- A field with an `Option` that stays has two forms, `match owner` with the arms `None` and `Some`, and `owner { when Some { phone } }`. With `Option*`, it is `owner { phone }`.

## Lists

- `Array<T>` is a layer of a type, as an enum and `Cell` are. No unwrap removes it, so the list always stays.
- The braces and a `match` on a list are on each item, wherever the list stands in the type. The reader gets an array with one value for each item. No syntax is written for a list, and a field that is declared on `Array<T>` cannot be selected there.
- An unwrap goes through a list as it goes through an enum. It removes the layer of each item, and the layers of the selections below each item. Under `Async* Result*`, a field of the type `Array<Async<Result<T>>>` gives the reader an `Array<T>`.
- With `pets { name }` on a list of pets under `Async* Result*`, `name` exists once for each pet. The selection set is `Pending` while the `name` of one pet is `Pending`, and it is `Err` if the `name` of one pet is `Err`.
- Under `Option*`, the selection set is `None` if one item of a list of the type `Array<Option<T>>` is `None`.
- An empty list has no item and no layer to remove. The selection set is then `Ready`, `Ok` or `Some` with an empty array.
- No entry is for a list. One entry can be for a layer around a list, and the next entry for a layer around each item. Before a field of the type `Option<Array<Option<Pet>>>` under `Option(*outer) Option(*inner)`, the entries `*inner *outer` remove both `Option`s. The outer layer of the selection set is `None` if there is no list, and the inner layer is `None` if one item is `None`.

## Run time

Nesting alone decides what is constructed, and when. Unwraps, entries, `match` and `when` decide only what the reader gets.

- All selections on one record are constructed together. The value of one selection never delays or prevents the construction of another selection on the same record, so their requests run in parallel. Under `Result*` with two selections, the second one is constructed also when the first one is `Err`.
- What is below a field is constructed only for the current variant of each of its enum layers, on each item of its lists and on the value that each of its removed cells holds. Below a value that is `Pending`, `Err` or `None`, the selection set of the field is not constructed, because there is no record to construct it on. The arms of a `match` and the selections under a `when` are constructed only for the current variant, as today.
- When a value changes its variant, or a cell is set to a value that is not identical to the one that it holds, what was constructed before is cleaned up, and what belongs to the new value is constructed.

In `PetCard` above, `name`, `age`, `tagline` and `owner` are on the same record, so their requests start at the same time. `phone` is below `owner`, so it is constructed when `owner` is `Ready`, `Ok` and `Some`.

A selection is constructed after another selection only if it is written below it. A linked client field from a type to the same type, inside an enum, therefore decides whether and when the selections below it are constructed.

```iso
enum Access<T> {
  Denied
  Granted(T)
}
```

```ts
// Root.admin: Access<Root>
// Root.pet(id: String): Cell<Async<Result<Pet>>>
// Pet.name: Cell<Async<Result<String>>>
// data: ReadonlyCell<Async<Result<{ admin: { kind: 'Access.Denied'; value: {} } | { kind: 'Access.Granted'; value: { pet: { name: string } } } }>>>
export const AdminPage = iso(`
  field Root.AdminPage(id: String) => Cell* Async* Result* {
    match admin {
      Denied => {}
      Granted => {
        pet(id) {
          name
        }
      }
    }
  }
`)(({ data }) => …);
```

`admin` is `Granted` with the record that it is on, or `Denied`. `pet` is constructed only when `admin` is `Granted`, so no request for it is sent before that. The unwraps of the field remove the layers of `pet` and `name` inside the `Access` layer, which stays. With the type `Cell<Async<Access<Root>>>` for `admin`, everything below it waits for the answer.

### The value of an unwrapped selection set at run time

The executor builds the object of a selection set once, from the values of its steps, and passes it on. It reads no cell and builds none. The generated plan computes the values of the unwrapped selection sets of a field from that object with `removeLayers` ([pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md)), and the values of those in a nested `fn` with `readWithoutLayers` ([pr-unwraps-in-types-and-plans.md](../../past/async-enum/pr-unwraps-in-types-and-plans.md#the-generated-plan)). The cell that `Cell` puts around a selection set subscribes to the removed cells only while a caller is subscribed to it, and each `set` of one of them gives the selection set a new value. The value of a `fn` is the value of its selection, so it is a cell if the outermost layer of that value is a `Cell`, from an unwrap or from the type of a field.

This is `PetDetails` of the section "Entries" on the record of Makayla.

1. The executor constructs `name` and `age`. Their values are the cells N and A of the store, and both hold `Pending`. It builds the object `{ name: N, age: A }`, and `PetDetails` gets the cell of the selection set as `data`. The component calls `useCell(data)`, the cell of the selection set subscribes to N and A, and `data` holds the `Pending` value of A.
2. The store sets A to `Ready(Ok(3))`. The selection set computes its value again from what N and A hold. `name` is still `Pending`, so `data` holds the `Pending` value of N.
3. The store sets N to `Ready(Ok('Makayla'))`, and `data` holds `Ready(Ok({ name: 'Makayla', age: { kind: 'Result.Ok', value: 3 } }))`.

### The differences from upstream

- Upstream gives every component a plain `data` and one subscription for its whole selection set ([useReadAndSubscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useReadAndSubscribe.ts#L103-L125), [useRerenderOnChange.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/react/useRerenderOnChange.ts#L21-L37)). Here the author writes `Cell*` for that, because a selection set without it lets a component subscribe to one field.
- Upstream reads the whole fragment again after a write and compares the result ([subscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/subscribe.ts#L111-L119)). Here an unwrap of `Cell` reads only the cells that it removed, because the runtime has no store.
- Upstream calls its subscribers once for one response ([subscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/subscribe.ts#L63-L80)). Here each `set` of a removed cell gives the selection set a new value.
- Upstream calls the function of a client field without `@component` at each read ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L567-L601)). Here the function runs once for each run of its plan, and a later value reaches the reader through a cell.

## Hover

[pr-hover-explains-unwraps-and-entries.md](../../past/async-enum/pr-hover-explains-unwraps-and-entries.md) has the hover on an unwrap, on the name that it introduces and on an entry, and [pr-hover-shows-type-without-and-with.md](../../past/async-enum/pr-hover-shows-type-without-and-with.md) adds the type without and with the item under the cursor.

## Quick fixes

The language server offers two quick fixes.

- An unwrap that introduces a name does the same as its starred form if the entries with its name remove every layer of its type in the selection set. The quick fix replaces the unwrap with its starred form and deletes these entries. It is not offered while another layer of that type in the selection set has no entry, because the starred form would remove that layer too. For `Cell* Async* Result* Option(*nonNull) { *nonNull owner { phone } }` it gives `Cell* Async* Result* Option* { owner { phone } }`, and the type of the selection set is the same.
- An unwrap removes nothing in three cases, and the quick fix deletes it. The cases are a starred unwrap that has no layer in the tree of its selection set, such as `Option*` with only `name`, an unwrap that introduces a name that no entry uses ([pr-unused-introduced-name-warning.md](./pr-unused-introduced-name-warning.md)), and the same starred unwrap a second time in one selection set. This quick fix changes the type of the selection set, because it takes away a layer that is always `Ready`, `Ok` or `Some`, or a cell that never changes.

## Not decided

1. Can a field give its reader a cell with `set` through a declared `Cell`? With `to Cell<_>`, a cell with `set` reaches the reader as a `ReadonlyCell`, without `set`. A field whose reader calls `set` therefore declares no `to`, as `President.zoom` of `demos/presidents` does.
2. When are two values of a cell the same, so that the selections below a field are not constructed again? [pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md#decisions-needed-before-the-build) is written with a comparison by `Object.is` and has the other option.
3. It is not decided what is kept when a cell holds a later list. `constructOnCellValue` keeps nothing today, so every item is constructed again.
