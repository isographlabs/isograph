# The fields of the GraphQL plugin and of the presidents demo declare `Cell`, and their readers get `Cell*`

not behavior-preserving

The PR does not split. A field that declares `Cell` makes each `match` on it and each entry before it an error until `Cell*` stands in front of the reader, so the declarations and the readers change in one commit.

## What

The function of each field of the GraphQL plugin that is not a list of objects returns a cell today ([readField.ts](../../../crates/graphql_plugin/src/readField.ts#L11-L24)), and so do twelve functions of the presidents demo that return `latestRecord(…)`. No declared type says so. This PR writes `Cell<…>` into these declared types, and it writes `Cell*` as the first item in front of each reader that has a `match` on such a field or an entry before one. The type `Cell<T>` itself comes from the PR of [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md), which this file calls the PR for the `Cell` type. This PR is changes 11 to 14 of that file, with the readers. In the order of [enum-block-prs.md](./enum-block-prs.md), it stands after PR 2 of track B and before PR 3 of track B. Nothing in this file is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

A block does not act before PR 5 of track B, so a reader with `Cell*` gets what it gets today. No generated type changes, and no plan changes except the plan of one nested `fn`. Each component keeps every `useCell`. What changes for an author is the type that hover, the graph of the demo and a message show, and that a `match` on such a field without `Cell*` is an error.

The PR adds no struct, enum, variant or function. It needs two rules of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) to hold in the checks.

- A `match` handles the outermost enum that is left at its field, and a `Cell` has no variants. Without `Cell*`, `match pet(id) { … }` gets this message at `pet`: "`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is a cell, so it has no variants to match. `Cell*` in front of the selection set removes the cell." The first sentence is `expected_enum_message` with `NonEnumType::Cell` of the PR for the `Cell` type.
- A layer can move into a cell and never out of one, so the entries of `PetCard` and `PetDetails` are valid only with `Cell*` before `Async`. PR 2 of track B reports this.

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

1. `signature` of the GraphQL plugin returns `FieldType::Cell` around `Async<Result<Option<Pet>>>` as the target of `Root.pet`, and `field_type` returns it to hover and to the messages.
2. For the selection `pet(id)`, `entry_layers` of PR 2 of track B returns the layers `Cell`, `Async`, `Result` and `Option`. The nearest block with `Cell` is the declaration, where `Cell` is starred, so the `Cell` layer has a `removed_by`.
3. The check of change 3 finds that the outermost layer left is the `Async`, and reports nothing for the `match`.
4. `selected_target` returns the type inside the `Cell`, as the PR for the `Cell` type has it. The reader, the plan and `param_type.ts` are therefore those of today, and `data` is a `ReadonlyCell<{ readonly pet: ReturnType<typeof Root__pet__read<…>> }>`.
5. At run time, the function of `Root.pet` returns its `ConstructedField`, as today. `pet` in `data` is a cell of the value of the `match`, and the component reads it with the two `useCell` calls above.
6. With PR 5 of track B, the `Cell*` acts, and `data` is one cell of an object whose `pet` is a plain value.

## Why

A block can remove a cell only where the declared type says that a cell stands. Once a field declares `Cell`, a `match` on it needs `Cell*`, so the declarations cannot land without the readers. They can land before a block acts, because the function of such a field returns a `ConstructedField` whose reader is a cell with and without the declaration, so no generated type and no plan depends on it. PR 5 of track B then changes what a block does, and no declared type.

## Changes

1. [lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L396): `signature` puts `FieldType::Cell` around the three types that `async_result_type` returns. A list of objects keeps the target `Pet`. Its test expects `Cell<Async<Result<Option<Pet>>>>` for `friend` and `Cell<Async<Result<String>>>` for `name` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L735-L742)).
2. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L59): `Cell<…>` goes around the type of the twelve declarations whose function returns `latestRecord(…)`, at the lines 59, 72, 85, 126, 137, 157, 180, 201, 228, 246, 261 and 278, and around the type of `President.Biography` of the PR for `_`. The three declarations with `to String` use `applyDirectly` and stay, and so does every field of `isograph_test_plugin` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L403-L409)).
3. `crates/isograph_compiler/src/validation/entries_before_field.rs` of PR 2 of track B: for a selection with a `match`, `entry_errors` reads the result of `entry_layers`. If the outermost layer without a `removed_by` is a `Cell`, it reports the message above at the name of the field. `validate_selection` keeps the type inside the `Cell` layers as the target of a `match` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1083-L1113)), so it reports nothing more. If the PR for the `Cell` type reports a `match` on a `Cell` in another place, that check moves here, because only `entry_errors` has the items around a selection.
4. `demos/pets`: `=> {` becomes `=> Cell* {` in [HomePage.tsx](../../../demos/pets/src/HomePage.tsx#L6) and [PetPage.tsx](../../../demos/pets/src/PetPage.tsx#L6). In [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L5) and [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L5), the line that PR 1 of track B wrote becomes `=> Cell* Async(*await) Result(*catch) {`.
5. `demos/presidents`: `) => {` becomes `) => Cell* {` in the nine field declarations with a `match` on such a field: [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L11), [Lineage.tsx](../../../demos/presidents/src/application/components/Lineage.tsx#L13), [Nameplate.tsx](../../../demos/presidents/src/application/components/Nameplate.tsx#L9), [Stepper.tsx](../../../demos/presidents/src/application/components/Stepper.tsx#L10), [TimelineRow.tsx](../../../demos/presidents/src/application/components/TimelineRow.tsx#L10), [GalleryPage.tsx](../../../demos/presidents/src/application/pages/GalleryPage.tsx#L12), [LineagePage.tsx](../../../demos/presidents/src/application/pages/LineagePage.tsx#L10), [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L10) and [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L15).
6. [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx#L12): the top-level `fn` becomes `fn(ids: Array<PresidentId>) => Cell* {`. Its value is the same object. The folder of its generated plan has another name, because the name is computed from the text of the `fn`.
7. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx#L34): the nested `fn` has its `match` directly after `=>`, and a block needs braces. It becomes `loadMoreTerms: fn(after: Option<Cursor>) => Cell* { match presidentsConnection(pageSize, after) { … } }`, so a call returns `{ presidentsConnection }` in place of the cell. `loadPage` (lines 72 to 75) returns `[page.presidentsConnection, cleanup]` from the pair that `loadMoreTerms(after)` returns, and [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts#L42-L45) reads the same key.
8. Generated files. `target/debug/isograph compile --config demos/pets/isograph.config.json` must leave `demos/pets/src/__isograph` as it is. `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` writes the plans of changes 6 and 7 and nothing else. `./scripts/regenerate-demo-graphs.sh` writes `demos/presidents/graph.mmd` and `graph.dot` with the new types.
9. Fixtures. 35 cases under [compile](../../../crates/isograph_cli/tests/fixtures/compile) have a `match` on a field of the GraphQL plugin, and `grep -rln "match " crates/isograph_cli/tests/fixtures/compile/graphql-*/src` lists them. In each, the field declaration with the `match` gets `Cell*` after its `=>`. In `graphql-fn-selects-the-page`, the `fn` of [page.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-selects-the-page/src/page.ts#L8) gets `=> Cell* {`, and the key of [server.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-selects-the-page/server.ts#L7) gets the same text. In `graphql-link-selected-again`, `more: fn() => match pet(id) { … }` ([page.ts](../../../crates/isograph_cli/tests/fixtures/compile/graphql-link-selected-again/src/page.ts#L14)) gets `=> Cell* { match pet(id) { … } }`. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files, and `pnpm --filter pets-demo test -u` writes each `run.expected`. The hover of a GraphQL field changes there, and so does the first line of [compile.expected](../../../crates/isograph_cli/tests/fixtures/compile/graphql-type-with-the-name-of-a-built-in/compile.expected#L1). The expected plans change only in the two cases with a `fn`.
10. Docs under `docs-website/docs`. The declared types get `Cell<…>` as change 14 of [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md#changes) lists them. Each literal with a `match` on such a field gets `Cell*`: [quickstart.md](../../../docs-website/docs/quickstart.md#L81) (the declaration around line 81), [pagination.md](../../../docs-website/docs/pagination.md#L152) (lines 152 and 171, the second as in change 7), [graphql.md](../../../docs-website/docs/plugins/graphql.md#L101) (lines 101 and 169), [introduction.md](../../../docs-website/docs/plugins/introduction.md#L46) and [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L85) (the declaration around line 85). [match.md](../../../docs-website/docs/match.md#L14) gets one sentence in the section "`match`": a `match` on a field whose type is a `Cell<…>` needs `Cell*` in front of the selection set.
11. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`.

## Tests and demo

- The test of `signature` asserts the two new types (change 1).
- A test in `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs` of PR 1 of track B asserts the message above for a `match` on a field with `to Cell<Async<String>>` without `Cell*`.
- The demos and the 35 cases show the valid form. Both demos compile, typecheck and run their tests with the generated files of today, except the two plans of changes 6 and 7.

`PetPage` changes as in the example, in its first line only. Before this PR that line is `field Root.PetPage(id: String) => {`. Its function does not change, and `useCell` stays on `data` and on `pet`. `PetCard` is this after the PR, and its function keeps `useCell(data)`, `useCell(pet.name)`, `useCell(pet.age)` and `useCell(pet.tagline)` ([PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L13-L16)):

```tsx
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async(*await) Result(*catch) {
    id
    *catch *await name
    *catch *await age
    *catch *await tagline
  }
`)(({ data }) => …);
```

The only function that changes is `TermList` of `TimelinePage`:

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

None of these is on `i2`.

- The PR for the `Cell` type, changes 1 to 10 of [cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md), for `FieldType::Cell` and for braces and a `match` that are on the type inside the `Cell` layers at the outside.
- PR 1 of track B, [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), with the starred form and `Cell` as an item, and with a block after the `=>` of a `fn`.
- PR 2 of track B, [pr-entry-validation.md](./pr-entry-validation.md), with an `entry_layers` that returns a `Cell` layer and sets its `removed_by` for `Cell*`, and with the check for a layer that would move out of a cell.

PRs 3, 4 and 5 of track B do not have to follow in a fixed order. Both demos and the tests pass after this PR and after each of them: PR 3 changes each `match` with empty arms to braces, which need no `Cell*` and keep it, PR 4 changes no generated file, and PR 5 makes each `Cell*` act and changes the functions of the components.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes the declared type of every field of the GraphQL plugin, which is what a plugin returns through the API for plugins, and it makes a `match` without `Cell*` an error for an author.

## Decisions needed before the build

The owner decides:

- What is the rule for a type with a `Cell` and an `Array`? It is item 1 of "Not decided" in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#not-decided), and the owner has put lists aside. Three readers of this PR have `Cell*` around a list: `PetDetails` with `nicknames`, `TimelinePage` with `edges`, and `loadFavorites` with `fetch` below two lists. It blocks changes 4 to 7 for these three.
  - The section "Lists" of the main doc holds for `Cell*`, so it removes the `Cell` of `fetch` below the lists, and the three literals are valid as written. This file is written with this option.
  - The owner states another rule, and the three literals follow it.
- Can a block stand after the `=>` of a `fn`? [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) asks it, and it blocks changes 6, 7 and 9.
  - It can. This file is written with this option.
  - It cannot. Then each `fn` with a `match` on such a field gets a block after an alias inside its braces, as in `fn(ids: Array<PresidentId>) => { page: Cell* { match presidents(ids) { … } } }`, and the caller of `loadFavorites` reads `data.page`.

Built as written:

- The message is the text of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md).
- The check for a `match` on a `Cell` is in `entry_errors`. PR 5 of track B replaces it with the rule for every removed layer.
- `loadMoreTerms` selects its `match` without an alias, so the key is `presidentsConnection`.
- The fixtures and the docs get `Cell*` in this PR and keep their `match`.
