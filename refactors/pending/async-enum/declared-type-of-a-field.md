# The type after `to` says where the cells are and where the opaque part begins

The type that a field declares after `to` says what the function of the field returns, at which positions of that value a cell stands, and on which part nothing acts. It does this with two additions to the types: `Cell<T>` and `_`. Nothing here is built, and no part of it has run. The Rust in this doc is derived from reading the code, and no compiler has checked it.

## The two additions

- `Cell<T>` is a built-in entity and a layer, like `Array<T>`. It can stand at any position of a type. The function returns a `ReadonlyCell` at this position.
- `_` stands where a named type can stand. The compiler knows nothing about what is there. TypeScript alone knows its type, from the function of the field. Nothing acts on a `_`, and nothing goes into it.
- A field without `to` has the type `_`.

The function returns a cell exactly where `Cell` is written. The executor never looks at a returned value to find out whether it is a cell. It passes a cell on, and the reader gets the cell, unless a block removes the layer. A cell that is part of a `_` is not written, so no block removes it. `Cell<Cell<T>>` is valid, and its function returns a cell that holds a cell.

`_` can be written only in the type after `to` of a field. The type of a parameter, of a member of a struct and of the payload of a variant has none. `Cell` is an entity like every other one, and it can be written in every type. The formatter prints a written `to _` as it is, and adds none to a field without `to`.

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

- For `Cell<Array<Pet>>`, the cell holds a whole new array after each change. [data-as-one-cell.md](./data-as-one-cell.md#not-decided) has the open decision about which items are kept.
- For `Array<Cell<Option<Pet>>>`, each item is a cell of its own, and a change in one item constructs only that item again. The executor subscribes to none of them.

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

Today it declares these types without `Cell`, and `to Pet` for `Person.pets` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L395)). Its functions give the reader a `ReadonlyCell<Async<Result<…>>>` in every case ([readField.ts](../../../crates/graphql_plugin/src/readField.ts), [readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts)). The GraphQL plugin and the presidents demo get their declarations with `Cell` in the PR of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md), together with `Cell*` in front of each reader, because a `match` on such a field is an error while its `Cell` stays.

## How the compiler holds the two additions

`Cell` is a built-in entity. `built_ins.iso` declares `entity Cell<T>` with `@provided`, as it declares `Array<T>`, and a type with a cell is an `IsoType::Entity` with the name `Cell`. No enum of the compiler has a variant for it. Where the compiler has to know that a layer is a cell, it compares the name of the entity with the name of the built-in, as it does with `ARRAY` for a list.

`_` is no entity. The type after `to` is a `FieldType`, which is a type of its own next to `IsoType`, and only it can hold a `_`. The enum has a type parameter for what stands at a `_`. `FieldType<()>` is the declared type, from a literal or from a plugin, and a `_` in it is `Opaque(())`. `FieldType<OpaqueType>` is what the memo `field_type` returns, and each `_` in it is the `OpaqueType` of one field.

```rust
// crates/iso_types/src/iso_type.rs. `IsoType` does not change.
// The type of the arguments of an `EntityType` becomes a type parameter.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
#[display("{name}{}", type_arguments_text(arguments))]
pub struct EntityType<TArgument = IsoType> {
    name: EntityName,
    arguments: Vec<TArgument>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::From, strum::Display)]
pub enum FieldType<TOpaque = OpaqueType> {
    #[strum(transparent)]
    #[from]
    Entity(EntityType<FieldType<TOpaque>>),
    #[strum(transparent)]
    #[from]
    Parameter(TypeParameterName),
    #[strum(to_string = "_")]
    Opaque(TOpaque),
}

impl<TOpaque> From<IsoType> for FieldType<TOpaque> { … }
impl FieldType {
    pub fn substitute(&self, substitution: &BTreeMap<TypeParameterName, FieldType>) -> Option<FieldType>;
}

// crates/iso_types/src/matching.rs
pub fn match_parent(parent: &IsoType, record: &FieldType) -> Option<BTreeMap<TypeParameterName, FieldType>>;
```

