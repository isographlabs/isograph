# The type after `to` says where the cells are and where the opaque part begins

The type that a field declares after `to` says what the function of the field returns, at which positions the executor subscribes to a cell, and on which part nothing acts. It does this with two additions to the types: `Cell<T>` and `_`. Nothing here is built, and no part of it has run.

## The two additions

- `Cell<T>` is a layer, like `Option<T>` and `Array<T>`. It can stand at any position of a type. The function returns a `ReadonlyCell` at this position, and the executor subscribes to it there.
- `_` stands where a named type can stand. The compiler knows nothing about what is there. TypeScript alone knows its type, from the function of the field. Nothing acts on a `_`, and nothing goes into it.
- A field without `to` has the type `_`.

The executor subscribes to exactly the cells that are written as `Cell`. It never looks at a returned value to find out whether it is a cell. A cell that is part of a `_` is not written, so the executor passes it on, and the reader gets the cell. `Cell<Cell<T>>` is valid: the executor subscribes to the outer cell, and then to the cell that it holds.

`Cell` and `_` can be written only in the type after `to` of a field. The type of a parameter, of a member of a struct and of the payload of a variant has neither. The formatter prints a written `to _` as it is, and adds none to a field without `to`.

## What the function returns and what the reader gets

- `Cell<T>`: the function returns a `ReadonlyCell` of what it returns for `T`. The reader gets what it gets for `T`.
- `Array<T>`: the function returns a `ReadonlyArray` of what it returns for `T`. The reader gets a `ReadonlyArray` of what it gets for `T`.
- `Option<T>` or another enum: the function returns the enum of what it returns for `T`. The reader gets the enum of what it gets for `T`.
- A named type such as `Pet`: the function returns the record of a pet. The reader gets the object of its selection set, or the record if it has none.
- `_`: the function returns a value of a type that only TypeScript knows. The reader gets that value as the function returned it.

The reader gets no cell for a `Cell` that is written. The `data` of the reader is one cell, as [data-as-one-cell.md](./data-as-one-cell.md) says, and it holds a new object whenever a written `Cell` below it changes.

## `Option` and `Cell`

```text
// No cell. The pet that the app was opened with. It is there or not, and it never changes.
field Root.launchPet to Option<Pet>
  the function returns  Option<Pet>

// A cell outside. The favorite pet. The user can choose one, change it or clear it.
field Root.favoritePet to Cell<Option<Pet>>
  the function returns  ReadonlyCell<Option<Pet>>

// A cell inside. A kennel has a scale or it has none, and that never changes. The weight on it changes.
field Kennel.weight to Option<Cell<Number>>
  the function returns  Option<ReadonlyCell<number>>

// Both. The kennel of the favorite pet can change, and the weight on its scale can change.
field Root.favoriteWeight to Cell<Option<Cell<Number>>>
  the function returns  ReadonlyCell<Option<ReadonlyCell<number>>>

// A cell that is passed on. Only a pet with a photo has a zoom, and a component writes to it.
field Pet.zoom to Option<_>
  the function returns  Option<Cell<number>>
```

- In the first four, the reader gets an `Option` with no cell in it. In the last, the reader gets `Option<Cell<number>>` and calls `set` on the cell.
- For `Cell<Option<Pet>>`, the executor subscribes when it constructs the field. For `Option<Cell<Number>>`, it subscribes only for `Some`, after it has read the `Option`.
- A component is a field with the type `_`. Its function returns the component, and no cell is made for it.

```tsx
// Root.favoritePet: Cell<Option<Pet>>
// Pet.name: Cell<Async<Result<String>>>
export const HomePage = iso(`
  field Root.HomePage => {
    match favoritePet {
      None => {}
      Some => {
        name
      }
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const { favoritePet } = useCell(data);
    // favoritePet: Option<{ name: Async<Result<string>> }>
    return favoritePet.kind === 'Option.None' ? (
      <NoFavorite />
    ) : (
      <Name name={favoritePet.value.name} />
    );
  };
});
```

## `Array` and `Cell`

```text
// A cell outside. The pets of a person. A pet can be added or removed.
field Person.pets to Cell<Array<Pet>>

// A cell inside. A kennel block has six kennels, and that never changes. The pet in each one changes.
field Block.occupants to Array<Cell<Option<Pet>>>
```

- For `Cell<Array<Pet>>`, each change gives the executor a whole new array. [data-as-one-cell.md](./data-as-one-cell.md) has the open decision about which items it keeps.
- For `Array<Cell<Option<Pet>>>`, the executor subscribes to each item, and a change in one item constructs only that item again.

## The selection set does not know `Cell`

The type after `to` says two things. It says what the type of the value is, and it says at which positions the function returns a cell. The type of the value is the type after `to` without its `Cell` layers. A selection set, a `match`, an enum in front of a block and a `*name` entry before a field act on the type of the value. `match favoritePet` above is on the `Option`. A `Cell` gets no entry before a field, and a starred enum removes its layers on both sides of a `Cell`. Only two things read a `Cell`: the type of the function, and the executor.

A `_` is part of the type of the value, because it is where a selection set ends.

## The fields of the GraphQL plugin

Every field of the GraphQL plugin is one cell of the store around `Async<Result<…>>`. The plugin declares that:

```text
Pet.name: String!         to Cell<Async<Result<String>>>
Pet.tagline: String       to Cell<Async<Result<Option<String>>>>
Query.pet(id: ID!): Pet   to Cell<Async<Result<Option<Pet>>>>
Person.pets: [Pet!]!      to Cell<Async<Result<Array<Pet>>>>
```

Today it declares these types without `Cell`, and `to Pet` for `Person.pets` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L395)). Its functions give the reader a `ReadonlyCell<Async<Result<…>>>` in every case ([readField.ts](../../../crates/graphql_plugin/src/readField.ts), [readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts)).

## The PRs

1. `_` is a type, and a field without `to` has it. [opaque-type-underscore.md](./opaque-type-underscore.md) is its doc. It changes no behavior, because a field without `to` is passed on as its function returned it today.
2. `Cell<T>` is a type. The plugins and the demos declare it where a function returns a cell. This PR changes no behavior, and it depends on the decisions below.
3. The executor subscribes where a `Cell` is written, and `data` is one cell. [data-as-one-cell.md](./data-as-one-cell.md) is its doc.

## Not decided

- How does the compiler hold the type after `to`?
  - `Cell` is declared in `built_ins.iso` as `entity Cell<T> @provided`, like `Array<T>`, and the type after `to` is an `IsoType`. A check rejects a `Cell` in every other type.
  - The type after `to` is a type of its own in the compiler, and only it can hold a `Cell`. A function gives the type of the value from it. No check is needed, because no other type can hold a `Cell`.
- How does the plan say at which positions of a field's type a `Cell` is written? The executor needs it for each field, and the plan grows with it.
