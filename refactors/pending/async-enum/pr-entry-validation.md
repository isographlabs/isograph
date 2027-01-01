# Each entry before a field is validated against the types in front of the selection sets around it and the type of its field

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) accepts can get one of the errors of this PR, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

The PR is built as the commit "Each entry before a field is validated against the types in front of the selection sets around it and the type of its field" (dad126dc05 in the worktree `entry-validation`), and it is not on `i2` yet.

## What

### What is enforced

The rules use four terms.

- The layers of the type of a field are each `Cell`, each enum with exactly one type argument and each list in it, from the outside in, up to the first other type. A field without `to` has no layer.
- The entries of a field are for its layers that are no lists. The entry nearest to the field is for the outermost of these layers, and each further entry is for a layer further in. Rule 3 says which layers an entry passes over.
- A starred type removes every layer of its type that has no entry, from each field in its selection set. If several selection sets around a field have the type in front of them, the nearest one decides whether a star removes such a layer.
- An entry with a name removes its layer. A layer stays at its field if its entry is `*_`, or if it has no entry and no starred type removes it.

```tsx
// Pet.nickname: Async<Result<Option<String>>>. Its layers are `Async`, `Result` and `Option`.
// `*await` is for `Async` and removes it. `*_` is for `Result`, which stays. `Option*` removes `Option`.
export const PetCard = iso(`field Pet.PetCard => Option* Async(*await) { *_ *await nickname }`)(({ data }) => …);
```

This PR does not check a type in front of a selection set by itself, which [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) does.

