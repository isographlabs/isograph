# Braces and a `match` inside a `Cell` are an error unless a `Cell` in front of a selection set removes that `Cell`

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commit of [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md) (PR 2521), on top of `i2`, which has [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) (PR 2520).

```text
// Root.pet(id: String): Cell<Async<Result<Option<Pet>>>>

=> { match pet(id) { Pending => {} Ready => {} } }
Valid before this PR, and an error after it.

=> Cell* { match pet(id) { Pending => {} Ready => {} } }
Valid before and after.
```

The PR adds one check to the compiler. One nested `fn` of `demos/presidents` gets `Cell*`, and no other generated file, plan or run-time behavior changes.

## What

### The rule

The rule is for a field with a function of an author or of a plugin whose declared type has one or more `Cell` layers at its outside. Braces and a `match` on such a field are on the value in those cells, so each of those `Cell` layers must be removed by a type in front of a selection set around the field.

1. A `match` on such a field needs a `Cell` in front that removes each `Cell` layer at the outside.

   ```text
   // Root.pet(id: String): Cell<Async<Result<Option<Pet>>>>

   => Cell* { match pet(id) { Pending => {} Ready => {} } }
   Valid.

   => Cell(*live) { match *live pet(id) { Pending => {} Ready => {} } }
   Valid.

   => { match pet(id) { Pending => {} Ready => {} } }
   An error at `pet`: The `match` on `pet` is on the value in its `Cell`, and no `Cell` in front of a selection set around `pet` removes that cell.
   ```

2. Braces after such a field need the same.

   ```text
   // Root.favoritePet: Cell<Pet>

   => Cell* { favoritePet { name } }
   Valid.

   => { favoritePet { name } }
   An error at `favoritePet`: The braces after `favoritePet` are on the value in its `Cell`, and no `Cell` in front of a selection set around `favoritePet` removes that cell.
   ```

What follows from the rules that exist:

- A selection without braces and without a `match` has no error, and its reader gets the cell.
- No type in front of a selection set is in scope inside a nested `fn`. `=> Cell* { load: fn() => match pet(id) { … } }` has the error of rule 1, and `load: fn() => Cell* { match pet(id) { … } }` is valid.
- With two `Cell` layers at the outside, both are removed. With `Root.motto: Cell<Cell<Motto>>`, `=> Cell(*live) { *live motto { text } }` has the error of rule 2, because the inner `Cell` stays.
- The type that the braces and the `match` are on does not change. It is the declared type without the `Cell` layers at its outside, which `field_target` returns since PR 2521, and `field_target` does not change. With `Cell*` in front, `pet(id) { name }` is still the error ``Field `Async<Result<Option<Pet>>>.name` is not defined.``

### The check

```rust
// crates/isograph_compiler/src/validation/entries_before_field.rs
// It reports the two errors above for one literal.
pub(crate) fn selections_inside_cell_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
);
```

- It visits each selection of the literal that has braces or a `match`, as `entry_errors` visits each selection.
- It asks `field_function` for the function of the field, and goes on for `SelectableFunction::Attached` and `SelectableFunction::Plugin`.
- It asks `field_type` for the declared type and counts the `Cell` layers at its outside. `layers_of_field` of the same file returns the layers of the field with the type that removes each, from `entry_layers`. The selection has the error if one of the first layers, as many as were counted, has no `removed_by`.
- `types_in_front_and_entry_errors` of `validation.rs` calls it after `entry_errors`, so a literal with an error in a type in front of a selection set gets no error of this check.
- No memo is new. The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the two calls: `field_function` and `field_type` are each asked for one field, and the check uses all of each answer.

An example from the literal to the error, for `=> { match pet(id) { Pending => {} Ready => {} } }`:

1. `selections_inside_cell_errors` visits the selection `pet(id)`, which has a `match`.
2. `field_function` returns the function of the GraphQL plugin, and `field_type` returns `Cell<Async<Result<Option<Pet>>>>`, which has one `Cell` at its outside.
3. No type is in front of the selection set, so `entry_layers` returns the `Cell` layer without a `removed_by`.
4. The author gets the message of rule 1 at `pet`.

