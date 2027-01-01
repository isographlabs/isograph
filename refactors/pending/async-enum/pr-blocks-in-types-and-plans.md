# The compiler writes the type of a block and calls `removeLayers` in the generated plan

not behavior-preserving

The PR does not split. Both demos have items in front of selection sets since PR 1 of track B and [pr-fields-declare-cell.md](./pr-fields-declare-cell.md), so the generated types, the generated plans and the functions of the demo components change in one commit.

## What

From this PR on, an item in front of a selection set and an entry before a field act. A starred item, such as `Async*` or `Cell*`, removes every layer of its enum from the selections of its block. An item that introduces a name, such as `Async(*await)`, removes a layer only where its name stands before a field. Each item puts one layer around the object of its block. The compiler writes that in the type of `data` and of an aliased block, and the generated plan calls `removeLayers` of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), which computes the value. This is PR 5 of track B of [enum-block-prs.md](./enum-block-prs.md). It builds the sections "Blocks", "A starred enum", "Names", "Which block removes a layer", "`match`" and "Lists" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc. The parser and the checks of the starred form and of `Cell` are in PRs 1 and 2 of track B. The entry `*_` is not part of this PR. Nothing in this file is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

`Cell` is an item like an enum. Two facts are its own: it has no variant that holds the value that stays, and a layer can move into a cell and never out of one. Everything else in this file holds for `Cell` as for `Async`, `Result` and `Option`.

The generated plan grows by one call: the `field` of a step can be `removeLayers(block, f)`, with the `Block` written in place. The plan gets no kind of step and no field of a step, and a selection set stays a list of `{ alias, valueIndex }`. `@isograph/runtime` gets no export in this PR. The API for plugins gets `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers` and `RemovedLayer`, and two of its types change.

```rust
// crates/isograph_compiler/src/entity_definition.rs, of PR 1 of track B
pub(crate) enum RemovableLayer {
    /// The variant holds the value that stays when a layer of the enum is removed.
    Enum(VariantName), // the payload is new here, where `plan_block` first reads it
    Cell,
}

// crates/isograph_compiler/src/enclosing_enums.rs, of PR 1 of track B
pub(crate) struct EnclosingEnum {
    /// 0 for the nearest block around the selection.
    pub block: usize, // new
    /// The position of the item in front of its block.
    pub index: usize, // new
    // the other fields as in PR 2 of track B
}

// crates/isograph_compiler/src/entry_layers.rs, of PR 2 of track B
pub(crate) struct EnumOfBlock {
    pub block: usize, // new, copied from the `EnclosingEnum`
    pub index: usize, // new, copied from the `EnclosingEnum`
}

// crates/isograph_compiler/src/check_value.rs
pub(crate) struct Scope<'a> {
    /// The items in front of each block around the selection, those of the
    /// nearest block first.
    pub(crate) enclosing_enums: &'a [EnclosingEnum], // new
    // the other fields as today
}

// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// `None` without an item in front.
    pub block: Option<ReaderBlock>, // new
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>, // was the one unnamed field
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderBlock {
    /// The items in front of the block, in written order.
    pub enums: Vec<EntityName>,
    pub computed_by: ComputedBy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComputedBy {
    /// The step of the block calls `removeLayers`.
    OwnStep,
    /// The walk of a block around it computes its value.
    BlockAround,
}
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// The layers of the type of the selection, from the outside in. Empty for a field without `to`.
    pub layers: Vec<Layer<EnumLayer>>, // was Vec<Layer>, the layers that the braces go through
    // the other fields as in PR 3 of track B
}

// crates/isograph_compiler/src/execution_plan.rs
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    /// `Some` for a block whose step calls `removeLayers`.
    pub block: Option<PlanBlock>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanBlock {
    pub enums: Vec<PlanBlockEntry>,
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanBlockEntry {
    /// The variant that holds the value that stays.
    Variant(VariantOfEnum),
    Cell,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantOfEnum {
    pub entity: EntityName,
    pub variant: VariantName,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlanLayers {
    Removed(RemovedLayer),
    Variants(BTreeMap<VariantOfEnum, PlanLayers>),
    List(Box<PlanLayers>),
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    Block(PlanBlock),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RemovedLayer {
    pub block: usize,
    pub index: usize,
    pub payload: Option<Box<PlanLayers>>,
}
pub struct ExecutionPlanStep {
    pub data: Option<PlanData>, // was Option<PlanSelectionSet>
    // the other fields as today
}
pub enum PlanStep {
    SelectionSet(PlanData), // was SelectionSet(PlanSelectionSet)
    // the other variants as today
}
fn plan_block(block: &ReaderBlock, selections: &BTreeMap<SelectionName, ReaderSelectionItem<LocalOrGlobal, (), ()>>) -> PlanBlock;

// crates/typescript_artifacts/src/param_type.rs
fn layered_type(layers: &[Layer<EnumLayer>], named: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>; // was &[Layer]
fn block_type(enums: &[EntityName], object: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>;

// crates/typescript_artifacts/src/generated_plan.rs
fn block_expression(block: &PlanBlock, imports: &mut ModuleImports) -> Result<Expression, IdentifierError>;

// crates/typescript_artifacts/src/imports.rs
RuntimeFunctionName::RemoveLayers // written as `removeLayers`
```

