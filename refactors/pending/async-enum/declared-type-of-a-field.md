# The type after `to` says where the cells are and where the opaque part begins

The type that a field declares after `to` says what the function of the field returns, at which positions of that value a cell stands, and on which part nothing acts. It does this with two additions to the types: `Cell<T>` and `_`. Nothing here is built, and no part of it has run. The Rust in this doc is derived from reading the code, and no compiler has checked it.

## The two additions

- `Cell<T>` is a layer, like `Option<T>` and `Array<T>`. It can stand at any position of a type. The function returns a `ReadonlyCell` at this position.
- `_` stands where a named type can stand. The compiler knows nothing about what is there. TypeScript alone knows its type, from the function of the field. Nothing acts on a `_`, and nothing goes into it.
- A field without `to` has the type `_`.

The function returns a cell exactly where `Cell` is written. The executor never looks at a returned value to find out whether it is a cell. It passes a cell on, and the reader gets the cell, unless a block removes the layer. A cell that is part of a `_` is not written, so no block removes it. `Cell<Cell<T>>` is valid, and its function returns a cell that holds a cell.

`Cell` and `_` can be written only in the type after `to` of a field. The type of a parameter, of a member of a struct and of the payload of a variant has neither. The formatter prints a written `to _` as it is, and adds none to a field without `to`.

## What the function returns and what the reader gets

- `Cell<T>`: the function returns a `ReadonlyCell` of what it returns for `T`. The reader gets a `ReadonlyCell` of what it gets for `T`.
- `Array<T>`: the function returns a `ReadonlyArray` of what it returns for `T`. The reader gets a `ReadonlyArray` of what it gets for `T`.
- `Option<T>` or another enum: the function returns the enum of what it returns for `T`. The reader gets the enum of what it gets for `T`.
- A named type such as `Pet`: the function returns the record of a pet. The reader gets the object of its selection set, or the record if it has none.
- `_`: the function returns a value of a type that only TypeScript knows. The reader gets that value as the function returned it.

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

- Without a block, the reader gets each of these values as the function returned it. In the last one, the cell is not written, so no block removes it, and the reader calls `set` on it.
- A component is a field with the type `_`. Its function returns the component, and no cell is made for it.
- `Cell*` in front of a selection set removes the `Cell` layers of its selections and puts one `Cell` around its object, as in `HomePage`.

```tsx
// Root.favoritePet: Cell<Option<Pet>>
// Pet.name: Cell<Async<Result<String>>>
export const HomePage = iso(`
  field Root.HomePage => Cell* {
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

## A block removes a `Cell`

A `Cell` is a layer that a block can remove, as it removes an enum layer. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has the rules.

## The fields of the GraphQL plugin

Every field of the GraphQL plugin is one cell of the store around `Async<Result<…>>`. The plugin declares that:

```text
Pet.name: String!         to Cell<Async<Result<String>>>
Pet.tagline: String       to Cell<Async<Result<Option<String>>>>
Query.pet(id: ID!): Pet   to Cell<Async<Result<Option<Pet>>>>
Person.pets: [Pet!]!      to Cell<Async<Result<Array<Pet>>>>
```

Today it declares these types without `Cell`, and `to Pet` for `Person.pets` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L395)). Its functions give the reader a `ReadonlyCell<Async<Result<…>>>` in every case ([readField.ts](../../../crates/graphql_plugin/src/readField.ts), [readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts)).

## How the compiler holds the type after `to`

The type after `to` is a `FieldType`. It is a type of its own next to `IsoType`, and only it can hold a `Cell` or a `_`.

```rust
// crates/iso_types/src/iso_type.rs. `IsoType` does not change.
// The type of the arguments of an `EntityType` becomes a type parameter.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType<TArgument = IsoType> {
    name: EntityName,
    arguments: Vec<TArgument>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display)]
pub enum FieldType {
    #[strum(to_string = "Cell<{0}>")]
    Cell(Box<FieldType>),
    #[strum(transparent)]
    Entity(EntityType<FieldType>),
    #[strum(transparent)]
    Parameter(TypeParameterName),
    #[strum(transparent)]
    Opaque(OpaqueType),
}

impl From<IsoType> for FieldType { … }
impl FieldType {
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, FieldType>) -> Option<FieldType>;
}

// crates/iso_types/src/matching.rs
pub fn match_parent(parent: &IsoType, record: &FieldType) -> Option<BTreeMap<TypeParameterName, FieldType>>;
```

- An `IsoType` is the type of a parameter, of a member, of a payload, of the parent of a field and of a type argument that a selection writes. It cannot hold a `Cell` or a `_`, so no check rejects them there.
- `Option<Cell<Pet>>` is an `EntityType<FieldType>`. `OpaqueType` is the `_` of one field, as [opaque-type-underscore.md](./opaque-type-underscore.md) says, and its `arguments` are `FieldType`s.
- `Cell` is a variant, and `built_ins.iso` declares no entity `Cell`. Only the function that resolves the type after `to` gives the name `Cell` this meaning, and every reader of a `FieldType` has an arm for the variant.
- A selection set, a `match`, a block and an entry before a field act on the `FieldType` as it is, with its `Cell` layers. No function computes a second type from it for them. Until a block can remove a `Cell`, PR 2 has one open decision about the `Cell` layers at the outside of a field's type, in [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md#decisions-needed-before-the-build).
- One thing is computed from a `FieldType`, and that is the TypeScript type. It has a `ReadonlyCell<…>` at each `Cell`, the alias of PR 1 at a `_`, and the type of the entity everywhere else.

