# Layers, unwraps and the star in selection sets

This doc is outdated. [enum-layers-in-selection-sets.md](../../pending/async-enum/enum-layers-in-selection-sets.md) replaces it.

This doc states how a field declares that its value can be pending, failed, missing or a list, and how a selection set handles each of these: at the field with `match`, with an unwrap that introduces a name, or with an unwrap that has a star. Nothing in this doc is built.

## The fields of the examples

The examples use these fields. The type after the arrow is the declared type of the field.

```text
// The GraphQL plugin declares these.
Root.pet(id: String)  ->  Async<Result<Option<Pet>>>
Root.pets             ->  Async<Result<Array<Pet>>>
Pet.name              ->  Async<Result<String>>
Pet.age               ->  Async<Result<Number>>
Pet.tagline           ->  Async<Result<Option<String>>>
Pet.owner             ->  Async<Result<Option<Owner>>>
Pet.stay              ->  Async<Result<Stay>>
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
Records.vaccinations  ->  Result<Async<String>>
Records.lastVisit     ->  Async<Result<String>>
Pet.insurance         ->  Async<Result<Insurance>>
Insurance.claims      ->  Result<Async<Number>>
Insurance.provider    ->  Async<Result<String>>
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

Every field has a declared type. A declared type is a named type inside any number of layers. A layer is `Array` or an enum, applied to the type that it holds, as in `Option<Pet>`. The named type is what remains when no such application is left. The layers stand in any order.

```text
String                                       // no layer, the named type is String
Async<Result<String>>                        // two layers, the named type is String
Async<Result<Stay>>                          // two layers, the named type is the enum Stay
Result<Async<Records>>                       // two layers, the named type is Records
Async<Result<Option<Array<Option<Pet>>>>>    // five layers, the named type is Pet
```

### The built-in enums

The built-in enums for layers are `Async<T>`, `Result<T>` and `Option<T>`.

- `Async<T>` is `Pending`, or `Ready` with a value of type `T`.
- `Result<T>` is `Ok` with a value of type `T`, or `Err` with the error. `Result` has one type parameter. The model gives the error no type.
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

`Array<T>` is a built-in entity. It has no variants, so `match` and `when` do not work on it. The name `*forEach` is the built-in way to act on what is inside a list.

### Other enums

A project or a plugin declares other enums, such as `Stay` and `Access<T>`. `match` and `when` work on every enum. Only the three built-in enums have a header keyword.

### Opaque values

A field can declare its value opaque. Nothing in this doc acts on an opaque value, and nothing goes into it: no name, no star, no `match` and no `when`. The reader gets the value as the function returned it. A field whose function returns a structure of its own, or a cell that a component writes to, declares its value opaque. The syntax for this declaration is not designed.

### `data`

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
  field Pet.chart to Async<Result<Chart>> {
    id
  }
`)(({ data }) => …);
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

## What acts on a field

For a selection, the reader gets a value of the field's declared type, with the object of the selection set in place of the named type. A layer comes off only when something written takes it. The layers come off from the outside in, one at a time.

Three things act on a selection, in this order:

1. The names in the row before the field, and the starred unwraps of the enclosing selection sets.
2. A `match` before the field.
3. The selections in the braces of the field.

```text
alias: *name *name field(arguments) { selections }
alias: match *name *name field(arguments) { arms }
```

### Names

A name is an identifier with `*` in front of it. Names stand in a row before the field. The name nearest to the field takes the outermost layer, the next name takes the next layer, and so on.

- The name of an `async` unwrap takes an `Async` and moves it to the selection set of that unwrap.
- The name of a `try` unwrap takes a `Result` and moves it to the selection set of that unwrap.
- The name of a `required` unwrap takes an `Option` and moves it to the selection set of that unwrap.
- `*forEach` takes a list. It is built in, and no header introduces it.

An unwrap introduces its name, and the author chooses the name. This doc uses `*await` for `async`, `*catch` for `try` and `*nonNull` for `required`. A name moves its layer to the selection set of the unwrap that introduced it, so with two `async` unwraps around a selection, the name decides which selection set gets the layer.