The types follow two rules.

1. For a field selection, the compiler takes the layers of the field from the outside in. It writes nothing for a layer with a `removed_by`, and `Async<…>`, `Result<…>`, `Option<…>`, `ReadonlyArray<…>` or `ReadonlyCell<…>` for a layer that stays. At the named type it writes the object of the braces, the union of a `match`, or the type of the entity if the selection has no braces.
2. For a block, it writes the object of the selections with one application of each item around it, the first item outside, and `ReadonlyCell<…>` for `Cell`. The `data` of a declaration is the type of its selection set, so it is a `ReadonlyCell` exactly if `Cell` is the first item. An aliased block has its type at its alias.

- `reader_selection` calls `entry_layers` of [pr-entry-validation.md](./pr-entry-validation.md) with the type of the selection, `scope.enclosing_enums` and the entries of the selection, and stores the result in `layers`. PR 3 of track B builds one `ReaderMatch` for each enum layer that the braces go through. That stays as it is for a removed layer, because the value of the field still has the layer when the executor constructs it.
- A `match` handles the outermost enum that is left at its field. Before it, `reader_selection` builds the `ReaderMatch` of each removed enum layer outside that enum, as for braces. The payload of an arm is the payload of the variant without the layers that a block removes, so a `match` with an arm for a removed layer gets the errors of today for the enum that is left, such as "This match needs an arm for `Err`.", or the message of today for a `match` on a type that is no enum.
- `plan_block` builds the `PlanBlock` of a block from its `ReaderBlock` and its selections. `enums` has `removable_layer` of each item: `Variant` with the variant of `RemovableLayer::Enum`, or `Cell`. The `PlanLayers` of a field selection follow its `layers` and then its body. A layer with a `removed_by` is a `Removed` with the `block` and the `index` of that `EnumOfBlock`. An enum layer that stays, and a written `match`, is a `Variants` with an arm for each variant with a removed layer in its payload. A `List` layer is a `List`, and the braces are an `Object`. An aliased selection set without an item in front is an `Object`, and a block is a `Block`. The result is `None` where nothing inside is removed.
- `plan_block` ends at a nested `fn`, at a `_` and at a `Cell` layer that stays, and the `PlanLayers` are `None` there. A block whose `computed_by` is `OwnStep` has `PlanData.block` as `Some`, and its step calls `removeLayers`. That is a block with no block around it, a block in a nested `fn`, and a block in the braces of a field whose `Cell` stays. Every other block is `BlockAround`: it is a `Block` in the `PlanLayers` of the block around it, and its step keeps `returnData`. `ComputedBy` is in the reader because a nested plan is shared by every selection with the same readers, and the same block can stand in the braces of a field with and without a block around that field.
- The steps, the nested plans, their `selectionSets` and every `{ alias, valueIndex }` are those of the same declaration without its items and entries. The executor does not change. Every step constructs what it constructs without the block, so the section "Run time" of the main doc holds: all selections on one record are constructed together, also in a `Result*` block in which one of them is `Err`.
- The output type of a field does not change. A block changes what the function of its field receives, and the output type is what that function returns.