1. The name of an entry is introduced by a type in front of a selection set around the field.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
   // Error at `*catch`: No block around this selection introduces the name `*catch`.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *catch name }`)(({ data }) => …);
   ```

2. An entry inside a nested `fn` uses only a name that a type inside that `fn` introduces.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => { load: fn() => Async(*await) { *await name } }`)(({ data }) => …);
   // Error at `*await`: A block outside of this `fn` introduces `*await`. A nested `fn` cannot use a name of a block around it.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { load: fn() => { *await name } }`)(({ data }) => …);
   ```

3. At a layer whose type is starred, an entry is for the layer only if it has a name that this type introduced. Otherwise the starred type removes the layer, and the entry is for a layer further in.

   ```tsx
   // Pet.name: Async<Async<String>>
   // `*await` is for the outer `Async` and removes it. `Async*` removes the inner `Async`, which has no entry.
   export const PetCard = iso(`field Pet.PetCard => Async* Async(*await) { *await name }`)(({ data }) => …);
   // Pet.name: Async<Result<String>>
   // `*catch` is no name of `Async`, so `Async*` removes the `Async`, and `*catch` is for `Result`.
   export const PetCard = iso(`field Pet.PetCard => Async* Result(*catch) { *catch name }`)(({ data }) => …);
   // Pet.name: Async<String>
   // `*_` has no name, so `Async*` removes the `Async`, and no layer is left for `*_`.
   // Error at `*_`: No layer is left at `name` for `*_`.
   export const PetCard = iso(`field Pet.PetCard => Async* { *_ name }`)(({ data }) => …);
   ```

   This rule has no error of its own. It says which layer an entry is for, and rules 4 and 5 report an entry without a layer and an entry at a layer of another type. The error of the third literal is the one of rule 4.

4. Each entry of a field has a layer.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Async(*await) Result(*catch) { *catch *await name }`)(({ data }) => …);
   // Error at the first `*catch`: No layer is left at `name` for `*catch`.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) Result(*catch) { *catch *catch *await name }`)(({ data }) => …);
   ```

5. The layer of an entry with a name is a layer of the type that introduced the name.

   ```tsx
   // Pet.name: Async<Result<String>>
   export const PetCard = iso(`field Pet.PetCard => Result(*catch) { *catch *_ name }`)(({ data }) => …);
   // Error at `*catch`: `*catch` is introduced by `Result`, and the layer at its position is `Async`.
   export const PetCard = iso(`field Pet.PetCard => Result(*catch) { *catch name }`)(({ data }) => …);
   ```

6. An entry removes a layer that is inside a `Cell` only if a `Cell` removes that `Cell` and stands before the type of the entry, in front of the same selection set or of one further out.

   ```tsx
   // Pet.name: Cell<Async<Result<String>>>
   export const PetCard = iso(`field Pet.PetCard => Cell* Async(*await) { *await name }`)(({ data }) => …);
   // Error at `*await`: `*await` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell.
   export const PetCard = iso(`field Pet.PetCard => Async(*await) { *await name }`)(({ data }) => …);
   ```

   The layer inside the `Cell` can itself be a `Cell`. With `Pet.name: Cell<Cell<String>>`, `=> Cell* { name }` is valid, and `=> Cell(*live) { *live *_ name }` has this error at `*live`, because `*_` is for the outer `Cell`, which stays.

7. A starred type removes a layer that is inside a `Cell` under the same condition.

   ```tsx
   // Pet.name: Cell<Async<Result<String>>>
   export const PetCard = iso(`field Pet.PetCard => Cell* Async* { name }`)(({ data }) => …);
   // Error at `name`: `Async*` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell.
   export const PetCard = iso(`field Pet.PetCard => Async* { name }`)(({ data }) => …);
   ```

The rules hold in each place where a type can stand in front of a selection set. In rule 2, the valid literal has its types after the `=>` of a `fn`, and they are inside that `fn`.

Rules 6 and 7 also count each `Cell` of a field whose braces are around the selection. For a selection in an arm of a `match` or in a `when` of such a field, only the `Cell` layers outside of the matched enum count. The owner decided that the braces after an arm are on the payload as it is at that place, and the check for a `Cell` in the payload of an arm is not in this PR.

If a name in the parentheses of a type in front of a selection set did not parse, the entries of that literal are not checked.

### Where the facts come from

No memo is new. The PR adds two plain functions that each return one fact, and one function that reports the errors. It also adds the file `enclosing_types.rs`, because its rules need the types in front of the selection sets around a field, and the fields whose braces are around it.

```rust
// crates/isograph_compiler/src/enclosing_types.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FnBetween { NoFn, NestedFn } // `NestedFn` if a nested `fn` stands between the type and the item
pub(crate) struct EnclosingType {
    pub type_name: EntityName,
    pub introduced: Option<LayerName>, // `None` for a starred type
    pub block: usize, // 0 for the nearest selection set around the item that has types in front of it
    pub index: usize, // the position of the type in front of its selection set
    pub fn_between: FnBetween,
}
pub(crate) fn enclosing_types_of_item(parent: &SelectionItemParent<'_>) -> Vec<EnclosingType>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VariantBetween { NoVariant, Variant } // `Variant` if an arm of a `match` or a `when` of the field is between the field and the item
pub(crate) struct EnclosingField<'p, 'a> {
    pub field: &'p SelectionPath<'a>,
    pub blocks_between: usize, // the selection sets with a type in front that are between the item and the field
    pub variant_between: VariantBetween,
}
pub(crate) fn enclosing_fields<'p, 'a>(parent: &'p SelectionItemParent<'a>) -> impl Iterator<Item = EnclosingField<'p, 'a>>; // the nearest field first
// crates/isograph_compiler/src/type_layers.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer<TEntity = EntityName> { Entity(TEntity), List } // `Entity` is `Cell` or an enum with one type argument
pub(crate) fn type_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType) -> Vec<Layer>;
// crates/isograph_compiler/src/entry_layers.rs; each struct has #[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TypeOfBlock { pub block: usize, pub index: usize } // the `block` and the `index` of an `EnclosingType`
pub(crate) struct EntityLayer { pub entity: EntityName, pub entry: Option<usize>, pub removed_by: Option<TypeOfBlock> } // `entry` is an index in `Selection.entries`
pub(crate) fn entry_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType, enclosing: &[EnclosingType], entries: &[WithSpan<LayerEntry>]) -> Vec<Layer<EntityLayer>>;
// crates/isograph_compiler/src/validation/entries_before_field.rs
#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EntryError {
    #[strum(to_string = "No block around this selection introduces the name `*{0}`.")]
    Unknown(LayerName),
    #[strum(to_string = "A block outside of this `fn` introduces `*{0}`. A nested `fn` cannot use a name of a block around it.")]
    OutsideFn(LayerName),
    // each of the three below has #[strum(transparent)]
    NoLayer(NoLayerError),
    OtherEnum(OtherEnumError),
    LeavesCell(LeavesCellError),
}
// each struct below has #[derive(Clone, Debug, PartialEq, Eq)], and the first two also derive_more::Display
#[display("No layer is left at `{field}` for `{entry}`.")]
pub(crate) struct NoLayerError { pub entry: LayerEntry, pub field: SelectionName }
#[display("`*{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`.")]
pub(crate) struct OtherEnumError { pub entry: LayerName, pub introducing: EntityName, pub found: EntityName }
// `entry` is `None` if a starred type removes the layer
pub(crate) struct LeavesCellError { pub entry: Option<LayerName>, pub type_name: EntityName, pub field: SelectionName, pub cell_field: SelectionName }
pub(crate) fn entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

