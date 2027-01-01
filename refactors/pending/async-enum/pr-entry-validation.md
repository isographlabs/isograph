# Each entry before a field is validated against the enums around it and the type of its field

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) accepts can get one of the errors of this PR, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

## What

This PR validates each field selection that has an entry or that stands in a block. It checks that an enum around the selection introduces each name, that each entry is for a layer of the type of its field, and that no removed layer leaves a cell. [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) validates each enum by itself. The rules are the sections "A starred enum", "Names" and "Which block removes a layer" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc, and "`Cell` and the enums of one block" of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md), which this file calls the cell doc. `Cell` follows every rule of an enum. The design states two differences. `Cell` has no variant that holds the value that stays, which no check reads. A layer can move into a cell and never out of one, which is the error `LeavesCell`.

```rust
// crates/isograph_compiler/src/enclosing_enums.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FnBetween { NoFn, NestedFn } // `NestedFn` if a nested `fn` stands between the block and the selection
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnclosingEnum {
    pub enum_name: EntityName,
    pub introduced: Option<LayerName>, // `None` for a starred enum
    pub block: usize, // 0 for the nearest block around the selection
    pub index: usize, // the position of the enum in its block
    pub fn_between: FnBetween,
}
pub(crate) fn enclosing_enums(selection: &SelectionPath<'_>) -> Vec<EnclosingEnum>;
// crates/isograph_compiler/src/type_layers.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer<TEnum = EntityName, TCell = ()> { Cell(TCell), Enum(TEnum), List }
pub(crate) fn type_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType) -> Vec<Layer>;
// crates/isograph_compiler/src/entry_layers.rs; each struct has #[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnumOfBlock { pub block: usize, pub index: usize } // the `block` and the `index` of an `EnclosingEnum`
pub(crate) struct CellLayer { pub entry: Option<usize>, pub removed_by: Option<EnumOfBlock> } // `entry` is an index in `Selection.entries`
pub(crate) struct EnumLayer { pub entity: EntityName, pub entry: Option<usize>, pub removed_by: Option<EnumOfBlock> }
pub(crate) fn entry_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType, enclosing: &[EnclosingEnum], entries: &[WithSpan<LayerEntry>]) -> Vec<Layer<EnumLayer, CellLayer>>;
// crates/isograph_compiler/src/validation/entries_before_field.rs
#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EntryError {
    #[strum(to_string = "No block around this selection introduces the name `*{0}`.")]
    Unknown(LayerName),
    #[strum(to_string = "A block outside of this `fn` introduces `*{0}`. A nested `fn` cannot use a name of a block around it.")]
    OutsideFn(LayerName),
    // each of the four below has #[strum(transparent)]
    RemovedByStar(RemovedByStarError),
    NoLayer(NoLayerError),
    OtherEnum(OtherEnumError),
    LeavesCell(LeavesCellError),
}
// each struct below has #[derive(Clone, Debug, PartialEq, Eq)], and the first three also derive_more::Display
#[display("The nearest block with `{enum_name}` has `{enum_name}*`, which removes every layer of `{enum_name}` from this selection, so `*{entry}` has no layer to remove.")]
pub(crate) struct RemovedByStarError { pub entry: LayerName, pub enum_name: EntityName }
#[display("No layer is left at `{field}` for `{entry}`.")]
pub(crate) struct NoLayerError { pub entry: LayerEntry, pub field: SelectionName }
#[display("`*{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`. The entry nearest to `{field}` is for its outermost layer.")]
pub(crate) struct OtherEnumError { pub entry: LayerName, pub introducing: EntityName, pub found: EntityName, pub field: SelectionName }
// `entry` is `None` if a starred enum removes the layer
pub(crate) struct LeavesCellError { pub entry: Option<LayerName>, pub enum_name: EntityName, pub field: SelectionName, pub cell_field: SelectionName }
pub(crate) fn entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

Each variant of `EntryError` has one payload, and a message with several parts is the `Display` of a struct, as `ParseError::Expected(ExpectedFound)` has it ([parse_error.rs](../../../crates/isograph_parser/src/parse_error.rs)). An error is at its entry. `field` is the name of the field as the selection writes it.

### The enum to which an entry refers

`enclosing_enums` returns the enums of every block around a selection. The enums of the nearest block are first, the enums of one block are in written order, and the `enums` of the field declaration are the last block. An enum with parentheses gives one item for each name that parsed, and a starred enum gives one item with `introduced: None`. Each enum that stands outside a nested `fn` around the selection has `NestedFn`.

- An entry with a name refers to the first item that introduces the name and has `NoFn`, in whichever block that item is. This is rule 1 of "Which block removes a layer".
- `=> Async(*await) { *awiat name }` is `Unknown`, because no item introduces the name.
- `=> Async(*await) { load: fn() => { *await name } }` is `OutsideFn`, because only an item with `NestedFn` introduces the name.
- `=> Async(*await) { later: Async* { *await age } }` is `RemovedByStar`. Among the items with `NoFn` and the `enum_name` of the item to which the entry refers, the ones of the nearest block count. The entry has this error if one of them is starred and their `block` is smaller than the `block` of the item to which the entry refers. This is the error of rule 2.

These three errors need no type, so `entry_errors` reports them also when the field has an error, and an entry with one of them gets no second error.

### The layers of a field

`type_layers` returns the layers of a type from the outside in. A `FieldType::Cell` is `Layer::Cell`. An entity for which `entity_keyword` returns `Enum` and that has exactly one type argument is `Layer::Enum` of its name. `Array` is `Layer::List`. The walk goes on in the type inside each of the three. It ends at every other type: a struct, another opaque entity, an enum with another number of type arguments, an entity that is not defined, a type parameter and a `_`. It is a plain function, it reads no variant of an enum, and it runs over the type after the type arguments are put in.

`entry_layers` returns one item for each layer. An item of `enclosing` is for a layer if `removable_layer` of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) returns `Cell` for its `enum_name` and the layer is a `Cell`, or returns `Enum` and the layer is an `Enum` of that name.

1. It calls `type_layers`.
2. For each `Cell` and each `Enum` layer, it takes the items with `NoFn` that are for the layer, and of these the ones of the nearest block. If one of them is starred, the `removed_by` of the layer is the first starred one, and the layer gets no entry. This is rule 2.
3. It pairs the entries, from the one nearest to the field outwards, with the `Cell` and `Enum` layers that are left, from the outside in. `entry` is the position of the paired entry. No entry is for a `List`.
4. The `removed_by` of a layer with a name is the item to which the name refers, if that item is for the layer. Every other layer has `removed_by: None` and stays at the field.

- `entry_errors` calls `entry_layers` for each selection with the enums around it, so a starred enum removes its layers at any depth of the selections, also in the arms of a `match`. `type_layers` returns every layer of a type, so it removes them at any depth of the type, through every other enum and every list.
- Several layers of one enum at one field have the same `removed_by`.
- A starred enum removes no layer in a nested `fn`, whose items have `NestedFn`, inside a `_`, where the walk ends, and in a block inside its block that has the same enum, which is then the nearest one.
- If the nearest block has the enum only with a name, a layer without that name stays at its field, and a starred enum of a block further out does not remove it.
- The first starred item of an enum in a block removes the layers. In `Option* Option* { … }`, the second one removes none.
- `entry_layers` pairs a `*_` with a layer as it pairs a name, and that layer has `removed_by: None`. A `*_` without a layer is `NoLayer`, and a `*_` gets no other error. [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) has everything else about `*_`.

### The errors that need the type

- An entry without a paired layer is `NoLayer`.
- A name whose paired layer has `removed_by: None` is `OtherEnum`. `introducing` is the `enum_name` of the item to which the name refers, and `found` is the `entity` of the layer. If the paired layer is a `Cell`, the error is `LeavesCell` instead.
- `LeavesCell` is the check of the cell doc. For each layer `X` with a `removed_by`, `entry_errors` looks at each `Cell` layer `C` that is around `X` and inside the block of that `removed_by`. These are the `Cell` layers before `X` in the result of `entry_layers`, and the `Cell` layers of each field whose braces the selection is inside, up to that block. `X` has the error if `C` has `removed_by: None`, if a block with a smaller `block` removes `C`, or if the same block removes `C` and the `index` of `C` is greater than the one of `X`.
- For a field around the selection, `entry_errors` calls `entry_layers` with the type, the enclosing enums and the entries of that selection. A `block` counts from its own selection, so `entry_errors` adds the number of blocks between the two selections before it compares.
- The message of `LeavesCell` is "`*await` cannot remove a layer of `name`, because the `Cell` of `name` is around it, and no `Cell` before `Async` removes that cell. Write `Cell*` before `Async` in front of the selection set." In it, `*await` is `entry`, the first `name` is `field`, the second `name` is `cell_field`, and `Async` is `enum_name`, the enum of `X`. The `Display` is written by hand, as the one of `Expectation` is, because the message starts with `Async*` if a starred enum removes the layer. The error is at the entry, or at the name of the field if a starred enum removes the layer.

The GraphQL plugin declares the object itself as the type of a field with a list of objects ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L383-L391)), so `Root.pets` has no layer, and an entry before it is `NoLayer`.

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
2. For both, `enclosing_enums` returns the starred `Cell` with `index` 0, `Async` with `await` and `index` 1, and `Result` with `catch` and `index` 2, all with `block` 0 and `NoFn`. Each entry refers to one of them. For the selection of `name`, `LiteralRecords::selected_field` returns the field `Pet.name`, and `selected_type` returns `Cell<Async<Result<String>>>`.
3. `entry_layers` gets `Cell`, `Enum(Async)` and `Enum(Result)` from `type_layers`. The nearest block with `Cell` has it starred, so the `Cell` layer has the `removed_by` of block 0 and index 0, and no entry. The entry nearest to the field is `*catch`, which is paired with the layer `Async`. It refers to `Result`, so the `removed_by` of that layer is `None`. The same holds for `*await` and the layer `Result`.
4. The author gets `OtherEnum` at both entries. At `*catch` the message is `` `*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer. ``
5. For `age`, `*await` and the second `*catch` are paired with a layer of their enum. No layer is left for the first `*catch`, and the author gets `NoLayer` there: ``No layer is left at `age` for `*catch`.``

With `*catch *await name`, the field has no error. Without `Cell*`, `*await` is paired with the `Cell` layer and has `LeavesCell`.

No memo is new. The check is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `removable_layer` for one name, `field_type` for the declared type of one field and `entity_keyword` for the keyword of one entity, and it uses all of each answer.

## Why

After the two PRs before it, a name that no enum introduces, an entry in the wrong order and an entry too many have no error, and the author learns of them only when PR 3 of [enum-block-transformation.md](./enum-block-transformation.md) removes other layers than the ones that were meant. `entry_layers` is the one function that says which enum removes which layer of a field. This PR reports errors from its result, that PR stores its result, and the hover of [enum-block-hover.md](./enum-block-hover.md) prints from it.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before the two PRs that this one depends on are built.

1. The PR adds `crates/isograph_compiler/src/enclosing_enums.rs`, with `mod enclosing_enums;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L7-L8). `enclosing_enums` follows the parents of the path, as `declaration_around_item` does ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L328-L346)). It sets `index` where it reads the block, because counting the items of its result gives a wrong position when an enum has no name or two names. Each enum that it finds after a `SelectionItemParent::Loadable` has `NestedFn`.
2. The PR adds `crates/isograph_compiler/src/validation/entries_before_field.rs`, with its `mod` in [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1-L5). `entry_errors` visits each path with `for_each_path_with_records` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L205-L212)). For each `Selection` it calls `enclosing_enums` once, and reports `Unknown`, `OutsideFn` and `RemovedByStar` at `LiteralSpan(entry.location)`. `loadable_errors` (line 280) and `selectable_declaration_errors` (line 738) call it after `undeclared_variable_errors`.
3. The PR adds `crates/isograph_compiler/src/type_layers.rs`, with `mod type_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L34-L35), before `mod type_parameter_for_path;`. `type_layers` knows `Array` by its name, as [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L65-L70) does.
4. The PR adds `crates/isograph_compiler/src/entry_layers.rs`, with `mod entry_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L8-L9), after `mod entity_definition;`.
5. `entry_errors` goes on for a `Selection` that has an entry or an item of `enclosing_enums` with `NoFn`. It gets the field with `LiteralRecords::selected_field` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L191-L202)) and its type with `selected_type` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282)), which is a `FieldType` after PR 1 of track A, and a `_` for a field without `to`. It reports nothing more if the field or its type has an error, because that error is reported where it is written. Otherwise it calls `entry_layers` and reports `NoLayer`, `OtherEnum` and `LeavesCell`. `LayerEntry` in `selections.rs` gets `derive_more::Display`, which prints `*await` and `*_`.
6. The section that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets one line for each rule that this PR checks. `scripts/regenerate-lsp-fixtures.sh` writes the new errors into `responses.expected` of the two fixtures of that PR, for each literal there that has one. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

## Tests and demo

The tests are in `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, which [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) adds. Each fixture declares its fields with `to`.

