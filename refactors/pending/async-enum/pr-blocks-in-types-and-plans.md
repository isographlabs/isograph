# The compiler writes the type of a block and calls `removeLayers` in the generated plan

not behavior-preserving

The PR does not split. Both demos have types in front of selection sets since [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) and [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), so the generated types, the generated plans and the functions of the demo components change in one commit.

## What

From this PR on, a type in front of a selection set and an entry before a field act. A starred type, such as `Async*` or `Cell*`, removes every layer of its type from the selections of its block. A type that introduces a name, such as `Async(*await)`, removes a layer only where its name stands before a field. Each type puts one layer around the object of its block. The compiler writes that in the type of `data`, of an aliased block and of the result of a `fn`, and the generated plan calls `removeLayers` of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), which computes the value. The PR builds the sections "Blocks", "A starred type", "Entries", "Which block removes a layer", "`match`" and "Lists" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this file calls the main doc. An entry `*_` needs no code of this PR, because `entry_layers` gives its layer no `removed_by`, so the layer stays at its field. Nothing in this file is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

`Cell` is a type in front of a selection set like `Async`. Two facts are its own: it has no variant that holds the value that stays, and a layer can move into a cell and never out of one, as the section ["What a block removes"](./enum-layers-in-selection-sets.md#what-a-block-removes) of the main doc states.

The generated plan grows by one call: the `field` of a step can be `removeLayers(block, f)`, with the `Block` written in place. The plan gets no kind of step and no field of a step, and a selection set stays a list of `{ alias, valueIndex }`. `@isograph/runtime` gets no export in this PR. The API for plugins gets `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers` and `RemovedLayer`, and two of its types change.

```rust
// crates/isograph_compiler/src/entity_definition.rs
struct EntityDefinition {
    /// The variant that holds the value that stays when a layer of the
    /// entity is removed. `None` for an entity without one, such as `Cell`.
    staying_value_variant: Option<VariantName>, // new
    // the other fields as in pr-enum-in-front-validation.md
}
const STAYING_VALUE_VARIANTS: [(&str, &str); 3] = [("Async", "Ready"), ("Result", "Ok"), ("Option", "Some")];
#[memo]
pub(crate) fn staying_value_variant<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> DiagnosticResult<Option<VariantName>>;

// crates/isograph_compiler/src/entry_layers.rs, of pr-entry-validation.md
// `TypeOfBlock`, `CellLayer` and `EnumLayer` also derive Hash, PartialOrd and Ord.

// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelectionSet<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// `None` without a type in front.
    pub block: Option<ReaderBlock>, // new
    pub selections: BTreeMap<SelectionName, ReaderSelectionItem<TVariable, TTypeArguments, TRecord>>, // was the one unnamed field
}
pub struct ReaderBlock {
    /// The types in front of the block, in written order.
    pub types_in_front: Vec<EntityName>,
    pub computed_by: ComputedBy,
}
pub enum ComputedBy {
    /// The step of the block calls `removeLayers`.
    OwnStep,
    /// The walk of a block around it computes its value.
    BlockAround,
}
pub struct ReaderSelection<TVariable, TTypeArguments = Vec<IsoType>, TRecord = IsoType> {
    /// The layers of the type of the selection, from the outside in. Empty for a field without `to`.
    pub layers: Vec<Layer<EnumLayer, CellLayer>>, // was Vec<Layer>, the layers that the braces go through
    // the other fields as in pr-braces-on-the-named-type.md
}

// crates/isograph_compiler/src/execution_plan.rs
pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    /// `Some` for a block whose step calls `removeLayers`.
    pub block: Option<PlanBlock>,
}
pub struct PlanBlock {
    pub types_in_front: Vec<PlanBlockEntry>,
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}
pub struct PlanBlockEntry {
    pub entity: EntityName,
    /// What `staying_value_variant` returns for `entity`.
    pub variant: Option<VariantName>,
}
pub struct VariantOfEnum {
    pub entity: EntityName,
    pub variant: VariantName,
}
pub enum PlanLayers {
    Removed(RemovedLayer),
    Variants(BTreeMap<VariantOfEnum, PlanLayers>),
    List(Box<PlanLayers>),
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    Block(PlanBlock),
}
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
fn plan_block<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, block: &ReaderBlock, selections: &BTreeMap<SelectionName, ReaderSelectionItem<LocalOrGlobal, (), ()>>) -> DiagnosticResult<PlanBlock>;

// crates/typescript_artifacts/src/param_type.rs
fn layered_type(layers: &[Layer<EnumLayer, CellLayer>], named: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>; // was &[Layer]
fn block_type(types_in_front: &[EntityName], object: TypeScriptType, imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError>;

// crates/typescript_artifacts/src/generated_plan.rs
fn block_expression(block: &PlanBlock, imports: &mut ModuleImports) -> Result<Expression, IdentifierError>;

// crates/typescript_artifacts/src/imports.rs
RuntimeFunctionName::RemoveLayers // written as `removeLayers`
```

Each new struct and enum derives `Clone, Debug, PartialEq, Eq, Hash`. `ReaderBlock`, `ComputedBy` and `VariantOfEnum` also derive `PartialOrd, Ord`, and `ComputedBy`, `PlanBlockEntry` and `VariantOfEnum` also derive `Copy`.

The types follow two rules.

1. For a field selection, the compiler takes the layers of the field from the outside in. It writes nothing for a layer with a `removed_by`, and the TypeScript type of the entity for a layer that stays, such as `Async<…>`, `ReadonlyArray<…>` or `ReadonlyCell<…>`. At the named type it writes the object of the braces, the union of a `match`, or the type of the entity if the selection has no braces.
2. For a block, it writes the object of the selections with one application of the TypeScript type of each entity in front, the first one outside. The `data` of a declaration is the type of its selection set, so it is a `ReadonlyCell` exactly if `Cell` is the first type. An aliased block has its type at its alias.

- `staying_value_variant` returns the new field of the definition of one entity. `definition_of_literal` sets it from the constant for `Async`, `Result` and `Option`, and every other entity has `None`. `plan_block` is its reader. The PR for the declaration syntax sets it from what an entity of a project or of a plugin declares, and the constant is deleted then.
- `reader_selection` calls `entry_layers` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) with the type of the selection, `scope.enclosing_types` and the entries of the selection, and stores the result in `layers`. [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) builds one `ReaderMatch` for each enum layer that the braces go through. That stays as it is for a removed layer, because the value of the field still has the layer when the executor constructs it.
- A `match` handles the outermost enum that is left at its field. `selected_target` of [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) leaves out each layer with a `removed_by` before that enum, and no longer only a `Cell`. `reader_selection` builds the `ReaderMatch` of each removed enum layer among them, as for braces. The payload of an arm is the payload of the variant without the layers that a block removes, so a `match` with an arm for a removed layer gets the errors of today for the enum that is left, such as "This match needs an arm for `Err`.", or the message of today for a `match` on a type that is no enum.
- `plan_block` builds the `PlanBlock` of a block from its `ReaderBlock` and its selections. `types_in_front` has one `PlanBlockEntry` for each type in front, with what `staying_value_variant` returns. The `PlanLayers` of a field selection follow its `layers` and then its body. A layer with a `removed_by` is a `Removed` with the `block` and the `index` of that `TypeOfBlock`. An enum layer that stays, and a written `match`, is a `Variants` with an arm for each variant with a removed layer in its payload. A `List` layer is a `List`, and the braces are an `Object`. An aliased selection set without a type in front is an `Object`, and a block is a `Block`. The result is `None` where nothing inside is removed.
- `plan_block` ends at a nested `fn`, at a `_` and at a `Cell` layer that stays, and the `PlanLayers` are `None` there. A block whose `computed_by` is `OwnStep` has `PlanData.block` as `Some`, and its step calls `removeLayers`. That is a block with no block around it, a block in a `fn`, and a block in the braces of a field whose `Cell` stays. Every other block is `BlockAround`: it is a `Block` in the `PlanLayers` of the block around it, and its step keeps `returnData`. `ComputedBy` is in the reader because a nested plan is shared by every selection with the same readers, and the same block can stand in the braces of a field with and without a block around that field.
- The steps, the nested plans, their `selectionSets` and every `{ alias, valueIndex }` are those of the same declaration without its types in front and its entries. The executor does not change. Every step constructs what it constructs without the block, so the section "Run time" of the main doc holds: all selections on one record are constructed together, also in a `Result*` block in which one of them is `Err`.
- The output type of a field does not change. A block changes what the function of its field receives, and the output type is what that function returns.

