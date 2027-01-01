# `Type*` and `Type(*name)` in front of a selection set are validated: the type can stand there, and the parentheses hold one name

not behavior-preserving

A literal that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) accepts can get one of three new errors, and a literal without `*` gets the errors of today. No generated file, no plan and no run-time behavior changes.

## What

This PR validates each enum in front of a selection set by itself. It reads no selection and no type of a field, which [pr-entry-validation.md](./pr-entry-validation.md) does. An error is at the name of the enum.

```rust
// crates/iso_types/src/built_in.rs, next to OPTION
pub const ASYNC: &str = "Async";
pub const RESULT: &str = "Result";
// crates/isograph_compiler/src/entity_definition.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemovableLayer { Cell, Enum }
#[memo]
pub(crate) fn removable_layer<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> DiagnosticResult<Option<RemovableLayer>>;
// crates/isograph_compiler/src/validation.rs
fn check_block_enums<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, enums: impl Iterator<Item = &'a WithSpan<BlockEnum>>, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

- `later: Acess(*await) { name }` gives ``Entity `Acess` is not defined.``, which is the error of `removable_layer`.
- `later: Stay* { name }` gives `` `Stay` cannot stand in front of a selection set. Only `Async`, `Result`, `Option` and `Cell` can.``, because `removable_layer` returns `None`. `Array` is no enum, so it gets this error too.
- `later: Async(*await, *now) { name }` gives ``The parentheses after an enum of a block hold exactly one name, as in `(*await)`.``

`removable_layer` returns one fact for one name. The fact is whether a type with this name can stand in front of a selection set, and which kind of layer it then removes. It returns `Some` for four names: `Cell` for the name `Cell`, and `Enum` for `Async`, `Result` and `Option` if `entity_definition` has an enum with that name. For every other name it reads `entity_definition` as `id_member` does, so a name without a definition is the first error above, and a defined one is `None`. A key or a variant that did not parse does not change its answer. No syntax sets the fact until [enum-block-declaration.md](./enum-block-declaration.md) lands. `check_block_enums` reads only whether the answer is `Some`, and `entry_layers` of [pr-entry-validation.md](./pr-entry-validation.md) reads which of the two it is.

```tsx
// `Stay` is an enum of the project.
export const PetCard = iso(`
  field Pet.PetCard => Cell* Asinc(*await) Result(*catch, *fail) Stay* {
    name
  }
`)(({ data }) => …);
```

1. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`, which calls `check_block_enums` with the `enums` of the declaration.
2. `removable_layer` returns `Some(Cell)` for `Cell`, and `check_block_enums` reports nothing.
3. It returns an error for `Asinc`, and the author gets ``Entity `Asinc` is not defined.`` at `Asinc`.
4. It returns `Some(Enum)` for `Result`. The parentheses hold two names, so the author gets the third message at `Result`.
5. It returns `None` for `Stay`, and the author gets the second message at `Stay`.

## Why

After [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), `Foo* { name }` compiles, and nothing says that `Foo` removes no layer. `removable_layer` is the one place that says which types can stand in front of a selection set. Every later rule reads the memo, and no rule compares the name of a type.

## Changes

The line numbers are those of commit 5d038e111a on `i2`, before [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) is built.

1. [built_in.rs](../../../crates/iso_types/src/built_in.rs#L17-L21) gets `ASYNC` and `RESULT` next to `OPTION`, and [lib.rs](../../../crates/iso_types/src/lib.rs#L12-L14) exports them. `CELL` is there if the first part of PR 2 of track A has landed, and this PR adds it otherwise.
2. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L362-L384) gets `RemovableLayer` and `removable_layer` after `id_member`. An entity that is not defined is `unknown_entity_diagnostic`, as in line 370.
3. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909) gets `check_block_enums`. For each enum, it reports the error of `removable_layer`, or the message for `Stay` if the memo returns `None`. It reports the message for the parentheses if `every_item` of the names is `Some` with another length than 1, as `check_wrapper` does ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)). `check_names_in_item` calls it in its arm for `Block`, before `check_names_in_set`, and `selectable_declaration_errors` calls it for `declaration.enums` before line 735.
4. In [reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91), the condition of line 87 also holds for `EntityNameWrapperParent::BlockEnum`, so that go to definition, references and rename treat an enum in front of a selection set as a use of its entity.
5. The section that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) gets the four names and the rule for the parentheses. `scripts/regenerate-lsp-fixtures.sh` writes the new errors into `responses.expected` of the two fixtures of that PR, for each literal there that has one. No file of a demo and no generated file changes, and the PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The language server shows the new errors without a change of its own.

## Tests and demo

The tests are in the new `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, with `mod enum_blocks;` in [mod.rs](../../../crates/isograph_compiler/src/iso_type_tests/mod.rs#L1-L7).

- One test for each of the three errors asserts the message and the text at the span, with the literal that "What" gives for it.
- One test asserts no error for `=> Cell* Async(*await) Result* Option(*nonNull) { name }`.
- A test of `literal_references` asserts that the `Async` of `later: Async* { name }` is a reference to the entity `Async`.

The demo changes no declaration. The enums that [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) writes into `PetCard`, `PetDetails` and `RevealFunFact` have no error, so both demos compile, and that is what the demos show. A project with one of the new errors writes no generated file, so a demo cannot hold one, and the tests show the errors.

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

It depends on [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), which is not on `i2`, for `BlockEnum`, `BlockEnumForm`, `Block.enums` and `SelectableDeclaration.enums`. Everything else that it reads is on `i2`. `Async`, `Result` and `Option` are enums of [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso) since commits 3a956dd2a4 and 55f1802aff.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- This PR has no error for a name that two enums introduce, in one block or in a block inside another block. [pr-entry-validation.md](./pr-entry-validation.md) says to which of them an entry refers. The other option is an error at the second enum, which is a check of this PR.
- An enum can introduce the name `_`, which no entry can use. The PR for `*_` in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) makes it an error.
- `RemovableLayer` gets both variants here, and this PR reads only whether the memo returns `Some`.
- Go to definition, references and rename treat an enum in front of a selection set as a use of its entity from this PR on, and not from the syntax PR on.
- The names of the enum, the memo and the function and the texts of the messages are proposals.
