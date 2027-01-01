# An entry before a field is validated by place and by type

This PR reports an error for an entry before a field that refers to no name of a block around it, or that is at a layer of another enum than the one that introduced its name. It changes no generated type, no execution plan and no run-time behavior. It is the fourth PR of the series that builds [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), after [enum-block-declaration.md](./enum-block-declaration.md), [enum-block-syntax.md](./enum-block-syntax.md) and [unused-enum-name-warning.md](./unused-enum-name-warning.md). Nothing in this doc is built, and nothing has run.

## The code today

- A declared type is an `IsoType`, which is an entity with its type arguments or a type parameter ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L10-L23)). The memo `entity_keyword` returns for one entity whether it is declared with `enum`, `struct` or `entity` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L276-L289)). `Array` is an opaque entity that the compiler knows by its name ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L65-L70)).
- The memo `field_type` returns the declared type of one field, which is the type after `to` or the type of a member of a struct. It is `None` for a field without `to` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L645-L659)). `selected_type` puts the type arguments of the record and of the selection into this type ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282), [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L123-L135)).
- The braces of a selection are on `field_target`, which is the declared type with all of its layers, or `X` for a member of a struct with the type `Array<X>` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L661-L684), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1083-L1114)). A selection therefore goes through a layer with `match`. A `match` on a type that is not an enum is an error at the name of the field ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L56-L77), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1132-L1142)), and so is a field that the record does not have ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L476-L503)).
- The memo `iso_literal_validation_errors` returns all errors of one literal ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L120-L137)). Plain functions inside it ask memos for one fact each. `undeclared_variable_errors` is one of them. It visits each path of the parse and finds the declaration of a variable through the parents of the path ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L460-L475), [type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L89-L106)). `LiteralRecords::selected_field` returns the field that the selection of a path selects on its record ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L191-L212)).
- The language server reads these errors through `compiler_errors_in_file` ([file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L57-L99), [compiler_errors.rs](../../../crates/isograph_compiler/src/compiler_errors.rs#L54-L83)). The generated types and the plan of a field come from `selectable_reader_selection_set` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L400-L428)).

## The layers of a type and the enums around a selection

```rust
// crates/isograph_compiler/src/type_layers.rs
pub enum Layer {
    Enum(EntityName),
    List,
}

pub fn type_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
) -> Vec<Layer>;

// crates/isograph_compiler/src/enclosing_enums.rs
pub(crate) struct EnclosingEnum {
    pub enum_name: EntityName,
    /// `None` for a starred enum.
    pub introduced: Option<StringKey>,
    /// 0 for the nearest block around the selection.
    pub block: usize,
    pub outside_fn: bool,
}

pub(crate) fn enclosing_enums(selection: &SelectionPath<'_>) -> Vec<EnclosingEnum>;
```

- `type_layers` is the walk of the section "How the compiler computes a type". It returns the layers from the outside in. An enum with one type argument is `Layer::Enum`, `Array` is `Layer::List`, and the walk goes on in the type argument. The walk ends at a struct, at an opaque entity and at the named type. It is a plain function that asks `entity_keyword` once for each entity on the way, and it never reads the variants of an enum.
- The walk runs over the type after the type arguments are put in. In `Async<Result<Option<Pet>>>`, `Option<Pet>` is the type argument for the `T` of `Result<T>`, and the walk reads this argument and not the declaration of `Result`. A member `first: T` of `struct Page<T>`, selected on `Page<Option<Pet>>`, has the type `Option<Pet>` and one layer.
- `enclosing_enums` follows the parents of the path, as `undeclared_variable` does for a variable. It returns the enums of every block around the selection, those of the nearest block first. `outside_fn` is true if a nested `fn` stands between the block and the selection.
- For this, the PR needs from [enum-block-syntax.md](./enum-block-syntax.md) the enums of a block in written order, each with its name and either its star or the name that it introduces, and the entries of a field selection in written order, each with its span. `introduced` is the name without its star, and it gets the type that that doc gives a name.
- The PR compares the enum of a block with the enum of a layer by `EntityName`. Whether the enum can stand in front of a block is the check of [enum-block-declaration.md](./enum-block-declaration.md).

## The check

```rust
// crates/isograph_compiler/src/validation/entries_before_field.rs
#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EntryError {
    #[strum(to_string = "`{entry}` is introduced outside of this `fn`. A nested `fn` cannot use a name of a block around it.")]
    OutsideFn { entry: StringKey },
    #[strum(to_string = "No block around this selection introduces `{entry}`.")]
    Unknown { entry: StringKey },
    #[strum(to_string = "`{enum_name}*` of a nearer block removes every `{enum_name}` of `{field}`, so no layer is left for `{entry}`.")]
    RemovedByStar { entry: StringKey, enum_name: EntityName, field: SelectionName },
    #[strum(to_string = "No layer is left at `{field}` for `{entry}`.")]
    NoLayer { entry: StringKey, field: SelectionName },
    #[strum(to_string = "`{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`. The entry nearest to `{field}` is for its outermost layer.")]
    OtherEnum { entry: StringKey, introducing: EntityName, found: EntityName, field: SelectionName },
}

pub(crate) fn entry_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
);
```

`selectable_declaration_errors` and `loadable_errors` call `entry_errors` where they call `undeclared_variable_errors`, and their signatures stay the same. `entry` is the text of the entry with its star, such as `*catch` or `*_`, and `field` is the name of the field as the selection writes it. Every error is at the span of its entry. An entry has at most one error, the first that applies in the order of the variants. For each field selection with an entry, `entry_errors` does this:

1. It calls `enclosing_enums`. A name refers to the item that introduces it and has `outside_fn` false, in whichever block that item is. This is rule 1 of "Which block removes a layer". If only an item with `outside_fn` true introduces the name, the entry is `OutsideFn`. If no item introduces it, the entry is `Unknown`. These two errors need no type, so they are reported also when the field has an error.
2. It gets the field with `LiteralRecords::selected_field` and its type with `selected_type`. If the field or its type has an error, nothing more is reported, because that error is reported where it is written. A field without `to` has no layer.
3. It calls `type_layers` and drops each `Layer::List`. For each `Layer::Enum`, it takes the nearest block that has this enum, among the items with `outside_fn` false, and drops the layer if the enum is starred there. This is rule 2. The rest are the layers that are left at the field.
4. It pairs the entries, from the one nearest to the field outwards, with these layers from the outside in. A `*_` with a layer has no error. A name has no error if the item that it refers to has the `enum_name` of its layer.
5. A name is `RemovedByStar` if the nearest block that has its enum has it starred, and is nearer than the block that introduced the name. Any other entry without a layer is `NoLayer`, and any other name at a layer of another enum is `OtherEnum`.

No memo is new. The check is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `field_type` for the declared type of one field and `entity_keyword` for the declaration form of one entity, and it uses all of each answer. An error in another part of the declaration of a field does not change the answer of `field_type`.

## The example

```tsx
// The declared types. The reader gets a `ReadonlyCell` of each, such as
// `name: ReadonlyCell<Async<Result<string>>>`, with the entries and without.
// Pet.name            Async<Result<String>>
// Pet.age             Async<Result<Number>>
// Pet.favoritePhrase  Async<Result<Option<String>>>
// Pet.weightHistory   Async<Result<Option<Array<Option<Number>>>>>
export const PetFacts = iso(`
  field Pet.PetFacts => Async(*await) Result(*catch) Option(*nonNull) {
    *catch *await name
    *nonNull *_ *await favoritePhrase
    *nonNull *nonNull *catch *await weightHistory
  }
`)(({ data }) => …);
```

This field has no error. For `weightHistory`, `enclosing_enums` returns `Async` with `await`, `Result` with `catch` and `Option` with `nonNull`, all of block 0. `type_layers` returns `Enum(Async)`, `Enum(Result)`, `Enum(Option)`, `List`, `Enum(Option)`. No enum is starred, so four layers are left. The entries from the field outwards are `*await`, `*catch`, `*nonNull`, `*nonNull`, and each is at a layer of its enum. The `*_` of `favoritePhrase` is at the `Result`, which stays.

```tsx
export const PetFacts = iso(`
  field Pet.PetFacts => Async(*await) Result(*catch) {
    *await *catch name
    *catch *catch *await age
    *nonNull *catch *await favoritePhrase
    later: Async* {
      *await age
    }
    loadNicknames: fn() => {
      *await nicknames
    }
  }
`)(({ data }) => …);
```

- `*await *catch name` has `OtherEnum` at `*catch` and at `*await`. The message at `*catch` is "`*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer."
- `*catch *catch *await age` has `NoLayer` at the first `*catch`. The message is "No layer is left at `age` for `*catch`."
- `*nonNull *catch *await favoritePhrase` has `Unknown` at `*nonNull`. The message is "No block around this selection introduces `*nonNull`."
- `*await age` in `later` has `RemovedByStar` at `*await`. The message is "`Async*` of a nearer block removes every `Async` of `age`, so no layer is left for `*await`."
- `*await nicknames` has `OutsideFn` at `*await`. The message is "`*await` is introduced outside of this `fn`. A nested `fn` cannot use a name of a block around it."

## What follows

- The generated types, the plan and the run time do not change. `selectable_reader_selection_set` reads no entry and no enum of a block, and the PR changes no code of the reader, of the plan or of `libs`. A project with one of the new errors writes no generated file, as with every other error. The language server shows the new errors without a change of its own.
- The braces of a field stay on `field_target`. A selection below a field with a layer is still in the arms of a `match`, and `match` is still on the outermost layer of the declared type. The entries of a selection in an arm are checked like those of every other selection.
- A demo can contain an entry before every field whose declared type has the layer, also next to a `match`. The compiler checks the entry, and the component reads the same values as before. The PR corrects each entry of the demos that has one of the new errors.
- An opaque entity ends the walk, so an entry for a layer in a type argument of an opaque entity is `NoLayer`. [opaque-wrapper.md](./opaque-wrapper.md) states how a declared type holds an opaque part, and `type_layers` ends there in the same way. A scalar client field has no declared type until a syntax declares its layers, so every entry before it is `NoLayer`.
- The GraphQL plugin declares the object itself as the type of a field with a list of objects ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L385-L398)). `Root.pets` of the pets demo therefore has the type `Pet`, and the main doc lists `Async<Result<Array<Pet>>>`. Until the plugin declares that type, an entry before such a field is `NoLayer`.
- [unused-enum-name-warning.md](./unused-enum-name-warning.md) decides which entry uses an introduced name. It and this PR get the same answer only if both call `enclosing_enums`, or one function in its place.

## Not decided

- It is not decided whether this PR reports a `match` on a layer that a name or a starred enum removes. The main doc makes it an error. Until [enum-block-transformation.md](./enum-block-transformation.md), nothing is removed, so a `match` has to be on exactly that layer. If this PR does not report it, a demo can have a `match` next to entries, and the later PR rewrites each such `match`. If this PR reports it, a demo can have an entry only before a field without a `match` on the removed layer, and a starred enum only in a block without such a `match`. As this doc stands, it is not reported.
- It is not decided whether a `*_` that is the entry furthest from the field is an error. The main doc leaves it open. It can be an error of this PR, a warning by the means of [unused-enum-name-warning.md](./unused-enum-name-warning.md), or accepted. As this doc stands, it is accepted.
- It is not decided whether an enum of a project or a plugin, such as `Access`, gets an entry. The main doc leaves it open. As its rule stands, `type_layers` returns such a layer, and a name for a layer inside it needs a `*_`.
- It is not decided what an enum with more than one type argument is for the entries. The main doc defines a layer with one type argument, and says that the walk goes into each type argument. The layers then have no single order. Either `type_layers` ends at such an enum, or it goes on in the type argument of the variant that [enum-block-declaration.md](./enum-block-declaration.md) marks.
- It is not decided what the walk does at a type parameter of the enclosing declaration that is left in the type, such as `T` in `field<T> Page<T>.First`. The main doc does not say it. As this doc stands, the walk ends there, and an entry for a layer of `T` is `NoLayer`.
- It is not decided which enum an entry refers to if two blocks around its selection introduce its name, or one block introduces it twice. The main doc does not say it. Either the nearest one counts, as for a variable of a nested `fn` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L443-L445)), or the second introduction is an error of [enum-block-syntax.md](./enum-block-syntax.md).
- It is not decided which form counts in a block that has the same enum starred and with a name, such as `Option* Option(*x)`. Rule 2 does not say it. As this doc stands, the star removes every `Option`, and `*x` is always `NoLayer`. The other option is an error at the block.
- It is not decided whether a starred enum that has no layer in the tree of its block gets a diagnostic. The main doc gives it a quick fix and no diagnostic. A diagnostic for it needs the types, so it belongs in this PR or in a later one.