One example from start to end is the `PetCard` of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#what), with its literal, its `data` type and its `petCardBlock`.

1. `selectable_reader_selection_set` puts the three items of the declaration into `Scope.enclosing_enums` with `block: 0` and the `index` 0, 1 and 2. For `later`, `reader_item` puts `Async(*awaitLater)` and `Result(*catchLater)` before them with `block: 0`, and the three of the field get `block: 1`.
2. For `*catch *await name`, `entry_layers` returns `Cell` with `removed_by` (0, 0), `Async` with (0, 1) and `Result` with (0, 2). For `age`, it returns `Cell` with (1, 0), `Async` with (0, 0) and `Result` with (0, 1).
3. `selected_type` writes `string` for `name`, `Option<string>` for `favoritePhrase` and `number` for `age`. `block_type` writes `Async<Result<{ … }>>` at `later` and `ReadonlyCell<Async<Result<{ … }>>>` as `data`.
4. The plan of the pet has these steps, shown without arguments and casts. Steps 0 to 3 and the `data` of step 4 are those of the literal without its items and entries. The compiler has not written this plan.

```ts
steps: [
  /* 0 */ { kind: 'ConstructField', field: Pet__favoritePhrase, data: null, nested: wholeRecord },
  /* 1 */ { kind: 'ConstructField', field: Pet__age, data: null, nested: wholeRecord },
  /* 2 */ { kind: 'ConstructField', field: Pet__name, data: null, nested: wholeRecord },
  /* 3 */ { kind: 'ConstructOpaqueField', field: returnData, data: [{ alias: 'age', valueIndex: 1 }] },
  /* 4 */ { kind: 'ConstructOpaqueField', field: removeLayers(petCardBlock, Pet__PetCard), // was Pet__PetCard
            data: [{ alias: 'favoritePhrase', valueIndex: 0 }, { alias: 'later', valueIndex: 3 }, { alias: 'name', valueIndex: 2 }] },
],
```

5. `later` is `BlockAround`, so step 3 keeps `returnData`, and its value is the object `{ age: A }`. The generated file writes `petCardBlock` in place, with `later` as the `Block` at its alias.
6. At run time, `removeLayers` gives `PetCard` the cell of the block, and the values over time are steps 1 to 6 of that file.

These cases follow from the same rules.

- A layer without an entry stays. In `field Pet.PetCard => Cell* Async(*await) Result(*catch) { *catch *await name, *await age }`, `data` is a `ReadonlyCell<Async<Result<{ readonly age: Result<number>; readonly name: string }>>>`, and the `PlanLayers` of `age` end at the `Removed` of the `Async` with the `payload` `None`.
- A `Removed` can stand below a layer that stays. In `=> Cell* Async(*await) Result* { *await name, age }`, the type inside the cell is `Async<Result<{ readonly age: Async<number>; readonly name: string }>>`. The `PlanLayers` of `age` are, inside the `Removed` of its cell, a `Variants` with one arm for `Async.Ready`, whose payload is the `Removed` of the `Result`.
- Several layers of one enum at one field have the same `removed_by`, so they are nested `Removed` nodes with one `index`, and they give the block one layer. An item whose enum has no layer in the block, or the same starred item a second time, still gives the block its layer.
- In a list, the `PlanLayers` of each item are the `List`. Under `Option*`, a block is `None` if one item of a list of the type `Array<Option<T>>` is `None`.
- A nested `fn` is a plan of its own. A block in the selection set of the `fn` is `OwnStep` there, and no item of a block around the `fn` removes a layer inside it.

## Why

