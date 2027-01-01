# An entry before a field is validated against the type of the field

not behavior-preserving

A literal with an entry that PR 1 of track B accepts can get one of two new errors. A literal without an entry gets the errors of today. No generated file, no plan and no run-time behavior changes. The PR does not split, because `type_layers` has its only reader in `entry_layers`, and `entry_layers` has its only reader in `entry_errors`.

## What

An entry `*name` before a field is for one enum layer of the declared type of the field, and the entry nearest to the field is for the outermost enum. [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) checks only that a block around the selection introduces the name. This PR reads the type of the field, and reports an entry for which no layer is left and an entry whose layer is of another enum than the one that introduced its name. [enum-name-usage-validation.md](./enum-name-usage-validation.md) is the planning doc.

```rust
// crates/isograph_compiler/src/type_layers.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer<TEnum = EntityName> {
    Enum(TEnum),
    List,
}
pub(crate) fn type_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &IsoType) -> Vec<Layer>;

// crates/isograph_compiler/src/enclosing_enums.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnclosingEnum {
    pub enum_name: EntityName, // new
    pub introduced: WithSpan<LayerName>,
    /// 0 for the nearest block around the selection.
    pub block: usize, // new
    pub fn_between: FnBetween,
}

// crates/isograph_compiler/src/entry_layers.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnumLayer {
    pub entity: EntityName,
    pub removed_by: Option<EnumOfBlock>,
}
/// `block` is 0 for the nearest block around the selection. `index` is the
/// position of the enum in that block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnumOfBlock {
    pub block: usize,
    pub index: usize,
}
pub(crate) fn entry_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &IsoType, enclosing: &[EnclosingEnum], entries: &[WithSpan<LayerNameWrapper>]) -> Vec<Layer<EnumLayer>>;

// crates/isograph_compiler/src/validation/entries_before_field.rs
pub(crate) enum EntryError {
    // Unknown and OutsideFn stay.
    #[strum(to_string = "No layer is left at `{field}` for `{entry}`.")]
    NoLayer { entry: StringKey, field: SelectionName },
    #[strum(to_string = "`{entry}` is introduced by `{introducing}`, and the layer at its position is `{found}`. The entry nearest to `{field}` is for its outermost layer.")]
    OtherEnum { entry: StringKey, introducing: EntityName, found: EntityName, field: SelectionName },
}
// was (parsed, report)
pub(crate) fn entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

- `type_layers` returns the layers of a type from the outside in. An entity for which `entity_keyword` returns `Enum` and that has exactly one type argument is `Layer::Enum` of its name, and the walk goes on in that argument. `Array` is `Layer::List`, and the walk goes on in its argument. The walk ends at every other type: a struct, another opaque entity, an enum with another number of type arguments, an entity that is not defined and a type parameter. It is a plain function, and it reads no variant of an enum.
- `entry_layers` calls `type_layers` and returns one item for each layer. It pairs the entries, from the one nearest to the field outwards, with the `Enum` layers from the outside in, and no entry is for a `List`. The `removed_by` of a paired layer is the enum to which its entry refers, which is the first item of `enclosing` with the name of the entry and `FnBetween::NoFn`, if that item has the `enum_name` of the layer. Every other layer has `removed_by: None`.
- `entry_errors` reports both new errors at the span of the entry. `entry` is the text of the entry with its star, and `field` is the name of the field as the selection writes it. An entry with `Unknown` or `OutsideFn` gets no second error.
- No memo is new. The check is part of `iso_literal_validation_errors`, which returns the errors of one literal. It asks `field_type` for the declared type of one field and `entity_keyword` for the keyword of one entity, and it uses all of each answer.

```tsx
// Pet.name: Async<Result<String>>, Pet.age: Async<Result<Number>>
export const PetFacts = iso(`
  field Pet.PetFacts => Async(*await) Result(*catch) {
    *await *catch name
    *catch *catch *await age
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `entry_errors(db, client, parsed, report)`.
2. For the selection of `name`, `enclosing_enums` returns `Async` with `await` and `Result` with `catch`, both of block 0. `LiteralRecords::selected_field` returns the field `Pet.name`, and `selected_type` returns `Async<Result<String>>`.
3. `entry_layers` gets `Enum(Async)` and `Enum(Result)` from `type_layers`. The entry nearest to the field is `*catch`, which is paired with the layer `Async`. It refers to `Result`, so the `removed_by` of that layer is `None`. The same holds for `*await` and the layer `Result`.
4. The author gets `OtherEnum` at both entries. At `*catch` the message is `` `*catch` is introduced by `Result`, and the layer at its position is `Async`. The entry nearest to `name` is for its outermost layer. ``
5. For `age`, `*await` and the second `*catch` are paired with a layer of their enum. No layer is left for the first `*catch`, and the author gets `NoLayer` there: ``No layer is left at `age` for `*catch`.``

## Why

After PR 1 of track B, an entry in the wrong order or an entry too many has no error, and the author learns of it only when PR 5 of track B removes other layers than the ones that were meant. `entry_layers` is the one function that pairs entries with layers. This PR reports errors from its result, PR 5 stores its result, and the hover of [enum-block-hover.md](./enum-block-hover.md) prints from it.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before PR 1 of track B is built. Three of the files are new in that PR and have no line numbers yet.

1. The PR adds `crates/isograph_compiler/src/type_layers.rs`, with `mod type_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L34-L35), before `mod type_parameter_for_path;`. `type_layers` knows `Array` by its name, as [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L65-L70) does.
2. `crates/isograph_compiler/src/enclosing_enums.rs` of PR 1: `EnclosingEnum` gets `enum_name` and `block`. `enclosing_enums` sets `enum_name` to the name of the `BlockEnum`, and `block` to 0 for the nearest block around the selection, 1 for the next one, and so on. The enums of a field declaration are one block.
3. The PR adds `crates/isograph_compiler/src/entry_layers.rs`, with `mod entry_layers;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L8-L9), after `mod entity_definition;`.
4. `crates/isograph_compiler/src/validation/entries_before_field.rs` of PR 1: `EntryError` gets its two variants. `entry_errors` gets `db` and `client`, and visits the paths with `for_each_path_with_records` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L205-L212)). After the two checks of PR 1, it gets the field of the selection with `LiteralRecords::selected_field` (lines 191 to 202) and its type with `selected_type` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L275-L282)). It reports nothing more if `selected_field` returns `None` or `selected_type` returns `Some(Err(_))`, because that error is reported where it is written. For `None` of `selected_type`, which is a field without `to`, each entry without an error of PR 1 is `NoLayer`. Otherwise it calls `entry_layers`. An entry without a paired layer is `NoLayer`, and an entry whose paired layer has `removed_by: None` is `OtherEnum`, with the `enum_name` of the enum to which the entry refers as `introducing` and the `entity` of the layer as `found`.
5. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L280): the two calls of `entry_errors` that PR 1 adds after the calls of `undeclared_variable_errors`, at lines 280 and 738, pass `db` and `client`.
6. No file of a demo, no fixture and no generated file changes. `target/debug/isograph compile` for both demos leaves `src/__isograph` as it is. No page under `docs-website/docs` changes, because an entry does nothing for an author before PR 5 of track B. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

The tests are in `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs` of PR 1, and each fixture declares its fields with `to`.

- One test asserts that `*await *catch name` has `OtherEnum` at `*catch` and at `*await`, with both messages.
- One test asserts that `*catch *catch *await age` has `NoLayer` at the first `*catch` and no other error.
- One test asserts no error for `*nonNull *catch *await tags` with `tags` of type `Async<Result<Array<Option<String>>>>` in `=> Async(*await) Result(*catch) Option(*nonNull) { … }`. It shows that no entry is for the list.
- One test asserts `NoLayer` for an entry before a field without `to`.
- A test in `type_layers.rs` asserts that a struct `Page<Async<String>>` has no layer, because no error message shows where the walk ends.

The demo changes no declaration. The entries that PR 1 writes into `PetCard` and `PetDetails` are in the order that this PR asks for, so `demos/pets` compiles without an error, and that is what the demo shows. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
```