A block after the `=>` of a `fn` follows from the same rules, for a nested and for a top-level `fn`.

- The type of a call is `item_type` of the item after the `=>` ([loadable.rs](../../../crates/typescript_artifacts/src/loadable.rs#L176-L210)), so rule 2 gives it.
- `loadable_plan` puts the item under the alias `value` ([execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L763-L775)), so its step is the step of an aliased block. The block is `OwnStep`, because `Scope.enclosing_types` is empty inside a `fn`. `execute` returns the value at `value` as it is.
- `loadFacts` of `RevealFunFact` shows it. Its literal is `loadFacts: fn() => Cell* Async(*await) Result(*catch) { name, *catch *await funFact, *catch *await birthplace }`. Its type is `() => ItemCleanupPair<ReadonlyCell<Async<Result<{ readonly birthplace: string; readonly funFact: string; readonly name: Name }>>>>`, which was a function that returns the object with two cells. In its plan, the step `{ kind: 'ConstructOpaqueField', field: returnData, data: […] }` gets `field: removeLayers(loadFactsBlock, returnData)`, and `selectionSets` stays `[readFields([{ alias: 'value', … }])]`.

One example from start to end is the `PetCard` of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#what), with its literal, its `data` type and its `petCardBlock`.

1. `selectable_reader_selection_set` puts the three types of the declaration into `Scope.enclosing_types` with `block: 0` and the `index` 0, 1 and 2. For `later`, `reader_item` puts `Async(*awaitLater)` and `Result(*catchLater)` before them with `block: 0`, and the three of the field get `block: 1`.
2. For `*catch *await name`, `entry_layers` returns `Cell` with `removed_by` (0, 0), `Async` with (0, 1) and `Result` with (0, 2). For `age`, it returns `Cell` with (1, 0), `Async` with (0, 0) and `Result` with (0, 1).
3. `selected_type` writes `string` for `name`, `Option<string>` for `favoritePhrase` and `number` for `age`. `block_type` writes `Async<Result<{ … }>>` at `later` and `ReadonlyCell<Async<Result<{ … }>>>` as `data`.
4. The plan of the pet has these steps, shown without arguments and casts. Steps 0 to 3 and the `data` of step 4 are those of the literal without its types in front and its entries. The compiler has not written this plan.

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
- Several layers of one type at one field have the same `removed_by`, so they are nested `Removed` nodes with one `index`, and they give the block one layer. A type that has no layer in the block, or the same starred type a second time, still gives the block its layer.
- In a list, the `PlanLayers` of each item are the `List`. Under `Option*`, a block is `None` if one item of a list of the type `Array<Option<T>>` is `None`.
- A `fn` is a plan of its own, and no type in front of a selection set around a nested `fn` removes a layer inside it. `plan_block` gives `None` at the alias of the `fn`.

## Why

The sections of the main doc let a reader say in its declaration which layers it does not handle itself, and get one value for them. The PRs before this one have put the syntax, the checks, the declared cells, the braces and the runtime function in place without changing what a reader gets. This PR connects them, so it is the first PR in which a block does something for an author, and the demos show it.

## Changes

1. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L49-L56): `EntityDefinition` gets `staying_value_variant`, which `definition_of_literal` (lines 102 to 145) sets from `STAYING_VALUE_VARIANTS` and `definition_of_plugin_entity` (lines 147 to 192) sets to `None`. The memo stands after `in_front_of_selection_set` of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md). `entry_layers.rs` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md): `TypeOfBlock`, `CellLayer` and `EnumLayer` get the three derives.
2. `Scope.enclosing_types` of [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md): entering the braces of a field whose `Cell` layer at the outside stays passes an empty slice, as entering a `fn` does.
3. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L111-L114): `ReaderSelectionSet` gets its two named fields, `ReaderBlock` and `ComputedBy`, and each `.0` of the crates becomes `.selections`. `selectable_reader_selection_set` (lines 400 to 428) and the arm for a block in `reader_item` (lines 486 to 531) set `block`. `computed_by` is `BlockAround` if `scope.enclosing_types` is not empty, and `OwnStep` otherwise.
4. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L797): `reader_selection` stores `entry_layers` in `layers`, also for a selection without braces. For a `match`, it builds the `ReaderMatch` of each removed enum layer before the first enum layer without a `removed_by`, and calls `reader_body` with the type that `selected_target` returns. For the payload of an arm, `reader_body` does the same with the layers that are left. `written_body` and the `ReaderMatch`es of [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) count only the enum layers that the braces go through.
5. `selected_target` applies its rule for a `match` to each layer with a `removed_by` before the first enum layer that is left. The checks of a `match` in `validation.rs` get that type from it, so they report on the enum that is left.
6. [execution_plan.rs](../../../crates/isograph_compiler/src/execution_plan.rs#L32-L59): `PlanData` and the five other types are added, `ExecutionPlanStep.data` and `PlanStep::SelectionSet` change, and the file gets `plan_block`. `compose_selection_set` (lines 261 to 337) copies `block`. `StepField::step` (lines 948 to 966) and `plan_selection_set` (lines 1015 to 1046) build a `PlanData`, with `block` as `Some(plan_block(…))` for a `ReaderBlock` with `OwnStep`. [lib.rs](../../../crates/isograph_compiler/src/lib.rs) exports the six types next to `PlanSelectionSet`.
7. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59): `param_type_module` writes `block_type(types_in_front, object)` as the type of `data`, and the arm for a selection set in `item_type` (line 153) does the same, which also gives the type of the result of a `fn`. `block_type` applies the TypeScript type of each entity, which is `ReadonlyCell` for `Cell`, and has no code for one entity. `layered_type` follows rule 1. In `selected_type` (lines 205 to 230), `read_type` (lines 234 to 259) is left out for a selection whose `Cell` layers at the outside are removed, because the reader then gets the value inside the cell.
8. [generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L346-L359): `selection_set_step_expression` and `field_step_expression` (lines 409 to 425) take the `PlanData`. With a `block`, the `field` that they pass to `step_object` is the call `removeLayers(block_expression(block), f)`, where `f` is the `field` of today. `block_expression` writes the object of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md#what), with `'Entity.Variant'` for an entry with a variant, the name of the entity for one without, which is `'Cell'`, and `null` for `None`. [imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L81-L93): `RuntimeFunctionName` gets `RemoveLayers`.
9. Each other reader of `ExecutionPlanStep.data` and of `PlanStep::SelectionSet` in `crates` takes `selection_set` of the `PlanData`. `cargo build` lists them.
10. Both demos: the literals and the functions of the components that "Tests and demo" lists, and `src/__isograph` of both from `target/debug/isograph compile --config demos/pets/isograph.config.json` and `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json`. [app.test.ts](../../../demos/pets/test/app.test.ts#L12-L17) (lines 12 to 17 and 61 to 69) and [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts#L7-L12) (lines 7 to 12 and 26 to 31) read `data` as the block gives it.
11. Fixtures. The PR adds the compile cases `graphql-block-with-entries`, with `field Pet.Card => Cell(*live) Async(*await) Result(*catch) { *catch *await *live name, later: Async* Result* { *live age } }`, and `graphql-block-with-stars`, with `field Root.Page(id: String) => Cell* Async* Result* Option* { pet(id) { name } }`. Each has a `server.ts`. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files, and `pnpm --filter pets-demo test -u` writes each `run.expected`. The expected plans and runs of the cases that got `Cell*` in [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) change, because their blocks act now.
12. Docs. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1834-L1862): `PlanStep::SelectionSet` (line 1842) and `ExecutionPlanStep.data` (line 1874) get `PlanData`, and a section for `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers` and `RemovedLayer` follows the one of `PlanSelectionSet` (line 1985), each with a `///` comment. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md#L497) does not change, because its plugin reads only `step.field`. The PR adds the guide `docs-website/docs/blocks.md` and its line after `'match'` in [sidebars.ts](../../../docs-website/sidebars.ts#L22): what `Async*`, `Async(*await)` and `Cell*` in front of a selection set do, with the `PetCard` and the `PetDetails` of the demo. The pages that show a reader of a demo get its new function: [quickstart.md](../../../docs-website/docs/quickstart.md#L63), [pagination.md](../../../docs-website/docs/pagination.md#L152), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L58) (lines 58, 101, 169 and 221), [introduction.md](../../../docs-website/docs/plugins/introduction.md#L33) (lines 33 and 46), [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L85) and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L39-L44) (lines 39 to 44).
13. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- A test in `param_type.rs` asserts the `data` type of the `PetCard` of the example, and a second one asserts the type of the same literal with `Cell* Async* Result*` and no entry, which differs only in `later`.
- A test in `generated_plan.rs` asserts the text of step 4 with `petCardBlock`, and a second one asserts `removeLayers(…, returnData)` in the plan of `load: fn() => Cell* Async* { name }`.
- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` asserts "This match needs an arm for `Err`." for `Async(*await) { match *await chart { Pending => {}, Ready => {} } }`.
- A test in `execution_plan.rs` asserts that the block `later: Result* { phone }` in the braces of `owner` is `OwnStep` without a type in front of the declaration and `BlockAround` with one, and that the two nested plans differ.
- The two new compile cases show the plan and, in `run.expected`, `Async.Pending` before the response and the values after it.

The demo change has two parts. [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md) gives every other reader the form that an app would write.

The first part is what must change at this commit, because each block that is in a demo acts now. No literal changes for it.

- Each reader with `Cell*` gets a `ReadonlyCell` as `data`, reads it with one `useCell(data)`, and loses each `useCell` and `ReadCell` on a field with `to Cell<…>`. In `demos/pets` that is [HomePage.tsx](../../../demos/pets/src/HomePage.tsx), where each `Card` gets a plain `Async<Result<Option<…>>>`. In `demos/presidents` it is [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L32-L33) (line 33), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L53-L54) (line 54), [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L31-L37) (line 37), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L36-L37) (lines 37 and 49), [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L38-L46) (line 46), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L67-L69) (lines 68, 69, 103 and 128), [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L83) (line 97) and [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L60) (line 60).
- `PetCard`, with `Cell* Async* Result*`, gets one `ReadonlyCell<Async<Result<{ … }>>>` and checks `Pending` and `Err` once, in place of once for each of `name`, `age` and `tagline`. `PetDetails` and `loadFacts`, with names and entries, change in the same way for the fields with entries.
- `loadFavorites` returns a `ReadonlyCell`, and its caller reads it with one `useCell` ([FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx#L47)). `loadMoreTerms` has no block and does not change.
- `useCell` stays on `President.zoom` and `President.isFavorite`, which have no `to`.

The second part gives each ability of this PR that no reader of the first part has one reader.

```tsx
// demos/pets/src/PetPage.tsx: starred types around braces, and a `fn` in a block
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* Async* Result* Option* {
    pet(id) {
      PetCard
      loadDetails: fn() => PetDetails
    }
  }