## Why

The owner decided that no layer is hidden from the author of a selection set. After [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), braces and a `match` go through a `Cell` that nothing in the literal shows.

## Changes

1. [entries_before_field.rs](../../../crates/isograph_compiler/src/validation/entries_before_field.rs) gets `selections_inside_cell_errors`, and `types_in_front_and_entry_errors` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs)) calls it.
2. Fixtures. Each compile case under [compile](../../../crates/isograph_cli/tests/fixtures/compile) with a `match` on a field of the GraphQL plugin gets `Cell*` after the `=>` of that selection set, and `grep -rln "match " crates/isograph_cli/tests/fixtures/compile/graphql-*/src` lists the cases. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files. The case `entries-before-a-field` gets one literal for each of the two errors.
3. Docs under `docs-website/docs`. Each literal with a `match` on a field of the GraphQL plugin or of the presidents demo gets `Cell*`, in [quickstart.md](../../../docs-website/docs/quickstart.md), [pagination.md](../../../docs-website/docs/pagination.md), [graphql.md](../../../docs-website/docs/plugins/graphql.md), [introduction.md](../../../docs-website/docs/plugins/introduction.md) and [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md). [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) and [match.md](../../../docs-website/docs/match.md) get the rule.
4. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx): the nested `fn` `loadMoreTerms` is the one reader of both demos with a `match` on such a field and no `Cell` in front, so it gets `Cell*`. A type in front needs braces, so a call returns an object with the cell, and `loadPage` reads the key.

   ```tsx
   // before
   // loadMoreTerms: fn(after: Option<Cursor>) => match presidentsConnection(pageSize, after) {
   //   Pending => {}
   //   Ready => match { … }
   // }
   (_first: number, after: Option<Cursor>) => loadMoreTerms(after),

   // after
   // loadMoreTerms: fn(after: Option<Cursor>) => Cell* {
   //   match presidentsConnection(pageSize, after) {
   //     Pending => {}
   //     Ready => match { … }
   //   }
   // }
   (_first: number, after: Option<Cursor>) => {
     const [page, cleanup] = loadMoreTerms(after);
     return [page.presidentsConnection, cleanup] as const;
   },
   ```

   The generated `param_type.ts` of `TimelinePage` and the plan of `loadMoreTerms` under `loadables` change with it, and [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts) reads the key `presidentsConnection` of the object that `loadMoreTerms` returns.

## Tests and demo

- A test in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` asserts no error for the two valid literals of rule 1 and the message for the third.
- A second test asserts no error and the message for the two literals of rule 2.
- A third test asserts the message for `=> Cell* { load: fn() => match pet(id) { Pending => {} Ready => {} } }` and for `=> Cell(*live) { *live motto { text } }`.

Each other reader of both demos with a `match` on such a field has `Cell*` in front on `i2`. `loadMoreTerms` of `TimelinePage` has none on `i2` and after PR 2521, and this PR adds it. A project with the error writes no generated file, so a demo cannot show the error.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), after which a field declares its `Cell`.
- [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), for `entry_layers`, `layers_of_field` and `types_in_front_and_entry_errors`.

It needs no code of [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md), and the two land in either order.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- The rule is for the `Cell` layers at the outside of the declared type of a field with a function, because the braces go through exactly these. A member of a struct with a `Cell` is [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). A `Cell` inside an enum layer, as in `Option<Cell<Kennel>>`, keeps what it has today: the braces after the arm `Some` are on the `Cell`, with and without `Cell*`.
- The check has a message of its own. The other option resolves the braces on the type with the `Cell` and gives the message of a field that a type does not have. Then a field that is declared on every type, such as `log`, could be selected in the braces of a cell that stays, and at run time the selection would still be constructed on the value in the cell.
- The messages give no advice to write `Cell*`, as the messages of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) give none.
- The error is at the name of the field.
- `loadMoreTerms` selects its `match` without an alias, so the key of the object is `presidentsConnection`.
- The name `selections_inside_cell_errors` and the texts of the two messages are proposals.