## Depends on

- PR 1 of track B, [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md). It is not on `i2`. This PR needs its `Selection.entries`, `enclosing_enums`, `EnclosingEnum`, `FnBetween`, `EntryError` and `entry_errors`.
- No PR of track A. This file is written for the `i2` of today, on which the type of a field is an `IsoType`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library, because every file that it changes is in `crates/isograph_compiler`.

## Decisions needed before the build

- How does `entry_layers` learn the `index` of an `EnumOfBlock`? The planning doc gives `EnclosingEnum` a `block` and no position in the block. This question blocks change 3.
  - `EnclosingEnum` gets `index: usize` next to `block`, and `enclosing_enums` sets it in change 2.
  - `entry_layers` counts the items of `enclosing` with the same `block`. An enum whose parentheses hold no name, or two names, then shifts the `index` of the enums after it, in a literal that already has the error of PR 1 for it.
- In which order do this PR and PRs 1 and 2 of track A land? This file builds the first option.
  - This PR lands first. It is as this file has it. The PR for `_` ([opaque-type-underscore.md](./opaque-type-underscore.md)) then changes `type_` of `type_layers` and of `entry_layers` to the `FieldType` of [declared-type-of-a-field.md](./declared-type-of-a-field.md#how-the-compiler-holds-the-type-after-to), and the PR that adds `FieldType::Cell` adds the arm for it to `type_layers`.
  - The PR for `_` lands first. Then `type_` is a `&FieldType` in changes 1 and 3, the walk ends at `FieldType::Opaque`, and the case of a field without `to` in change 4 and its test fall away, because such a field has the type `_`.
  - The PR that adds `FieldType::Cell` lands first. Then `type_layers` needs an arm for a `Cell`, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has to say what it returns before this PR can be built. Once the GraphQL plugin declares `Cell`, the entries in `PetCard` and `PetDetails` have no error only with that arm and with `Cell*` in front.
- The four items of "Not decided" in the planning doc do not block, and this file builds these options. A `match` on a layer that an entry removes is not reported. A layer of another enum than `Async`, `Result` and `Option` is a `Layer::Enum`, and an entry at it is `OtherEnum`. The walk ends at an enum with more than one type argument, and at a type parameter.
- `NoLayer` and `OtherEnum` have several named fields, as `Unknown` has one. `rust-standards.md` asks for a variant with no payload or one named payload. This file builds the variants of the planning doc. The other option is one struct for each variant, with names that the owner gives.
- `EnclosingEnum.block`, `EnumOfBlock.block` and `EnumOfBlock.index` have their first production reader in PR 5 of track B. This PR reads only whether `removed_by` is `Some`. This file builds them as the planning doc has them.
