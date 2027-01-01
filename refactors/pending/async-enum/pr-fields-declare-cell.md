# The fields of the GraphQL plugin and of the presidents demo declare `Cell`, and their readers get `Cell*`

not behavior-preserving

The PR does not split. A field that declares `Cell` makes each `match` on it and each entry before it an error until `Cell*` stands in front of the reader, so the declarations and the readers change in one commit.

## What

The function of each field of the GraphQL plugin that is not a list of objects returns a cell today ([readField.ts](../../../crates/graphql_plugin/src/readField.ts#L11-L24)), and so do thirteen functions of the presidents demo that return `latestRecord(…)`. No declared type says so. This PR writes `Cell<…>` around these declared types, and it writes `Cell*` as the first type in front of each reader that has a `match` on such a field or an entry before one.

The compiler part for braces is built as commit d77b5ba13f ("WIP: braces go through a Cell"), on top of the built commit of [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) and of the PR for `_` ([opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md)). It is not pushed. The rest of this file is not built, and nothing of it has run. The line numbers are those of that commit.

A block does not act before [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), so a reader with `Cell*` gets what it gets today, and each component keeps every `useCell`. No function of a field changes. No generated type changes, and no plan changes except the plan of one nested `fn`. What changes for an author is the type that hover, the graph of the demo and a message show, and that a `match` on such a field without `Cell*` is an error.

```rust
// crates/iso_types/src/built_in.rs, which is built
pub static CELL: LazyLock<EntityName>;

// crates/iso_types/src/iso_type.rs, which is built
impl FieldType {
    /// The type inside the `Cell` layers at the outside, such as
    /// `Option<Cell<Pet>>` for `Cell<Cell<Option<Cell<Pet>>>>`.
    pub fn inside_cells(&self) -> &Self;
}

// crates/isograph_compiler/src/validation/expected_enum.rs, which is built without the second sentence of its message
pub(crate) enum NonEnumType {
    #[strum(to_string = "`{0}` is a cell")]
    Cell(EntityType<FieldType>),
    // the other variants as today
}

// crates/isograph_compiler/src/field_declaration.rs, which is built with `body` in place of `selection` and without `enclosing`
/// The type that the body of `selection` is on.
pub(crate) fn selected_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
    selection: Option<&Selection>,
    enclosing: &[EnclosingType],
) -> Option<DiagnosticResult<FieldType>>;

// crates/isograph_compiler/src/resolve_selection.rs, where `enclosing` is new
pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    parent: ParentType<'_>,
    selection: &Selection,
    enclosing: &[EnclosingType],
    replaceable: Option<ReplaceableSelection<'_>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(SelectableKey, Option<ResolvedSelection>)>;

// crates/isograph_compiler/src/check_value.rs
pub(crate) struct Scope<'a> {
    /// The types in front of the selection sets around the selection, those
    /// of the nearest one first. The ones around a nested `fn` are left out.
    pub(crate) enclosing_types: &'a [EnclosingType], // new
    // the other fields as today
}

// crates/isograph_compiler/src/enclosing_types.rs, of pr-entry-validation.md
/// The items of the types in front of one selection set, with `block: 0`
/// and `FnBetween::NoFn`.
pub(crate) fn types_of_block<'a>(types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>) -> Vec<EnclosingType>;
```

The rules of `selected_target`, for a field with a function of an author or of a plugin:

- For braces and for a selection without a body, it returns `inside_cells()` of the declared type, with and without `Cell*`. The function of the field runs the nested plan on each value of its cell, so the braces go through a cell that stays. This rule is built.
- For a `match`, it returns the declared type without each `Cell` layer at its outside that a type in front of a selection set removes. It asks `entry_layers` of [pr-entry-validation.md](./pr-entry-validation.md) with `enclosing` and the entries of `selection`, and it goes into the type argument for each `Cell` layer at the start of the result that has a `removed_by`. It counts only the `Cell` layers that the declared type has before the type arguments of the record are put in, as `inside_cells` does.
- A `match` on a type that is still a cell is the error ``"`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is a cell, so it has no variants to match. `Cell*` in front of the selection set removes the cell."`` The first sentence is built.
- A struct member and a field of the compiler get the type as it is, so a cell of a type argument of the record is a part of the value.

What follows:

- `iso` demands a `ConstructedField<R>` from the function, with `R` for `inside_cells()` of the declared type, so a function keeps returning `latestRecord(…)` and `readField(…)`. TypeScript does not check that the function returns a cell. This is built.
- The alias of a `_` is inferred from `inside_cells()` of the declared type. This is built.
- Only a `Cell` layer is left out for a `match` before the blocks act. The function runs the plan of the `match` on each value of its cell, with and without `Cell*`, so the reader is the one of today. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) leaves out a removed enum layer too.
- A layer can move into a cell and never out of one ([enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#what-a-block-removes)), so the entries of `PetDetails` and of `loadFacts`, and the `Async*` of `PetCard`, are valid only with `Cell*` before `Async`. `LeavesCell` of [pr-entry-validation.md](./pr-entry-validation.md) reports it.
- A block after the `=>` of a `fn` needs no code of its own. `reader_loadable` and `validate_loadable` pass the item after the `=>` to `reader_item` and `validate_item`, whose arm for a block sets `enclosing_types`, as for a block after an alias. Until the blocks act, a call of such a `fn` returns the object of the selection set of the block.

One example from start to end is `PetPage` of `demos/pets`.

```tsx
// Root.pet: Cell<Async<Result<Option<Pet>>>>, which was Async<Result<Option<Pet>>>
export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            loadDetails: fn() => PetDetails
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const pet = useCell(useCell(data).pet);
    …
  };
});
```

1. `signature` of the GraphQL plugin returns the entity `Cell` around `Async<Result<Option<Pet>>>` as the target of `Root.pet`, and `field_type` returns it to hover and to the messages.
2. `selectable_reader_selection_set` puts the starred `Cell` of the declaration into `Scope.enclosing_types`. For the selection `pet(id)`, `reader_selection` passes it to `resolve_selection`, which passes it to `selected_target`. `entry_layers` returns the layers `Cell`, `Async`, `Result` and `Option`, and the `Cell` has a `removed_by`, so `selected_target` returns `Async<Result<Option<Pet>>>`.
3. `reader_body` builds the `ReaderMatch` of today on that type. The reader, the plan and `param_type.ts` are those of today, and `pet` in `data` is a `ReturnType<typeof Root__pet__read<…>>`.
4. At run time, the function of `Root.pet` returns its `ConstructedField`, as today. `pet` in `data` is a cell of the value of the `match`, and the component reads it with the two `useCell` calls above.
5. Without `Cell*`, `selected_target` returns the type as it is, and the author gets the message above at `pet`.

## Why

A block can remove a cell only where the declared type says that a cell stands. Once a field declares `Cell`, a `match` on it needs `Cell*`, so the declarations cannot land without the readers. They can land before a block acts, because the function of such a field returns a `ConstructedField` whose reader is a cell with and without the declaration, so no generated type and no plan depends on it. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) then changes what a block does, and no declared type.

## Changes

1. Commit d77b5ba13f has built these three: `CELL` ([built_in.rs](../../../crates/iso_types/src/built_in.rs#L11-L12)), `inside_cells` ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L238-L247)), and `selected_target` with the parameter `body` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L271-L292)). Its callers are `resolved_selection` ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L565-L582)), `target_record` ([selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L77-L96)) and `fields_with_targets` ([missing_field.rs](../../../crates/isograph_compiler/src/validation/missing_field.rs#L52)). The commit also has the sentences about braces in `fields.md`, `isograph-rules.md`, `mental-model.md` and `plugin-api.md` under `docs-website/docs`.
2. The same commit has built this change: `field_overload` matches on `target.map(FieldType::inside_cells)` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L177)), and `inferred_type` passes `type_.inside_cells()` ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs#L145-L150)).
3. `NonEnumType::Cell` is built ([expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L39-L40)), and `enum_type` returns it for the entity `Cell`. This PR adds the second sentence of the message for that variant, where `found_text` writes the message.
4. [check_value.rs](../../../crates/isograph_compiler/src/check_value.rs#L23-L28): `Scope` gets `enclosing_types`. `enclosing_types.rs` of [pr-entry-validation.md](./pr-entry-validation.md) gets `types_of_block`, and `enclosing_types_of_item` calls it for each selection set around its item. Of the eight places that build a `Scope`, those of a field declaration pass `types_of_block` of `declaration.types_in_front` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L431), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L755)). Those of a top-level `fn` pass an empty slice ([anonymous_field.rs](../../../crates/isograph_compiler/src/anonymous_field.rs#L24), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L290)). `reader_loadable` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L646)) and `validate_loadable` (`validation.rs`, line 412) set an empty slice where they build the `Scope` of a `fn`, and the `Scope` with the variables of the `fn` keeps it (lines 670 and 448). The arm for a block in `reader_item` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L501)) and in `validate_item` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L981)) passes the types of the block first and the ones that it received with 1 added to each `block`.
5. `selected_target` takes `selection` and `enclosing`, and applies the rule for a `match`. `resolve_selection` ([resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L540)) takes `enclosing` and passes it on. `reader_selection` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L754-L775)) and `validate_selection` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1030-L1053)) pass `scope.enclosing_types`. `target_record` passes what `enclosing_types_of_item` returns for the parent of the selection, and `fields_with_targets` passes `None` and an empty slice.
6. [lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L396): `signature` puts `entity_type(*CELL, …)` around the three types that `async_result_type` returns. A list of objects keeps the target `Pet`. Its test expects `Cell<Async<Result<Option<Pet>>>>` for `friend` and `Cell<Async<Result<String>>>` for `name` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L738-L741)).
7. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L59): `Cell<…>` goes around the type of the twelve declarations whose function returns `latestRecord(…)`, at the lines 59, 72, 85, 126, 137, 157, 180, 201, 228, 246, 261 and 278. `President.Biography` gets `to Cell<Async<Result<_>>>` ([BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx#L8)). If the demo change of [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) is on `i2`, the function of `President.funFact` returns `latestRecord(loaded(wrapper))` again. The three declarations with `to String` use `applyDirectly` and stay, and so does every field of `isograph_test_plugin` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L403-L409)).
8. `demos/pets`: `=> {` becomes `=> Cell* {` in [HomePage.tsx](../../../demos/pets/src/HomePage.tsx#L6) and [PetPage.tsx](../../../demos/pets/src/PetPage.tsx#L6). The line that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) wrote becomes `=> Cell* Async* Result* {` in [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L5) and `=> Cell* Async(*await) Result(*catch) {` in [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L5).
9. `demos/presidents`: `) => {` becomes `) => Cell* {` in the nine field declarations with a `match` on such a field: [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L11), [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L13), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L9), [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx#L10), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L10), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L12), [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L10), [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L10) and [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L15).
10. Two `fn`s of `demos/presidents` get a block after their `=>`. `loadFacts` of [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L15) keeps its line `loadFacts: fn() => Cell* Async(*await) Result(*catch) {`, which has `Cell*` since [pr-entry-validation.md](./pr-entry-validation.md).
    - [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx#L12): the top-level `fn` becomes `fn(ids: Array<PresidentId>) => Cell* {`. A call returns the same object. The folder of its generated plan has another name, because the name is computed from the text of the `fn`.
    - [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L34): the nested `fn` has its `match` directly after `=>`, and a block needs braces. It becomes `loadMoreTerms: fn(after: Option<Cursor>) => Cell* { match presidentsConnection(pageSize, after) { … } }`, so a call returns `{ presidentsConnection }` in place of the cell. `loadPage` (lines 72 to 75) returns `[page.presidentsConnection, cleanup]` from the pair that `loadMoreTerms(after)` returns, and [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts#L42-L45) reads the same key.
11. Generated files. `target/debug/isograph compile --config demos/pets/isograph.config.json` must leave `demos/pets/src/__isograph` as it is. `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` writes the files of `loadFavorites` and of `loadMoreTerms` and nothing else. `./scripts/regenerate-demo-graphs.sh` writes `demos/presidents/graph.mmd` and `graph.dot` with the new types.
12. Fixtures. 35 cases under [compile](../../../crates/isograph_cli/tests/fixtures/compile) have a `match` on a field of the GraphQL plugin, and `grep -rln "match " crates/isograph_cli/tests/fixtures/compile/graphql-*/src` lists them. In each, the field declaration with the `match` gets `Cell*` after its `=>`. In `graphql-fn-selects-the-page`, the `fn` of [page.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-selects-the-page/src/page.ts#L8) gets `=> Cell* {`, and the key of [server.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-selects-the-page/server.ts#L7) gets the same text. In `graphql-link-selected-again`, `more: fn() => match pet(id) { … }` ([page.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-link-selected-again/src/page.ts#L14)) gets `=> Cell* { match pet(id) { … } }`. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files, and `pnpm --filter pets-demo test -u` writes each `run.expected`. The hover of a GraphQL field changes there, and so does the first line of [compile.expected](../../../crates/isograph_cli/tests/fixtures/compile/graphql-type-with-the-name-of-a-built-in/compile.expected#L1). The expected plans change only in the two cases with a `fn`. The case `match-errors` of the LSP fixtures gets the second sentence of the message.
13. Docs under `docs-website/docs`. Each declared type of a field of the GraphQL plugin and of the presidents demo that a page shows gets `Cell<…>`. Each literal with a `match` on such a field gets `Cell*`: [quickstart.md](../../../docs-website/docs/quickstart.md#L81) (the declaration around line 81), [pagination.md](../../../docs-website/docs/pagination.md#L152) (lines 152 and 171, the second as in change 10), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L101) (lines 101 and 169), [introduction.md](../../../docs-website/docs/plugins/introduction.md#L46) and [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L85) (the declaration around line 85). [match.md](../../../docs-website/docs/match.md#L14) gets one sentence in the section "`match`": a `match` on a field whose type is a `Cell<…>` needs `Cell*` in front of the selection set.
14. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- Commit d77b5ba13f has three tests: `the_entities_that_the_compiler_names_are_declared` covers `CELL`, the case `match-errors` has a `match` on a field with `to Cell<String>`, and `a_cell_at_the_outside_of_a_target_is_not_in_the_constructed_field` in `generate_artifacts.rs` asserts `ConstructedField<never extends T ? Pet : never>` for `to Cell<Pet>` with braces on it.
- The test of `signature` asserts the two new types (change 6).
- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) asserts no error for `=> Cell* { match chart { Pending => {}, Ready => {} } }` with `chart` of the type `Cell<Async<String>>`, and the message with both sentences for the same literal without `Cell*`.
- A second test there asserts no error for `load: fn() => Cell* { match chart { Pending => {}, Ready => {} } }`, and the message for `=> Cell* { load: fn() => match chart { Pending => {}, Ready => {} } }`, because a type in front of a selection set around a nested `fn` removes nothing inside it.
- The demos and the 35 cases show the valid form. Both demos compile, typecheck and run their tests with the generated files of today, except the files of change 11.

`PetPage` changes as in the example, in its first line only, and its function keeps `useCell` on `data` and on `pet`. The only function of a component that changes is `TermList` of `TimelinePage`:

```tsx
// before
(_first: number, after: Option<Cursor>) => loadMoreTerms(after),
// after
(_first: number, after: Option<Cursor>) => {
  const [page, cleanup] = loadMoreTerms(after);
  return [page.presidentsConnection, cleanup] as const;
},
```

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
pnpm compile-libs
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

Of these, only [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md) and [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) are on `i2`.

- [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), for the entity `Cell` and its TypeScript type.
- The PR for `_`, [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md). Commit d77b5ba13f is built on top of it, and `inferred_type` of change 2 is its function.
- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), for the blocks and for the types that it wrote in front of `PetCard`, `PetDetails` and `RevealFunFact`.
- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), which accepts `Cell` in front of a selection set.
- [pr-entry-validation.md](./pr-entry-validation.md), for `EnclosingType`, `enclosing_types_of_item`, `entry_layers` and `LeavesCell`.

Changes 1 to 3 need only the first two, so they can land as a PR of their own before the other three are on `i2`. [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) and [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) land before or after this PR. Both demos and the tests pass after each of the three.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes the declared type of every field of the GraphQL plugin, which is what a plugin returns through the API for plugins, and it makes a `match` without `Cell*` an error for an author.

## Decisions needed before the build

The owner decides:

- What does the function of a field return if the type of the field has a `Cell` at its outside? It blocks every change of this PR.
  - The function returns what it returns today, and `iso` demands `ConstructedField<R>` with `R` for the type inside those `Cell` layers. Commit d77b5ba13f builds this option, and this file and every other file of the series are written with it. No function of the plugin or of the demo changes, and no generated type changes. TypeScript does not check that the function returns a cell. A `Cell` at the outside of the type of a field with a function says what the function returns around its records, and a `Cell` at every other position is a part of a record.
  - The record of the field is the cell, as the built commit of [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) has it. The thirteen functions of the demo and `readField` of the plugin return `applyDirectly(cell)`, and TypeScript checks the declared type. Braces and a `match` inside a cell then need a function of `@isograph/runtime` that runs a nested plan on each value of a cell, and a step of the generated plan that calls it, so the plan and the API for plugins grow. Changes 1 and 2 fall away, `latestRecord.ts` of the demo and `constructLatest.ts` of the plugin move into the runtime, and a `Cell` means the same at every position. Item 1 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) is this question.
- What is the rule for a type with a `Cell` and an `Array`? Item 4 of "Not decided" in [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#not-decided) says that no rule for a list is decided, and the owner has put lists aside. Three readers of this PR have `Cell*` around a list: `PetDetails` with `nicknames`, `TimelinePage` with `edges`, and `loadFavorites` with `fetch` below two lists. It blocks changes 8 to 10 for these three.
  - The section "Lists" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) holds for `Cell*`, so it removes the `Cell` of `fetch` below the lists, and the three literals are valid as written. This file is written with this option.
  - The owner states another rule, and the three literals follow it.

Built as written:

- Before the blocks act, only a `Cell` layer is left out for a `match`, and a `match` under `Async*` is still on the `Async`.
- `Scope.enclosing_types` is the list for the reader and for the checks of `validation.rs`, which have no path, and `enclosing_types_of_item` of [pr-entry-validation.md](./pr-entry-validation.md) returns the list for the parent of an item.
- `selected_target` takes the selection in place of its body, because the rule for a `match` needs the entries.
- `loadMoreTerms` selects its `match` without an alias, so the key is `presidentsConnection`. [pr-braces-on-the-named-type.md](./pr-braces-on-the-named-type.md) takes the block away again.
- The fixtures and the docs get `Cell*` in this PR and keep their `match`.
- The name `types_of_block`.