`)(({ data }) => {
  // before: `=> Cell* { match pet(id) { … } }` and useCell(data).pet with three checks of `kind`
  // data: ReadonlyCell<Async<Result<Option<{ readonly pet: { readonly loadDetails: …; readonly PetCard: … } }>>>>
  return function PetPageComponent() {
    const page = useCell(data);
    …
  };
});
```

```tsx
// demos/presidents/src/application/components/Stepper.tsx: a block after an alias, inside a block
export const Stepper = iso(`
  field Root.Stepper(termId: TermId) => Cell* {
    previous: Async* Result* Option* {
      neighbor(termId, Neighbor.Predecessor) {
        id
      }
    }
    next: Async* Result* Option* {
      neighbor(termId, Neighbor.Successor) {
        id
      }
    }
  }
`)(({ data, parameters: { termId } }) => {
  // before: `previous: neighbor(termId, Neighbor.Predecessor) { id }`, and the same for `next`
  // previous and next: Async<Result<Option<{ readonly neighbor: { readonly id: TermId } }>>>
  return function StepperComponent({ onSelect }: SelectProps) {
    const { previous, next } = useCell(data);
    …
  };
});
```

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

Of these, only [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) is on `i2`.

- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), for `Block`, `TypeInFront`, `types_in_front` and `Selection.entries`.
- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), for the field of `EntityDefinition` next to which change 1 stands.
- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), for `EnclosingType`, `entry_layers`, `TypeOfBlock`, `CellLayer` and `EnumLayer`.
- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), for `Scope.enclosing_types` and `selected_target`, and because the fields declare `Cell` and the readers of the demos have `Cell*` after it.
- [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md), for the braces, `ReaderSelection.layers` and `layered_type`.
- [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md), for `removeLayers`.
- [pr-data-without-a-constant-cell.md](../../past/async-enum/pr-data-without-a-constant-cell.md), after which `data` has no constant cell around it.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It grows the generated plan by the call of `removeLayers`, it changes the API for plugins, and it changes the type of `data` for every reader with a type in front of its selection set.