- One test for each of `Unknown`, `OutsideFn` and `RemovedByStar` asserts the message and the text at the span, with the literal that "What" gives for it.
- One test asserts that `*await *catch name` has `OtherEnum` at `*catch` and at `*await`, with both messages.
- One test asserts that `*catch *catch *await age` has `NoLayer` at the first `*catch` and no other error, and one asserts `NoLayer` for a `*_` before a field of the type `String`.
- One test asserts no error for `*nonNull *catch *await tags` with `tags` of the type `Async<Result<Array<Option<String>>>>` in `=> Async(*await) Result(*catch) Option(*nonNull) { … }`. It shows that no entry is for the list.
- Three tests are for a field `name` of the type `Cell<Async<Result<String>>>`. `=> Cell* Async(*await) { *await name }` has no error. `=> Async(*await) Cell* { *await name }` has `LeavesCell` at `*await`. `=> Async* { name }` has `LeavesCell` at `name`, and its message starts with `Async*`.
- A unit test in `entry_layers.rs` for each of the first five bullets under the steps of `entry_layers` asserts the `removed_by` of each layer.
- A test in `type_layers.rs` asserts that a struct `Page<Async<String>>` has no layer, because no error message shows where the walk ends.

The demo changes no declaration. The entries that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) writes into `PetDetails` and `RevealFunFact`, and the starred enums of `PetCard`, have no error, so both demos compile, and that is what the demos show. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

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