Each variant of `EntryError` has one payload, and a message with several parts is the `Display` of a struct, as `ParseError::Expected(ExpectedFound)` has it ([parse_error.rs](../../../crates/isograph_parser/src/parse_error.rs)). `field` is the name of the field as the selection writes it. The `Display` of `LeavesCellError` is written by hand, as the one of `Expectation` is, because its message starts with the entry or with the starred type. In the message of rule 6, `*await` is `entry`, the first `name` is `field`, the second `name` is `cell_field`, and `Async` is `type_name`. The message of rule 7 starts with `type_name` and a star.

#### `enclosing_types_of_item` returns the types around one item of a selection set

It is a plain function over the parse of one literal, it reads no memo, and it follows the parents of the path, as `declaration_around_item` does ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L328-L346)). A starred type gives one item with `introduced: None`, and a type with a name gives one item with the name. A type whose parentheses hold another number of names breaks rule 3 of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) and gives no item.

- `fn_between` is `NestedFn` for each type that stands outside a nested `fn` around the item. The types after the `=>` of a `fn` are inside that `fn`, so they have `NoFn` for the selections of its selection set. Rule 2 and the stars of `entry_layers` read it.
- `block` says in front of which selection set a type stands. `entry_layers` reads it for the nearest selection set that has a type, and rules 6 and 7 read it to compare where a `Cell` and another type stand.
- `index` is the position of a type in front of its selection set, which rules 6 and 7 compare. The function sets it where it reads the types of a selection set, because counting the items of its result gives a wrong position when a type gives no item.
- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) guarantees that a name is introduced once, also across a nested `fn`. So an entry with a name refers to the one item that introduces the name.

#### `type_layers` returns the layers of one type, from the outside in

- The entity `Cell` with one type argument is a `Layer::Entity` of its name, and so is an entity for which `entity_keyword` returns `Enum` and that has exactly one type argument. `Array` is `Layer::List`. The walk goes on in the type argument of each of the three.
- The walk ends at every other type: a struct, another entity without a body, an enum with another number of type arguments, an entity that is not defined and a type parameter.
- It is a plain function, it reads no variant of an enum, and it runs over the type after the type arguments are put in. `entry_layers` is its reader.

#### `entry_layers` returns, for each layer of one field, its entry and the type that removes it

An item of `enclosing` is for a layer if its `type_name` is the entity of the layer. The entity of a `Cell` layer is `Cell`.

1. It calls `type_layers`.
2. It walks the `Entity` layers from the outside in, and the entries from the one nearest to the field outwards. The first entry is the current one. No entry is for a `List`.
3. For each layer, it takes the items with `NoFn` that are for the layer, and of these the ones of the nearest selection set. The star of the layer is the first starred one of them, and a layer can have none.
4. A layer without a star gets the current entry, and the next entry becomes the current one.
5. A layer with a star gets the current entry only if the entry has a name and the item that introduces the name is for the layer. Otherwise the `removed_by` of the layer is the star, the layer gets no entry, and the current entry stays the current one.
6. The `removed_by` of a layer with a name is the item that introduces the name, if that item is for the layer. A layer with a `*_`, with a name of another type, or with no entry and no star has `removed_by: None` and stays at the field.

- `entry_errors` calls `entry_layers` for each selection with the types around it, so a starred type removes its layers at any depth of the selections, also in the arms of a `match`. `type_layers` returns every layer of a type, so a starred type removes them at any depth of the type, through every other enum and every list.
- Several layers of one type at one field can have the same `removed_by`.
- A starred type removes no layer in a nested `fn`, whose items have `NestedFn`, and none inside a type at which the walk ends.
- If the nearest selection set has the type only with a name, a layer without an entry stays at its field, and a starred type of a selection set further out does not remove it.
- The first starred item of a type in front of one selection set removes the layers. In `Option* Option* { … }`, the second one removes none.
- A `*_` is never for a layer with a star. The star removes the layer, and the `*_` is for a layer further in, so `=> Async* { *_ name }` with `name` of the type `Async<String>` breaks rule 4.
- `entry_errors` is its reader in this PR. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) stores its result, and the hover of [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md) prints from it.