## Decisions needed before the build

The owner decides:

- What is the rule for a type with a `Cell` and an `Array`? Item 4 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) says that no rule for a list is decided, and the owner has put lists aside. `PetDetails` selects `nicknames`, `TimelinePage` selects `edges` inside a cell, and `loadFavorites` has `fetch` below two lists. All three have `Cell*`, so their blocks act with this PR, and this question blocks the PR.
  - The section "Lists" of the main doc holds for `Cell*`, and `valueOfBlock` collects the cell of each item. This file is written with this option.
  - The owner states another rule, and `plan_block`, rule 1 and the three readers follow it.

Built as written:

- The fact about the variant that holds the value that stays is a field of `EntityDefinition` with a memo of its own, set from a constant for the three built-in enums until the PR for the declaration syntax.
- `PlanBlockEntry` has the entity and an optional variant, and no variant of its own for `Cell`.
- `ReaderBlock` and `ComputedBy` are in the reader. The reason is in "What".
- `read_type` stays for a selection whose `Cell` at the outside stays, so TypeScript still computes that type from the function of the field.
- A `match` with an arm for a removed layer gets no message of its own.
- `PetPage` gets stars and `Stepper` gets a block after an alias in this PR, because no other reader of a demo has these two forms at this commit.
- The names `staying_value_variant`, `PlanData`, `PlanBlock`, `PlanBlockEntry`, `VariantOfEnum`, `PlanLayers`, `RemovedLayer`, `ReaderBlock`, `ComputedBy`, `plan_block`, `block_expression`, `blocks.md` and the two compile cases.