- [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), which is not on `i2`. This PR reads its `Block`, `BlockEnum`, `BlockEnumForm`, `SelectableDeclaration.enums`, `Selection.entries` and `LayerEntry`.
- [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), which is not on `i2`. This PR reads its `removable_layer`.
- The first part of PR 2 of track A, which is the compiler part of [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md) without the declarations of a plugin or a demo ([the PRs](./cell-in-front-of-a-selection-set.md#the-prs), item 2). That part depends on PR 1 of track A. Changes 3 to 5 need their `FieldType` and `FieldType::Cell`, and changes 1 and 2 do not.
- Each field of the GraphQL plugin is an `Async<Result<…>>` since commit 11962750b3, which is on `i2`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- If two enums around a selection introduce one name, an entry refers to the first item of `enclosing_enums`. The other option is an error at the second enum, in [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md).
- In a block with `Option* Option(*x)`, the star removes every `Option`, so `*x` never has a layer. The other option is an error at the block.
- A layer that a starred enum removes from inside a `Cell` that stays is `LeavesCell` at the name of the field. The cell doc gives the place of the error only for an entry.
- A `Cell` cannot move out of a `Cell`, as the check of the cell doc states it. Item 3 of its "Not decided" has the other option.
- A `match` on a layer that an enum removes is not reported. PR 3 of [enum-block-transformation.md](./enum-block-transformation.md) reports it, because nothing is removed before it.
- A layer of another enum than `Async`, `Result` and `Option`, such as `Access`, is a `Layer::Enum`, and a name at it is `OtherEnum`.
- The walk of `type_layers` ends at an enum with more than one type argument, and at a type parameter that is left in the type, such as `T` in `field<T> Page<T>.First`.
- `NoLayer` has one sentence also for a field without `to`. [opaque-type-underscore.md](./opaque-type-underscore.md) gives it a second sentence there, which needs `field_writes_to`.
- `Layer` has a second type parameter for what a `Cell` layer holds, and `CellLayer` and `EnumLayer` repeat `entry` and `removed_by`.
- The names of the types, the functions and the variants and the texts of the messages are proposals.