- An `IsoType` is the type of a parameter, of a member, of a payload, of the parent of a field and of a type argument that a selection writes. It cannot hold a `_`, so no check rejects one there.
- `Option<Cell<_>>` is an `EntityType<FieldType>`. `OpaqueType` is the `_` of one field, as [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md) says, and its `arguments` are `FieldType`s.
- A selection set, a `match`, a block and an entry before a field act on the type as it is, with its `Cell` layers. No function computes a second type from it for them. The braces of a selection go through a `Cell` that stays, and a `match` on a field whose `Cell` stays is an error, because a cell has no variants ([cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#a-selection-set-without-cell-in-front)).
- One thing is computed from the type, and that is the TypeScript type. It has a `ReadonlyCell<…>` at each `Cell`, the alias of the PR for `_` at a `_`, and the type of the entity everywhere else.

```text
field Root.favoritePet to Cell<Option<Pet>>

// what `field_type` returns, and the type of a selection of the field
FieldType::Entity(Cell<Option<Pet>>)
// the TypeScript type of what the function returns, and of what the reader gets for `favoritePet` without a block
ReadonlyCell<Option<Pet>>
// what the reader of `HomePage` above gets, with `Cell*` and the `match`
ReadonlyCell<{ favoritePet: Option<{ name: Async<Result<string>> }> }>
```

## What follows

- A `_` in the type of a parameter, of a member, of a payload or of the parent of a field is the error "`_` can only stand in the type after `to` of a field.", which the function that resolves a written type to an `IsoType` reports. A `Cell` there is valid. `to Cell<Pet, Pet>` is the error "Wrong number of type arguments: `Cell` takes 1, and this type passes 2."
- `Field::target` of a plugin is an `Option<FieldType<()>>`. `Field::parent`, `FieldParameter::type_`, `Member::type_`, `Variant::payload`, `EntityBody::Wrapper` and `PluginStep::globals` stay an `IsoType`. A plugin passes a type that it has to `FieldType::from`.
- A member and a payload are declared with an `IsoType`. The type of a selection of a member, and of the payload in an arm, is that type with the type arguments of the record, and these are `FieldType`s. With `struct Edge<T> { node: T }`, `node` below `to Edge<_>` has the `_` of that field. So the bindings of type parameters, the type arguments of a selection and the record that a selection set is on are `FieldType`s.
- A parameter can get the type `_` when the type arguments of the record are put in. With `field<T> Edge<T>.withFallback(fallback: T)`, a selection below `to Edge<_>` has a parameter of the type `_`. An argument for it is the error "The expected type is `_`. No value can be passed to a `_`."
- `field Option<Pet>.describe` is not on a record of the type `Option<Cell<Pet>>`, whose value holds a cell. `field<T> Option<T>.describe` is on it with `Cell<Pet>` for `T`, and its function receives the cell.
- `field_type` returns a `DiagnosticResult<FieldType>`, and the `_` of the field for a declaration without `to`. `field_target` returns `None` if the type is exactly `_`. `SelectableKind` keeps `Opaque` and `To`. A type with a layer around a `_`, such as `Cell<_>`, is `To`, as `Async<Result<_>>` is in the PR for `_`.
- The parser does not change for `Cell`. A written type stays a name with type arguments, and `Cell<Option<Pet>>` parses today ([types.rs](../../../crates/isograph_parser/src/types.rs#L17-L26)). The PR for `Cell` and the PR for `_` change nothing in the plan and at run time.
- `Cell` is a declared entity, so hover, completion of a type and go to definition work for it as for `Array`, with no code of their own. An entity `Cell` of a project or of a plugin is a second definition, and a type parameter `Cell` has the name of a type. Both are errors today.

## The PRs

1. `Cell<T>` is a built-in type. [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) has its description. It adds the declaration in `built_ins.iso` and the TypeScript type. `President.funFact` of `demos/presidents` declares a `Cell` in it, and no field of a plugin does. No plan changes.
2. `_` is a type, and a field without `to` has it. [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md) has its description. It adds `FieldType` with the variants `Entity`, `Parameter` and `Opaque`, and the type parameter of `EntityType`. It changes no behavior, because a field without `to` is passed on as its function returned it today.
3. The fields of the GraphQL plugin and of the presidents demo declare `Cell`, and a block removes `Cell` layers. [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) and [data-as-one-cell.md](./data-as-one-cell.md) have the design, and [enum-block-prs.md](./enum-block-prs.md) lists these PRs.

## Not decided

- With `to Cell<_>`, a cell with `set` reaches the reader as a `ReadonlyCell`, without `set`. `to Cell<_>` and `to Cell<Async<Result<_>>>` infer the exact type with the overload of the PR for `_`, which the session that built the `Cell` type found by running TypeScript. It is not decided whether a field can give its reader the cell with `set` through a declared `Cell`. `President.isFavorite` and `President.zoom` of `demos/presidents` keep a declaration without `to` for this reason.
- `iso` demands a `ConstructedField<ReadonlyCell<…>>` from the function of a field that declares `to Cell<…>`, and a function that returns `latestRecord(…)` is a type error there. What the function of such a field returns when its reader has braces or a `match` is a question of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build). The question whether a function returns the cell itself, in "Not decided" of [data-as-one-cell.md](./data-as-one-cell.md#not-decided), is the same one.