#### `entry_errors` reports the errors of one literal

- It is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `field_type` for the declared type of one field and `entity_keyword` for the keyword of one entity, and it uses all of each answer.
- An error is at its entry. The error of rule 7 is at the name of the field.
- Rule 1 is the error of a name that no item of `enclosing_types_of_item` introduces, and rule 2 is the error of a name whose item has `NestedFn`. These two errors need no type, so `entry_errors` reports them also when the field has an error. An entry with one of them gets no second error, and `entry_layers` treats it as a name of no type.
- If `check_types_in_front` of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) reports an error in a literal, or if a name in the parentheses of a type did not parse, `entry_errors` does not run for that literal. Otherwise `=> Async(*await, *now) { *await name }` gets the message that no block introduces `*await`, which is false.
- Rule 4 is the error of an entry that is left when the walk of `entry_layers` has reached the last layer, also of a `*_`. A `*_` gets no other error. [pr-stays-entry.md](./pr-stays-entry.md) has everything else about `*_`.
- Rule 5 is the error `OtherEnum` of a name whose layer has `removed_by: None`. `introducing` is the `type_name` of the item that introduces the name, and `found` is the `entity` of the layer. If the layer is a `Cell`, the error is `LeavesCell` instead, as in the literal that breaks rule 6.
- For rules 6 and 7, it looks at each layer `X` with a `removed_by`, and at each `Cell` layer `C` that is around `X` and inside the selection set of that `removed_by`. These are the `Cell` layers before `X` in the result of `entry_layers`, and the `Cell` layers of each field whose braces the selection is inside, up to that selection set. Of a field with `VariantBetween::Variant`, only the `Cell` layers before its first enum layer count. `X` has the error if `C` has `removed_by: None`, if a selection set with a smaller `block` removes `C`, or if the same selection set removes `C` and the `index` of `C` is greater than the one of `X`.
- A starred type gets one error of rule 7 for one field, also if it removes two layers of that field that are inside a `Cell`.
- If several `Cell` layers that stay are around the layer, the message has the field of the first one. The `Cell` layers of the field itself come first, from the outside in, and then those of the fields around it, the nearest field first.
- `enclosing_fields` returns the fields around the selection. For each of them, it calls `entry_layers` with the type, the enclosing types and the entries of that selection. A `block` counts from its own selection, so `entry_errors` adds the number of selection sets with types in front of them between the two selections before it compares.
- The GraphQL plugin declares the object itself as the type of a field with a list of objects ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L383-L391)), so `Root.pets` has no layer, and an entry before it breaks rule 4.

### An example from start to end