The sections of the main doc let a reader say in its declaration which layers it does not handle itself, and get one value for them. PRs 1 to 4 of track B have put the syntax, the checks, the braces and the runtime function in place without changing what a reader gets. This PR connects them, so it is the first PR in which a block does something for an author, and the demos show it.

## Changes

1. `crates/isograph_compiler/src/entity_definition.rs`, `enclosing_enums.rs` and `entry_layers.rs` of PRs 1 and 2 of track B: `RemovableLayer::Enum` gets its payload from `built_in_staying_value_variant`, `EnclosingEnum` gets `block` and `index`, and `EnumOfBlock` gets both from the `EnclosingEnum` that removes the layer. `enclosing_enums` sets them for the path of a selection.
2. [check_value.rs](../../../crates/isograph_compiler/src/check_value.rs#L23-L28): `Scope` gets `enclosing_enums`. The eight places that build a `Scope` pass an empty slice or the one that they received: [anonymous_field.rs](../../../crates/isograph_compiler/src/anonymous_field.rs#L24), [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L417) (lines 417, 631 and 655) and [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L291) (lines 291, 413, 449 and 754). A declaration with items passes those, with `block: 0`. Entering a block puts its items first and adds 1 to the `block` of the others. Entering a nested `fn`, or the braces of a field whose `Cell` layer at the outside stays, passes an empty slice.
3. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L111-L114): `ReaderSelectionSet` gets its two named fields, `ReaderBlock` and `ComputedBy`, and each `.0` of the crates becomes `.selections`. `selectable_reader_selection_set` (lines 400 to 428) and the arm for a block in `reader_item` (lines 486 to 531) set `block`. `computed_by` is `BlockAround` if `scope.enclosing_enums` is not empty, and `OwnStep` otherwise.
4. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L797): `reader_selection` stores `entry_layers` in `layers`, also for a selection without braces. For a `match`, it takes the layers up to the first enum layer without a `removed_by`, builds the `ReaderMatch` of each removed enum layer among them, and calls `reader_body` with the type at that enum. For the payload of an arm, `reader_body` does the same with the layers that are left. `written_body` and the `ReaderMatch`es of PR 3 of track B count only the enum layers that the braces go through.
5. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1083-L1113): `validate_selection` passes the same type as the `ParentType` of a `match`, so `validate_body`, `arm_errors` and `check_coverage` report on the enum that is left. The check that [pr-fields-declare-cell.md](./pr-fields-declare-cell.md) adds for a `match` on a `Cell` is deleted, because this rule gives its message. [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L275-L303): `body_record` returns that type for a `match`.
6. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L32-L59): `PlanData` and the five other types are added, `ExecutionPlanStep.data` and `PlanStep::SelectionSet` change, and the file gets `plan_block`. `compose_selection_set` (lines 261 to 337) copies `block`. `StepField::step` (lines 948 to 966) and `plan_selection_set` (lines 1015 to 1046) build a `PlanData`, with `block` as `Some(plan_block(…))` for a `ReaderBlock` with `OwnStep`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs) exports the six types next to `PlanSelectionSet`.
7. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59): `param_type_module` writes `block_type(enums, object)` as the type of `data`, and the arm for an aliased selection set in `item_type` (line 153) does the same. `block_type` writes `ReadonlyCell<…>` for the name `Cell` and the application of the enum for every other item. `layered_type` follows rule 1. In `selected_type` (lines 205 to 230), `read_type` (lines 234 to 259) is left out for a selection whose `Cell` layers at the outside are removed, because the reader then gets the value inside the cell.
8. [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L346-L359): `selection_set_step_expression` and `field_step_expression` (lines 409 to 425) take the `PlanData`. With a `block`, the `field` that they pass to `step_object` is the call `removeLayers(block_expression(block), f)`, where `f` is the `field` of today. `block_expression` writes the object of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#what), with `'Entity.Variant'` for a `Variant`, `'Cell'` for `Cell`, and `null` for `None`. [imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L81-L93): `RuntimeFunctionName` gets `RemoveLayers`.
9. Each other reader of `ExecutionPlanStep.data` and of `PlanStep::SelectionSet` in `crates` takes `selection_set` of the `PlanData`. `cargo build` lists them.
10. Both demos: the functions of the components at the places that "Tests and demo" lists, and `src/__isograph` of both from `target/debug/isograph compile --config demos/pets/isograph.config.json` and `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json`. [app.test.ts](../../../demos/pets/test/app.test.ts#L12-L17) (lines 12 to 17 and 61 to 69) and [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts#L7-L12) (lines 7 to 12 and 26 to 31) read `data` as the block gives it.
11. Fixtures. The PR adds the compile cases `graphql-block-with-entries`, with the `PetCard` of the example, and `graphql-block-with-stars`, with `field Root.Page(id: String) => Cell* Async* Result* Option* { pet(id) { name } }`. Each has a `server.ts`. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files, and `pnpm --filter pets-demo test -u` writes each `run.expected`. The expected plans and runs of the cases that got `Cell*` in [pr-fields-declare-cell.md](./pr-fields-declare-cell.md) change, because their blocks act now.
12. Docs. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1834-L1862): `PlanStep::SelectionSet` (line 1842) and `ExecutionPlanStep.data` (line 1874) get `PlanData`, and a section for `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers` and `RemovedLayer` follows the one of `PlanSelectionSet` (line 1985), each with a `///` comment. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md#L497) does not change, because its plugin reads only `step.field`. The PR adds the guide `docs-website/docs/blocks.md` and its line after `'match'` in [sidebars.ts](../../../docs-website/sidebars.ts#L22): what `Async*`, `Async(*await)` and `Cell*` in front of a selection set do, with the `PetCard` of the demo. The pages that show a reader of a demo get its new function: [quickstart.md](../../../docs-website/docs/quickstart.md#L63), [pagination.md](../../../docs-website/docs/pagination.md#L152), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L58) (lines 58, 101, 169 and 221), [introduction.md](../../../docs-website/docs/plugins/introduction.md#L33) (lines 33 and 46), [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L85) and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L39-L44) (lines 39 to 44).
13. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- A test in `param_type.rs` asserts the `data` type of the `PetCard` of the example, and a second one asserts the type of the same literal with `Cell* Async* Result*` and no entry, which differs only in `later`.
- A test in `generated_plan.rs` asserts the text of step 4 with `petCardBlock`.
- A test in `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs` asserts "This match needs an arm for `Err`." for `Async(*await) { match *await chart { Pending => {}, Ready => {} } }`.
- A test in `execution_plan.rs` asserts that the block `later: Result* { phone }` in the braces of `owner` is `OwnStep` without an item in front of the declaration and `BlockAround` with one, and that the two nested plans differ.
- The two new compile cases show the plan and, in `run.expected`, `Async.Pending` before the response and the values after it.