```text
field Root.favoritePet to Cell<Option<Pet>>

// what `field_type` returns, and the type of a selection of the field
FieldType::Cell(FieldType::Entity(Option<Pet>))
// the TypeScript type of what the function returns, and of what the reader gets for `favoritePet` without a block
ReadonlyCell<Option<Pet>>
// what the reader of `HomePage` above gets, with `Cell*` and the `match`
ReadonlyCell<{ favoritePet: Option<{ name: Async<Result<string>> }> }>
```

## What follows

- A `Cell` in the type of a parameter, of a member, of a payload or of the parent of a field is resolved as an entity, and the error is today's "Entity `Cell` is not defined." A `_` there is the error "`_` can only stand in the type after `to` of a field.", which the function that resolves a written type to an `IsoType` reports. `to Cell<Pet, Pet>` is the error "Wrong number of type arguments: `Cell` takes 1, and this type passes 2."
- `Field::target` of a plugin is an `Option<FieldType>`. `Field::parent`, `FieldParameter::type_`, `Member::type_`, `Variant::payload`, `EntityBody::Wrapper` and `PluginStep::globals` stay an `IsoType`. A plugin passes a type that it has to `FieldType::from`, and puts `FieldType::Cell` around the result.
- A member and a payload are declared with an `IsoType`. The type of a selection of a member, and of the payload in an arm, is that type with the type arguments of the record, and these are `FieldType`s. With `struct Edge<T> { node: T }`, `node` below `to Edge<Cell<Pet>>` has the type `Cell<Pet>`, and below `to Edge<_>` it has the `_` of that field. So the bindings of type parameters, the type arguments of a selection and the record that a selection set is on are `FieldType`s.
- The parent of a field is an `IsoType`, so `field Option<Pet>.describe` is not on a record of the type `Option<Cell<Pet>>`, whose value holds a cell. `field<T> Option<T>.describe` is on it with `Cell<Pet>` for `T`, and its function receives the cell.
- `field_type` returns a `DiagnosticResult<FieldType>`, and the `_` of the field for a declaration without `to`. `field_target` returns `None` if the type is exactly `_`. `SelectableKind` keeps `Opaque` and `To`. A type with a layer around a `_`, such as `Cell<_>`, is `To`, as `Async<Result<_>>` is in PR 1.
- The parser does not change. A written type stays a name with type arguments, and `Cell<Option<Pet>>` parses today ([types.rs](../../../crates/isograph_parser/src/types.rs#L17-L26)). The formatter, `IsoType`, and the check of a value against a type do not change either. PRs 1 and 2 change nothing in the plan and at run time.
- `Cell` is no entity, so hover, completion after `to` and go to definition do nothing for it unless a PR adds that. The PR doc builds neither hover nor completion, and the owner has not decided whether a PR adds them.

## The PRs

1. `_` is a type, and a field without `to` has it. [opaque-type-underscore.md](./opaque-type-underscore.md) has its description. It adds `FieldType` with the variants `Entity`, `Parameter` and `Opaque`, and the type parameter of `EntityType`. It changes no behavior, because a field without `to` is passed on as its function returned it today.
2. `Cell<T>` is a type. [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md) has its description. It adds the variant `Cell`, and the plugins and the demos declare it where a function returns a cell. Nothing changes at run time.
3. A block removes `Cell` layers. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) and [data-as-one-cell.md](./data-as-one-cell.md) have the design and the descriptions of these PRs.

## Not decided

- A parameter can get a type with a `Cell` or a `_` when the type arguments of the record are put in. With `field<T> Edge<T>.withFallback(fallback: T)`, a selection below `to Edge<Cell<Pet>>` has a parameter of the type `Cell<Pet>`. The check of a value takes an `IsoType` ([lib.rs](../../../crates/iso_value_check/src/lib.rs#L89-L165)), and no value that iso can write is a cell or has a type that only TypeScript knows. PR 1 meets this first, with `_`.
  - The selection is an error with a new message at the argument. This needs one function from a `FieldType` to an `Option<IsoType>`.
  - The argument is not checked, as an argument is not checked today when the type of its parameter has an error. The function then receives a value that its TypeScript type does not describe.
- A project can declare an entity or a type parameter with the name `Cell`.
  - After `to`, a type parameter in scope is resolved first, as for every name today ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L376-L390)), then `Cell` is the layer, and an entity `Cell` of the project cannot be written after `to`. This adds no check, and the PR doc builds it.
  - The name is reserved, and a declaration of an entity or a type parameter `Cell` is an error with a new message.
- The TypeScript type at a `Cell` with a `_` inside is not verified. `ReadonlyCell<T>` has no brand, and `T` stands only where the cell gives a value out ([cell.ts](../../../libs/isograph-runtime/src/cell.ts#L3-L8)), so a `ReadonlyCell<typeof BiographyPanel>` should be assignable to a `ReadonlyCell<unknown>`, and `Cell<_>` should need no special form. No one has run this through TypeScript. `Async` and `Result` have a brand, and the session that builds PR 1 found with TypeScript 5.6.3 that `Async<Result<typeof BiographyPanel>>` is not assignable to `Async<Result<unknown>>`. `Cell<Async<Result<_>>>` therefore needs the form of PR 1 inside the cell. PRs 1 and 2 keep `ConstructedField`, so this is decided with the PR that lets a function return the cell itself.
- The PR for `_` fixes the name of the enum that this doc writes as `FieldType`, and of its variants.