```tsx
// Pet.name: Cell<Async<Result<String>>>. Pet.age: Async<Result<Number>>.
export const PetFacts = iso(`
  field Pet.PetFacts => Cell* Async(*await) Result(*catch) {
    *await *catch name
    *catch *catch *await age
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `entry_errors(db, client, parsed, report)`. It visits the two selections.
2. For both, `enclosing_types_of_item` returns the starred `Cell` with `index` 0, `Async` with `await` and `index` 1, and `Result` with `catch` and `index` 2, all with `block` 0 and `NoFn`. Each entry has a name that one of them introduces. For the selection of `name`, `LiteralRecords::selected_field` returns the field `Pet.name`, and `selected_type` returns `Cell<Async<Result<String>>>`.
3. `entry_layers` gets `Entity(Cell)`, `Entity(Async)` and `Entity(Result)` from `type_layers`. The entry nearest to the field is `*catch`. The `Cell` layer has a star, and `*catch` is no name of `Cell`, so the layer has the `removed_by` of block 0 and index 0 and no entry. The `Async` layer has no star, so it gets `*catch`. The item of `catch` is for `Result`, so the `removed_by` of the layer is `None`. The same holds for `*await` and the layer `Result`.
4. The author gets the error of rule 5 at both entries. At `*catch` the message is `` `*catch` is introduced by `Result`, and the layer at its position is `Async`. ``
5. For `age`, `*await` gets the `Async` layer and the second `*catch` gets the `Result` layer. The first `*catch` is left after the last layer, and the author gets the error of rule 4 there: ``No layer is left at `age` for `*catch`.``

With `*catch *await name`, the field has no error.

## Why

After the two PRs before it, a name that no type introduces, an entry in the wrong order and an entry too many have no error, and the author learns of them only when [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) removes other layers than the ones that were meant. `entry_layers` is the one function that says which type in front of a selection set removes which layer of a field, and the check, the types and the hover read it. The rules are those of the sections ["What a block removes"](./enum-layers-in-selection-sets.md#what-a-block-removes), "A starred type", "Entries" and "Which block removes a layer" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc. The main doc states rule 3 in its section "Entries" and links this file for it.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before the PRs that this one depends on are built.

1. The PR adds `crates/isograph_compiler/src/enclosing_types.rs`, with `mod enclosing_types;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L7-L8). It has `FnBetween`, `EnclosingType`, `enclosing_types_of_item`, `VariantBetween`, `EnclosingField` and `enclosing_fields`. Each type that the function finds after a `SelectionItemParent::Loadable` has `NestedFn`.
2. The PR adds `crates/isograph_compiler/src/validation/entries_before_field.rs`, with its `mod` in [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1-L5). `entry_errors` visits each path with `for_each_path_with_records` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L205-L212)). For each `Selection` it calls `enclosing_types_of_item` once, with the parent of the selection, and reports `Unknown` and `OutsideFn` at `LiteralSpan(entry.location)`. The new function `types_in_front_and_entry_errors` of `validation.rs` calls `check_types_in_front` and then `entry_errors`, at the two places that called `check_types_in_front`.
3. The PR adds `crates/isograph_compiler/src/type_layers.rs`, with `mod type_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L34-L35), before `mod type_parameter_for_path;`. `type_layers` knows `Array` and `Cell` with `OpaqueBuiltIn::of_entity`, as `native_type` does ([native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L16-L24)).
4. The PR adds `crates/isograph_compiler/src/entry_layers.rs`, with `mod entry_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L8-L9), after `mod entity_definition;`.
5. `entry_errors` goes on for a `Selection` that has an entry or an item of `enclosing_types_of_item` with `NoFn`. It gets the field with `LiteralRecords::selected_field` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L191-L202)) and its type with `selected_type` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282)). It binds the written type arguments of the selection with `bind_written_arguments` before it reads the layers. It reports nothing more if the field or its type has an error, because that error is reported where it is written. A field without `to` has the type `_`, which has no layer, so each entry before such a field is `NoLayer`. Otherwise it calls `entry_layers` and reports `NoLayer`, `OtherEnum` and `LeavesCell`. `LayerEntry` in `selections.rs` gets `derive_more::Display`, which prints `*await` and `*_`.
6. The section that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the four terms and the seven rules. The compile fixture `entries-before-a-field` shows each error and the valid forms. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

## Tests and demo

The tests are in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs`, which [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) adds. Each fixture declares its fields with `to`.

- One test for each of rules 1, 2, 4, 5, 6 and 7 asserts the message and the text at the span, with the literal of the rule that breaks it.
- Three unit tests in `entry_layers.rs` are for rule 3, and each asserts the `entry` and the `removed_by` of each layer. With `name` of the type `Async<Async<String>>`, `=> Async* Async(*await) { *await name }` gives the outer `Async` the entry and the `removed_by` of `Async(*await)`, and the inner one the `removed_by` of `Async*`. With `name` of the type `Async<Result<String>>`, `=> Async* Result(*catch) { *catch name }` and `=> Async* Async(*await) Result(*catch) { *catch name }` both give `Async` the `removed_by` of `Async*`, and `Result` the entry and the `removed_by` of `Result(*catch)`.
- One test asserts no error for `=> Async(*await) { later: Async* { *await name } }`, with `name` of the type `Async<Result<String>>`. It shows that an entry is for its layer also if a nearer selection set has the type starred.
- One unit test in `entry_layers.rs` asserts that `=> Cell* Async(*await) Result* { *_ name }`, with `name` of the type `Cell<Async<Result<String>>>`, gives the `Cell` the `removed_by` of `Cell*`, the `Async` the entry `*_` and no `removed_by`, and the `Result` the `removed_by` of `Result*`.
- One test asserts the error of rule 4 for a `*_` before a field of the type `String`, and for `=> Async* { *_ name }` with `name` of the type `Async<String>`.
- One test asserts no error for `=> Async* { match access { Denied => { text }, Granted => {} } }` and for the same with `when Denied`, with `access` of the type `Access<Cell<Pet>>` and `text` of the type `Async<String>`. It shows that a `Cell` inside the matched enum does not count for the payload of an arm.
- One test asserts no error for `*nonNull *catch *await tags` with `tags` of the type `Async<Result<Array<Option<String>>>>` in `=> Async(*await) Result(*catch) Option(*nonNull) { … }`. It shows that no entry is for the list.
- One test asserts the error of rule 6 at `*await` for `=> Async(*await) Cell* { *await name }`, with `name` of the type `Cell<Async<Result<String>>>`. It shows that the `Cell` stands before the type of the entry. One test asserts no error for the valid literal of rule 6, and one asserts the error of rule 6 at `*live` for `=> Cell(*live) { *live *_ name }` with `name` of the type `Cell<Cell<String>>`.
- A unit test in `entry_layers.rs` for each of the first five bullets under the steps of `entry_layers` asserts the `removed_by` of each layer.
- A test in `type_layers.rs` asserts that a struct `Page<Async<String>>` has no layer, because no error message shows where the walk ends.

The PR changes no demo. Each reader of both demos with an entry or with a type in front of a selection set has `Cell*` as its first type since commits on `i2` that are no part of this PR, and `PetDetails` of `demos/pets` has `=> Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }`, so a demo shows `*_`. Both demos compile with this PR. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
```

## Depends on

- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), which is on `i2`. This PR reads its `Block`, `TypeInFront`, `TypeInFrontForm`, `SelectableDeclaration.types_in_front`, `Selection.entries` and `LayerEntry`.
- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), for its rule that a name is introduced once, and for the file `types_in_front.rs` of the tests.
- [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), for the entity `Cell` of `built_ins.iso` and for `OpaqueBuiltIn::Cell`. A type with a `Cell` layer can be declared only after it, so rules 6 and 7 need it. Changes 1 and 2 do not.
- The PR for `_`, [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), is on `i2`. The declared type of a field is a `FieldType`, and a field without `to` has the type `_`. `type_layers` and `entry_layers` take that type, and the walk also ends at a `_`.
- Each field of the GraphQL plugin is an `Async<Result<…>>` since commit 11962750b3, which is on `i2`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- Rule 3 has three parts. The owner decided the first one: if a type stands in front of one selection set starred and with a name, an entry with the name is for a layer of the type, and the star removes the layers of the type without an entry. The second part is a choice: the same holds if the starred type stands in front of a nearer selection set than the type that introduces the name, as in `=> Async(*await) { later: Async* { *await name } }`. The other option is an error at the entry. The third part follows from the entries being for the layers from the outside in: an entry is for the outermost layer that it can be for.
- A `*_` is never for a layer with a star, so no entry keeps such a layer at one field. The owner has not stated the case of `*_`. The other option gives the `*_` the layer, which then stays at that field.
- The owner can overrule the place of the error of rule 7, which is the name of the field.
- A literal with an error of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) gets no error of this PR. The other option checks the entries of such a literal and reports errors that follow from the first one.
- The message of rules 6 and 7 gives no advice to write `Cell*`, because in `=> Cell* Async(*await) { *await *_ name }` the `Cell*` is there and the `*_` keeps the cell.
- The message of rule 5 does not say that the entry nearest to the field is for its outermost layer, because after a star that is false.
- The check for a `Cell` in the payload of an arm of a `match` or of a `when` is not in this PR. Rules 6 and 7 leave such a `Cell` out.
- A `match` on a layer that a type in front of a selection set removes is not reported. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) reports it, because nothing is removed before it.
- A layer of another enum than `Async`, `Result` and `Option`, such as `Access`, is a `Layer::Entity`, and an entry with a name at it breaks rule 5.
- The walk of `type_layers` ends at an enum with more than one type argument, and at a type parameter that is left in the type, such as `T` in `field<T> Page<T>.First`.
- The message of rule 4 has one sentence also for a field without `to`. [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md) gives it a second sentence there, which needs `target_clause`.
- `Layer` has one type parameter for what an `Entity` layer holds, and a `Cell` and an enum are both a `Layer::Entity`.
- The messages say "block" for a selection set with types in front of it, as [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) does.
- The names of the types, the functions and the variants and the texts of the messages are proposals.
