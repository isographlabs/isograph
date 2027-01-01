# An entry before a field is validated against the type of the field

This PR reports an error for an entry before a field that has no layer, or that is at a layer of another enum than the one that introduced its name. It changes no generated type, no execution plan and no run-time behavior. It is the second PR of track B in [enum-block-prs.md](./enum-block-prs.md), after [enum-block-syntax.md](./enum-block-syntax.md), and depends on no other PR. A subagent reviews it, and the owner approves it. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, which this doc calls the main doc. What the starred enum and `*_` add to this check is in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md). Nothing in this doc is built, and nothing has run.

## The code today

- A declared type is an `IsoType`, which is an entity with its type arguments or a type parameter ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L10-L23)). The memo `entity_keyword` returns for one entity whether it is declared with `enum`, `struct` or `entity` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L276-L289)). `Array` is an opaque entity that the compiler knows by its name ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L65-L70)).
- The memo `field_type` returns the declared type of one field, which is the type after `to` or the type of a member of a struct, and `None` for a field without `to` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L641-L655)). `selected_type` puts the type arguments of the record and of the selection into this type ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282)).
- The braces of a selection are on `field_target`, which is the declared type with all of its layers ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L657-L680)). A selection therefore goes through a layer with `match`.
- `LiteralRecords::selected_field` returns the field that the selection of a path selects on its record ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L191-L202)).
- The generated types and the plan of a field come from `selectable_reader_selection_set` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L400-L428)), which reads no entry and no enum of a block after [enum-block-syntax.md](./enum-block-syntax.md).

## The layers of a type

```rust
// crates/isograph_compiler/src/type_layers.rs
pub enum Layer<TEnum = EntityName> {
    Enum(TEnum),
    List,
}

pub fn type_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
) -> Vec<Layer>;
```

- `type_layers` is the walk of the section "How the compiler computes a type" of the main doc. It returns the layers from the outside in. An enum with one type argument is `Layer::Enum`, `Array` is `Layer::List`, and the walk goes on in the type argument. The walk ends at a struct, at an opaque entity and at the named type. It is a plain function that asks `entity_keyword` once for each entity on the way, and it never reads the variants of an enum.
- The walk runs over the type after the type arguments are put in. In `Async<Result<Option<Pet>>>`, `Option<Pet>` is the type argument for the `T` of `Result<T>`, and the walk reads this argument and not the declaration of `Result`.
- A field without `to` has no type today and therefore no layer. After [opaque-type-underscore.md](./opaque-type-underscore.md) its type is `_`, and the walk ends at a `_`.
- `Cell` is a further kind of layer in this walk, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has its rules. The types of the examples in this doc are written without `Cell`. The Rust type of `type_` follows the representation that [declared-type-of-a-field.md](./declared-type-of-a-field.md) gives the type after `to`.

## The layers of a field and its entries

```rust
// crates/isograph_compiler/src/enclosing_enums.rs
pub(crate) struct EnclosingEnum {
    pub enum_name: EntityName, // new
    pub introduced: WithSpan<LayerName>,
    /// 0 for the nearest block around the selection.
    pub block: usize, // new
    pub outside_fn: bool,
}

// crates/isograph_compiler/src/entry_layers.rs
pub struct EnumLayer {
    pub entity: EntityName,
    pub removed_by: Option<EnumOfBlock>,
}
/// `block` is 0 for the nearest block around the selection. `index` is the
/// position of the enum in that block.
pub struct EnumOfBlock {
    pub block: usize,
    pub index: usize,
}
pub(crate) fn entry_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
    enclosing: &[EnclosingEnum],
    entries: &[WithSpan<LayerNameWrapper>],
) -> Vec<Layer<EnumLayer>>;
```

`entry_layers` pairs the entries before a field with the layers of the field's type. It is the one function for this pairing: this PR reports errors from its result, [enum-block-transformation.md](./enum-block-transformation.md) stores its result, and [enum-block-hover.md](./enum-block-hover.md) prints from it.

1. It calls `type_layers` and returns one item for each layer, from the outside in.
2. No entry is for a list. One entry can be for a layer around a list, and the next entry for a layer around each item.
3. It pairs the entries, from the one nearest to the field outwards, with the `Enum` layers from the outside in. The entry nearest to the field is for the outermost enum.
4. The `removed_by` of a paired layer is the enum that its entry refers to, by the rule of [enum-block-syntax.md](./enum-block-syntax.md), if that enum has the `enum_name` of the layer. Every other layer has `removed_by: None`, and it stays at the field.

A layer is removed only by an entry, so the entries of a field remove its outermost enums, and every layer inside the last entry stays. An enum inside an enum that stays cannot be removed until `*_` of [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md).

## The check

