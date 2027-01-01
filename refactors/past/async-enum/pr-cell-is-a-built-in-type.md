# `Cell<T>` is a built-in type with a TypeScript type

This PR declares the entity `Cell<T>` in `built_ins.iso`, next to `Array<T>`, and gives it the TypeScript type `ReadonlyCell<T>` of `@isograph/runtime`. `Cell` is an entity like every other one, so it can be written wherever a type can: after `to`, in the type of a parameter, of a member and of a payload, and as a type argument. `President.funFact` of the presidents demo declares its cell. It is PR 2 of [enum-block-prs.md](../../pending/async-enum/enum-block-prs.md).

```iso
entity Cell<T> @readonly @provided @description(
  "A value of the type `T` that can change."
)
```

```rust
// crates/iso_types/src/built_in.rs
pub enum OpaqueBuiltIn { Array, Boolean, Cell, Number, Root, String, Unit }

// crates/typescript_artifacts/src/native_type.rs
pub(crate) enum NativeType { String, Number, Boolean, Array, Cell, Null }
```

`IsoType` and `FieldType` do not change. `OpaqueBuiltIn` and `NativeType` get a variant, as they have one for `Array`, because they are how a provided entity gets its TypeScript type. In `iso_type_alias.rs`, `typescript_type` writes `ReadonlyCell` for the entity and imports it from `@isograph/runtime`.

## One declaration from start to end

```ts
export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) to Cell<Async<Result<String>>> @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).funFact`, () => {
    const [wrapper, cancel] = cache.fetch<string>(`/fun-fact?id=${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);
```

1. The parser returns a type annotation with the name `Cell` and one type argument, as for every other type.
2. The compiler finds the entity `Cell` of `built_ins.iso`, checks the number of its type arguments, and returns an `Entity` with the name `Cell`, as it returns one with the name `Array` for `Array<Pet>`.
3. The overload of `iso` for `funFact` demands a function that returns an `ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<string>>>>>`.
4. `loaded(wrapper)` is a `ReadonlyCell<Async<Result<string>>>`, and `applyDirectly` makes the `ConstructedField` whose record is that cell.
5. `RevealFunFact` selects `funFact` without braces and without a `match`, so it reads the record as it is. `state.funFact` is the `ReadonlyCell<Async<Result<string>>>`, and the component reads it with `useCell`.

## What follows

- The function of a field with `to Cell<Async<Result<String>>>` returns a `ConstructedField` whose record is the cell. `latestRecord(loaded(…))` is a type error there, because its record is the value in the cell.
- Braces on a field with `to Cell<Async<Result<Pet>>>` are on the `Cell`, so `friend { name }` is the error "Field `Cell<Async<Result<Pet>>>.name` is not defined." A `match` on it is the error that an opaque entity has no variants to match. Braces that select from the value in the cell, and a message of its own for a `match`, come with [pr-field-types-start-with-cell.md](../../pending/async-enum/pr-field-types-start-with-cell.md).
- For a member of a struct, as in `struct Kennel { favorite: Cell<Pet> }`, a later PR, [pr-member-braces-go-through-cells-and-lists.md](../../pending/async-enum/pr-member-braces-go-through-cells-and-lists.md), makes braces that select from the value in the cell valid. Without braces, the reader gets the value of the member, which is a `ReadonlyCell<Pet>`.
- A field can be declared on `Cell<T>`, as on every entity, and braces on a field of the type `Cell<Pet>` can select it.
- `to Cell<_>` and `to Cell<Async<Result<_>>>` infer the exact type at the `_`. With `to Cell<_>`, a cell with `set` reaches the reader as a `ReadonlyCell`, without `set`. So `President.isFavorite` and `President.zoom`, whose readers call `set`, have no `to`.
- No value that iso can write is a cell, so an argument for a parameter of the type `Cell<String>` is a variable of that type.
- An entity `Cell` of a project is the error "Entity `Cell` is defined more than once.", and a type parameter `Cell` is an error because it has the name of a type.
- Hover, go to definition and completion of a type work for `Cell` with the code for every entity.