A written name is an error if the layer at its turn is not the layer that it takes. The row mirrors the layers of the field.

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

For `name: Async<Result<String>>`, `*await` is nearest to the field and takes the `Async`. `*catch` takes the `Result`. Nothing is left around `string`.

A row can take fewer layers than the field has:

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

```text
*await *catch name     // error: the outer layer of name is an Async, and *catch is nearest to the field
*nonNull name          // error: the outer layer of name is an Async
```

### `*forEach`

`*forEach` takes a list. The list is not moved to a selection set, because two lists do not combine into one. The list stays at the field, and the reader gets an array. The names to the left of `*forEach` act on each item of the list.

`Owner.pets` has the type `Async<Result<Option<Array<Option<Pet>>>>>`. One `Option` is outside the list, and one `Option` is around each item. The position of `*forEach` in the row says which one a name takes.

This row takes the outer `Option` alone:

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

The selection set is `None` if the owner has no list. An item that is `None` stays `None` in the array.

This row takes the outer `Option`, then the list, then the `Option` of each item:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    *nonNull *forEach *nonNull pets {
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

The selection set is `None` if the owner has no list, or if one item of the list is `None`. An empty list moves no layer, so the selection set is `Some`.

This row takes the outer `Option` and the list, and a `match` handles the `Option` of each item:

```ts
export const PetNames = iso(`
  field Owner.PetNames async* try* required(*nonNull) => {
    match *forEach *nonNull pets {
      None => {}
      Some => {
        name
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
        pets: ReadonlyArray<
          | { kind: 'Option.None'; value: {} }
          | { kind: 'Option.Some'; value: { name: string } }
        >;
      }>
    >
  >
>;
```

In all three, the starred keywords `async*` and `try*` take the `Async` and the `Result` of `pets` before the written names act.

### `match`

`match` stands before the row of names and the field. It replaces the selection set of the field with one arm for each variant, as today. `match` handles the outermost enum of what the names and the stars left. That enum is a layer, or the named type itself when no layer is left and the named type is an enum. `match` never handles another layer. The reader gets the value at the field, with a `kind` and a `value`.

Without a name, `match` is on the field's own outer layer:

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

A name can stand between `match` and the field. Here `*await` takes the `Async` of `chart`, and `match` is on the `Result` that is left:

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

The selection set waits for `chart`, and the failure of `chart` is handled at `chart`.

A nested `match` stands directly after `=>`, as today. Without a name, the `Async` of `chart` is handled at the field, and the selection set does not wait for it:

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

`match` on a layer that is not the outer one is an error. In this field, the outer layer of `chart` is an `Async`, and the arms are those of a `Result`:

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

`match` on a list is an error. `*forEach` takes the list first.

### A layer that nothing took

A layer that no name, no star and no `match` took stays around the object of the selection set.

```ts
export const OwnerPhone = iso(`
  field Pet.OwnerPhone async* try* {
    owner {
      phone
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<Result<{ owner: Option<{ phone: string }> }>>>;
```

The stars take the `Async` and the `Result` of `owner`. Nothing takes the `Option`, so it stays around `{ phone }`.

Without an unwrap, every layer stays:

```ts
export const OwnerPhone = iso(`
  field Pet.OwnerPhone {
    owner {
      phone
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  owner: Async<Result<Option<{ phone: Async<Result<string>> }>>>;
}>;
```

### The braces and `when`

Names, stars and `match` act on a field before its braces are read. The braces of a field are on the named type. Every selection in the braces is on that type.

`when` is one of the selections in the braces, next to the others. It therefore never acts on a layer of the field. `when` works where the named type itself is an enum. The reader gets one key for each `when`, and the key is `null` for another variant, as today.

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

## Unwraps

A header before the braces has one or more keywords, and each keyword is an unwrap. The keywords are `async`, `try` and `required`.

- `async` gives an `Async` around the object of the selection set.
- `try` gives a `Result` around the object of the selection set.
- `required` gives an `Option` around the object of the selection set.

### The two forms of a keyword

A keyword either introduces a name or has a star.

```text
async(*name) =>        async*
try(*name) =>          try*
required(*name) =>     required*
```

- A named keyword is followed by `=>`. It takes a layer only from a selection that has its name in the row.
- A starred keyword takes a layer from every selection in the selection set. The section about the star has the rule.

A header can have several keywords. The layers of the selection set nest in the written order, with the first keyword outside.

```text
async(*await) => { … }                          // Async<{ … }>
async(*await) => try(*catch) => { … }           // Async<Result<{ … }>>
try(*catch) => async(*await) => { … }           // Result<Async<{ … }>>
async* try* { … }                               // Async<Result<{ … }>>
async* try* required* { … }                     // Async<Result<Option<{ … }>>>
async* try* required(*nonNull) => { … }         // Async<Result<Option<{ … }>>>
```

A header can mix starred and named keywords. The starred keywords act on every selection, and a written name then acts on the outer layer that they left.

### The two places of an unwrap

A header stands after an alias inside a selection set. The alias is required. The value of the selection set is at that alias, and its selections are on the current record.

```ts
export const PetPage = iso(`
  field Root.PetPage(id: String) {
    card: async(*await) => try(*catch) => {
      *catch *await pet(id) {
        *catch *await name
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

A header also stands directly before the braces of a field. It comes after the parameters and the `to` of the declaration, and before the braces. The value of the selection set is the object in `data`.

```text
field Pet.PetCard async* try* { … }
field Root.favoritePet(id: String) to Pet async* try* { … }
field Pet.PetCard async(*await) => try(*catch) => { … }
```

```ts
data: ReadonlyCell<Async<Result<{ … }>>>;
```

### The value of an unwrapped selection set

Each keyword of a header is one layer of the selection set. The value of that layer follows from the layers that were moved to it.

- If every moved layer is `Ready`, `Ok` or `Some`, the layer of the selection set has that variant too. Its payload is what the later keywords of the header and the selection set give.
- If one moved layer is `Pending`, `Err` or `None`, the layer of the selection set has that variant.
- A layer that is inside a `Pending`, an `Err` or a `None` does not exist, and it does not count. For `name: Async<Result<String>>`, there is no `Result` while the `Async` is `Pending`.

The same rule holds for all three keywords. No enum has a rule of its own.

- An `async` unwrap is `Pending` while one `Async` that was moved to it is `Pending`. Otherwise it is `Ready`.
- A `try` unwrap is `Err` if one `Result` that was moved to it is `Err`. Otherwise it is `Ok`.
- A `required` unwrap is `None` if one `Option` that was moved to it is `None`. Otherwise it is `Some`.

The value is computed from the current values each time one of them changes.

### A pending part comes before a known error

Under `async* try*`, the `Async` is outside the `Result`. While one part is `Pending`, the selection set is `Pending`, also when another part has already failed.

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

### A `try` outside an `async`

A `Result` that is inside an `Async` can be moved to a `try` unwrap outside the `async` unwrap that gets the `Async`. The `try` unwrap is `Ok` while the part is pending, because the `Result` does not exist yet. It becomes `Err` when the part fails.

```ts
export const Weight = iso(`
  field Pet.Weight {
    outer: try(*catch) => {
      inner: async(*await) => {
        *catch *await chart {
          weight
        }
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<{
  outer: Result<{ inner: Async<{ chart: { weight: number } }> }>;
}>;
```

```ts
// chart is Pending
{ kind: 'Result.Ok', value: { inner: { kind: 'Async.Pending', value: null } } }

// chart is Ready with Err
{ kind: 'Result.Err', value: error }

// chart is Ready with Ok
{
  kind: 'Result.Ok',
  value: { inner: { kind: 'Async.Ready', value: { chart: { weight: 4 } } } },
}
```

With the keywords in the other order, the selection set makes no statement about the `Result` while the part is pending:

```text
both: async(*await) => try(*catch) => {
  *catch *await chart { weight }
}
```

```ts
both: Async<Result<{ chart: { weight: number } }>>;
```

### A failure goes to the nearest enclosing `try`

A `Result` goes to the nearest enclosing selection set that has a `try`, also out of an inner one that has only an `async`.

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

The `Async` of `tagline` goes to `later`. The `Result` of `tagline` goes to the header of the field. If `tagline` fails, the whole profile is `Err`.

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

To keep the failure in its section, the inner selection set gets a `try` of its own:

```text
later: async* try* {
  tagline
}
```

```ts
later: Async<Result<{ tagline: Option<string> }>>;
```

## The star

A starred keyword acts on every selection in its selection set, at any depth. It also acts on the selections inside other unwrapped selection sets that are written in its selection set.

For each selection, the starred keywords act in the order of the header. Each keyword acts at most once, on the outer layer that is left. A keyword that does not fit that layer is skipped.

Under `async* try*`, the rule gives these results:

- `Async<Result<T>>` becomes `T`. `async*` takes the `Async`, and `try*` takes the `Result`.
- `Async<T>` becomes `T`. `try*` is skipped.
- `Result<T>` becomes `T`. `async*` is skipped.
- `Result<Async<T>>` becomes `Async<T>`. `async*` is skipped, because the outer layer is the `Result`. `try*` takes the `Result`. The `Async` stays at the field.

Under `try* async*`, the same rule gives the mirrored results: `Result<Async<T>>` becomes `T`, and `Async<Result<T>>` becomes `Result<T>`.

A starred keyword is the same as its name written before every selection where it fits. The following two fields are the same. The first one has stars:

```ts
export const Paperwork = iso(`
  field Pet.Paperwork async* try* {
    records {
      vaccinations
      lastVisit
    }
    insurance {
      claims
      provider
    }
  }
`)(({ data }) => …);
```

The second one has names:

```ts
export const Paperwork = iso(`
  field Pet.Paperwork async(*await) => try(*catch) => {
    *catch records {
      *catch vaccinations
      *catch *await lastVisit
    }
    *catch *await insurance {
      *catch claims
      *catch *await provider
    }
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<
  Async<
    Result<{
      records: Async<{ vaccinations: Async<string>; lastVisit: string }>;
      insurance: { claims: Async<number>; provider: string };
    }>
  >
>;
```

- `records`, `vaccinations` and `claims` have the type `Result<Async<T>>`. Their `Result` goes to the selection set, and their `Async` stays at the field.
- `insurance`, `lastVisit` and `provider` have the type `Async<Result<T>>`. Both layers go to the selection set.
- The star also acts on the selections below `records`, although `records` kept its `Async`. `lastVisit` exists only when `records` is `Ready`. From then on its `Async` counts for the selection set, so the selection set is `Pending` again until `lastVisit` is `Ready`.

### `required*`

`required*` takes the `Option` of every selection in the selection set, at any depth. One `None` anywhere in the selection set makes the whole selection set `None`.

### A star and other unwraps

A star acts on the selections inside another selection set that is written in its selection set. A nearer selection set with a keyword of the same kind takes over for the selections inside it. The keywords of an enclosing header act before the keywords of a header inside it.

```ts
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
`)(({ data }) => …);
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

The header of the field takes the `Async` and the `Result` of `owner` and of `phone`. `withOwner` then takes the `Option` of `owner`. `tagline` is outside `withOwner`, so its `Option` stays.

In `later: async* { tagline }` above, `later` has a keyword of the same kind as the header of the field. It takes the `Async` of `tagline`, and the `async*` of the field does not.

### A star and `match`

A star acts before a `match` on the same selection. `match` is on the outer layer of what the star left.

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

A `match` on a layer that a star took is an error. In this field, `async*` took the `Async` of `stay`:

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

An author who handles the `Async` of one field at that field writes the header with a name, and leaves the name off that field.

### A star and a nested `fn`

A star does not go into a nested `fn`. A name of an enclosing selection set cannot be written in a nested `fn`.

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

The stars act on `pet` and on the `name` below it. They do not act on `pets` or on the `name` below `pets`. In the value of a call of `loadPets`, these two selections keep their layers:

```ts
pets: Async<Result<ReadonlyArray<{ name: Async<Result<string>> }>>>;
```

A name of the enclosing selection set in a nested `fn` is an error:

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

## The GraphQL case

Every GraphQL field is `Async<Result<T>>` or `Async<Result<Option<T>>>`. The header `async* try*` takes both layers of every field, and the `Option` of a nullable field stays where it is.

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

Every field is required. One null anywhere makes the whole value `None`.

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

The two stars take the `Async` and the `Result` of `owner`, and `*nonNull` takes the `Option` that is left. `tagline` has no name, so its `Option` stays.

### A `required*` unwrap inside the field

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

### GraphQL fields and REST fields in one selection set

The same header works for fields with other layers. A keyword that does not fit a field is skipped for that field.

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

- `settings: Async<Settings>` and `theme: Async<String>` give their `Async` to the selection set. `try*` is skipped.
- `pet: Async<Result<Option<Pet>>>` gives its `Async` and its `Result` to the selection set. The `Option` stays around `{ name }`.
- `fooRest: Async<Foo>` gives its `Async` to the selection set.
- `barRest: Result<Option<String>>` gives its `Result` to the selection set. `async*` is skipped. The `Option` stays.

## Lists

A selection set after a field with a list applies to each item of the list, as today. The reader gets an array with the object for each item.

A selection below a list exists once for each item. Each of these has its own layers, and a name or a star moves the layer of every item to the selection set.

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

`pets: Async<Result<Array<Pet>>>` gives its `Async` and its `Result` to the selection set, and the list stays at the field. `name` exists once for each pet. The selection set is `Pending` while the `name` of one pet is `Pending`, and it is `Err` if the `name` of one pet is `Err`.

A layer inside the list of the field's own type is taken with `*forEach`, as the section about `*forEach` shows.

## Run time

### What is constructed

Nesting alone decides what is constructed, and when.

- All selections on one record are constructed together. The value of one selection never delays or prevents the construction of another selection on the same record. The requests of these selections therefore run in parallel.
- What is below a field is constructed only for the current variant of each of its layers. Below a value that is `Pending`, `Err` or `None`, the selection set of the field is not constructed, because there is no record to construct it on. The arms of a `match` and the selections under a `when` are constructed only for the current variant, as today.
- When a value changes its variant, what was constructed for the old variant is cleaned up, and what belongs to the new variant is constructed.

In `HomePage` above, `settings`, `pet` and `fooRest` are on the same record, so their three requests start at the same time. `theme` is below `settings`, so it is constructed when `settings` is `Ready`. If `pet` fails, `settings` and `fooRest` are constructed all the same.

### What the reader gets

Unwraps, names, stars, `match` and `when` decide only what the reader gets. They never change what is constructed or when. Under `try*` with two selections, the second one is constructed also when the first one is `Err`, and the selection set is `Err`.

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

`settings` and `pets` are below `admin`. They are constructed only when `admin` is `Granted`, so no request for them is sent before that. A guard of the type `Async<Access<Root>>` makes everything below it wait for the answer.

## What changes in the language and the run time

- `Result<T, E>` becomes `Result<T>`.
- `built_ins.iso` declares `Async<T>`.
- `*` becomes a token of the iso parser.
- A selection can have a row of names before the field.
- A selection set can have a header, after an alias and in a field declaration.
- `async`, `try` and `required` are keywords of a header.
- No field returns a `PromiseWrapper`. A field that loads data has a type with `Async`, and one that can fail has a type with `Result`.
- The framework subscribes to a cell that the function of a field returns.
- The object in `data` can change without a second call of a function.
- The braces after a field with a layer are on the named type. `owner { when Some { phone } }` becomes `owner { phone }` or a `match`.
- A field that is declared on a layered type cannot be selected through a field of that type.

## Not decided

- No syntax declares a value opaque yet.
- No syntax declares the layers of a scalar client field yet.
- It is not decided whether a nested `fn` can have a header of its own, and whether a call of a `fn` returns a cell.
- It is not decided whether a starred keyword takes a layer that is inside a list of the field's own type.
- It is not decided which error a `try` unwrap has when two of the values that were moved to it failed.
- An enum that a project or a plugin declares has no header keyword yet.