```rust
// crates/isograph_compiler/src/validation/entries_before_field.rs
pub(crate) enum EntryError {
    // Unknown and OutsideFn as in enum-block-syntax.md
    #[strum(to_string = "No layer is left at `{field}` for `{entry}`.")]
    NoLayer { entry: StringKey, field: SelectionName },
    #[strum(to_string = "`{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`. The entry nearest to `{field}` is for its outermost layer.")]
    OtherEnum { entry: StringKey, introducing: EntityName, found: EntityName, field: SelectionName },
}

// was (parsed, report)
pub(crate) fn entry_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
);
```

`field` is the name of the field as the selection writes it. Every error is at the span of its entry, and an entry with an error of [enum-block-syntax.md](./enum-block-syntax.md) gets no second error. For each field selection with an entry, `entry_errors` does this after the two checks of that doc:

1. It gets the field with `LiteralRecords::selected_field` and its type with `selected_type`. If the field or its type has an error, nothing more is reported, because that error is reported where it is written. A field without `to` has no layer.
2. It calls `enclosing_enums` and `entry_layers`.
3. An entry without a paired layer is `NoLayer`. These are the entries furthest from the field, if the field has more entries than `Enum` layers.
4. An entry whose paired layer has `removed_by: None` is `OtherEnum`. `introducing` is the `enum_name` of the enum that the entry refers to, and `found` is the `entity` of the layer.

No memo is new. The check is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `field_type` for the declared type of one field and `entity_keyword` for the declaration form of one entity, and it uses all of each answer.

## The example

```tsx
// The types:
// Pet.name Async<Result<String>>
// Pet.age Async<Result<Number>>
// Pet.tags Async<Result<Array<Option<String>>>>
export const PetFacts = iso(`
  field Pet.PetFacts => Async(*await) Result(*catch) Option(*nonNull) {
    *catch *await name
    *nonNull *catch *await tags
  }
`)(({ data }) => …);
```

This field has no error. For `tags`, `enclosing_enums` returns `Async` with `await`, `Result` with `catch` and `Option` with `nonNull`, all of block 0. `type_layers` returns `Enum(Async)`, `Enum(Result)`, `List`, `Enum(Option)`. The entries from the field outwards are `*await`, `*catch` and `*nonNull`, and each is paired with a layer of its enum, so the `removed_by` of the three are the enums 0, 1 and 2 of block 0. No entry is for the `List`.

```tsx
export const PetFacts = iso(`
  field Pet.PetFacts => Async(*await) Result(*catch) {
    *await *catch name
    *catch *catch *await age
  }
`)(({ data }) => …);
```

- `*await *catch name` has `OtherEnum` at `*catch` and at `*await`. The message at `*catch` is "`*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer."
- `*catch *catch *await age` has `NoLayer` at the first `*catch`. The message is "No layer is left at `age` for `*catch`."

## The PR

- It adds `Layer`, `type_layers`, `EnumLayer`, `EnumOfBlock`, `entry_layers`, the fields `enum_name` and `block` of `EnclosingEnum`, the variants `NoLayer` and `OtherEnum` of `EntryError`, and the parameters `db` and `client` of `entry_errors`.
- It changes `validation.rs`, `enclosing_enums.rs` and `validation/entries_before_field.rs` in `crates/isograph_compiler/src`, and adds `type_layers.rs` and `entry_layers.rs` there.
- The generated types, the plan and the run time do not change, and the generated files of both demos stay as they are. A project with one of the new errors writes no generated file, as with every other error. The language server shows the new errors without a change of its own.
- The braces of a field stay on `field_target`. A selection below a field with a layer is still in the arms of a `match`, and the entries of a selection in an arm are checked like those of every other selection.
- The demo shows that the entries which [enum-block-syntax.md](./enum-block-syntax.md) wrote into `PetCard` and `PetDetails` have no error. The PR corrects each entry of the demos that has one.
- The GraphQL plugin declares the object itself as the type of a field with a list of objects ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L383-L391)), so `Root.pets` has no layer until the plugin declares `Array` for it ([declared-type-of-a-field.md](./declared-type-of-a-field.md#the-fields-of-the-graphql-plugin)). An entry before such a field is `NoLayer` until then.
- The tests show the following. A unit test of `type_layers` has an enum, a list, a struct with a type argument and a field without `to`. A unit test of `iso_literal_validation_errors` has the two examples above, with each message and span.

## Not decided

1. It is not decided whether this PR reports a `match` on a layer that an entry removes. The main doc makes it an error. This doc builds the option that does not report it, so the PR can be built: nothing is removed before [enum-block-transformation.md](./enum-block-transformation.md), so a `match` has to be on exactly that layer, and PR 3 of that doc reports it. If this PR reports it, a demo can have an entry only before a field without a `match` on that layer.
2. It is not decided whether an enum other than `Async`, `Result` and `Option`, such as `Access`, gets an entry before a field. The main doc leaves it open. This doc builds its rule as it stands, so the PR can be built: `type_layers` returns such a layer, and an entry at it is `OtherEnum`, because no such enum can stand in front of a selection set before [enum-block-declaration.md](./enum-block-declaration.md).
3. It is not decided what an enum with more than one type argument is for the entries. The main doc defines a layer with one type argument, and says that the walk goes into each type argument. This doc builds the first, so the PR can be built: the walk ends at such an enum. With the second, the layers have no single order.
4. It is not decided what the walk does at a type parameter of the enclosing declaration that is left in the type, such as `T` in `field<T> Page<T>.First`. This doc builds the option that the walk ends there, so the PR can be built. An entry for a layer of `T` is then `NoLayer`.