`demos/pets` changes in these places. `HomePage` keeps its literal and reads `useCell(data)` once, and each `Card` gets a plain `Async<Result<Option<…>>>` in place of a cell ([HomePage.tsx](../../../demos/pets/src/HomePage.tsx)).

```tsx
// demos/pets/src/PetCard.tsx, the literal since pr-fields-declare-cell.md
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async(*await) Result(*catch) {
    id
    *catch *await name
    *catch *await age
    *catch *await tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    // before: useCell(data), then useCell(pet.name), useCell(pet.age) and useCell(pet.tagline),
    // and one check of Pending and of Err for each of the three
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { name, age, tagline } = card.value.value;
    …
  };
});

// demos/pets/src/PetPage.tsx
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* Async* Result* Option* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => {
  // before: `=> Cell* {` and useCell(useCell(data).pet)
  // data: ReadonlyCell<Async<Result<Option<{ readonly pet: { readonly loadDetails: …; readonly PetCard: … } }>>>>
  …
    const page = useCell(data);
```

`PetDetails` changes as `PetCard` does. In `demos/presidents`, each of the nine field declarations with `Cell*` reads `useCell(data)` once, and each `useCell` and `ReadCell` on a field with `to Cell<…>` goes away: [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L32-L33) (line 33), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L53-L54) (line 54), [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx#L39-L41) (lines 40 and 41), [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L31-L37) (line 37), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L36-L37) (lines 37 and 49), [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L38-L46) (line 46), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L67-L69) (lines 68, 69, 103 and 128), [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L83) (line 97) and [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L60) (lines 60 and 71). `loadFavorites` and `loadMoreTerms` return a cell, and their callers read it with `useCell` or `ReadCell` ([FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx#L47)). `useCell` stays on `President.zoom` and `President.isFavorite`, which have no `to`. `Stepper` gets the one form that `demos/pets` does not use, a block after an alias: `previous: Async* Result* Option* { neighbor(termId, Neighbor.Predecessor) { id } }`, and the same for `next`.

The tests of the demos assert `Pending`, `Err` and the loaded page of `PetPage` in `app.test.ts`.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

None of these is on `i2`.

- PRs 1 and 2 of track B, [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) and [pr-entry-validation.md](./pr-entry-validation.md), with the starred form and `Cell`: `BlockEnumForm::Starred`, `RemovableLayer::Cell`, and an `entry_layers` that sets `removed_by` for a starred item and for a `Cell` layer.
- PR 3 of track B, [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md), for the braces and `layered_type`.
- PR 4 of track B, [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), for `removeLayers`.
- [pr-fields-declare-cell.md](./pr-fields-declare-cell.md), after which the fields declare `Cell` and the readers of the demos have `Cell*`.
- PR 3 of [data-as-one-cell.md](./data-as-one-cell.md#the-prs), after which `data` has no constant cell around it.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It grows the generated plan by the call of `removeLayers`, it changes the API for plugins, and it changes the type of `data` for every reader with an item in front.

## Decisions needed before the build

The owner decides:

- What is the rule for a type with a `Cell` and an `Array`? It is item 1 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided), and the owner has put lists aside. `PetDetails` selects `nicknames`, `TimelinePage` selects `edges` inside a cell, and `loadFavorites` has `fetch` below two lists. All three have `Cell*`, so their blocks act with this PR, and this question blocks the PR.
  - The section "Lists" of the main doc holds for `Cell*`, and `valueOfBlock` collects the cell of each item. This file is written with this option.
  - The owner states another rule, and `plan_block`, rule 1 and the three readers follow it.
- Can a block stand after the `=>` of a `fn`, and what does a call of such a `fn` return? It is item 1 of "Not decided" in [enum-block-syntax.md](./enum-block-syntax.md#not-decided), and [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) asks it.
  - It can, and its step is the step of a block after an alias, so a call returns the value of the block. This file is written with this option, and `loadFavorites` returns a `ReadonlyCell`.
  - It cannot. Then `loadFavorites` and `loadMoreTerms` have their block after an alias, and their callers read that key.
- Which form does each reader of the demos get? This file writes names and entries into `PetCard` and `PetDetails`, stars into `PetPage`, a block after an alias into `Stepper`, and only `Cell*` into the other readers. `AGENTS.md` asks that the demos exercise everything new, and `Cell(*live)` and a block inside a block are in no demo as this file stands.

Built as written:

- `ReaderBlock` and `ComputedBy` are not in the planning of this PR, which had `enums: Vec<EntityName>` on `ReaderSelectionSet`. The reason is in "What".
- `EnclosingEnum.index` is how `entry_layers` learns the `index` of an `EnumOfBlock`. The other way counts the items of one block in `enclosing_enums`.
- `read_type` stays for a selection whose `Cell` at the outside stays, so TypeScript still computes that type from the function of the field.
- A `match` with an arm for a removed layer gets no message of its own.
- The names `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers`, `RemovedLayer`, `ReaderBlock`, `ComputedBy`, `plan_block`, `block_expression`, `blocks.md` and the two compile cases.
