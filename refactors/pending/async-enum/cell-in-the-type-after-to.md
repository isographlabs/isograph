# `Cell<T>` is a layer in the type after `to` of a field

not behavior-preserving

## What

This PR adds `Cell<T>` to the type after `to`. It is PR 2 of [declared-type-of-a-field.md](./declared-type-of-a-field.md), which has the rules and the model. The GraphQL plugin and the presidents demo declare a `Cell` where a function returns a cell today. For these fields, hover, the graph of the demo and one error message show `Cell<…>`. No file under `__isograph` changes, and nothing changes at run time. Nothing in this doc is built, and nothing has run. The line numbers are those of commit 90d2428e0a on `i2`, before PR 1 is built.

```rust
// crates/iso_types/src/built_in.rs
pub const CELL: &str = "Cell";

// crates/iso_types/src/iso_type.rs. PR 1 adds this enum without `Cell`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, strum::Display)]
pub enum FieldType {
    #[strum(to_string = "Cell<{0}>")]
    Cell(Box<FieldType>),
    #[strum(transparent)]
    Entity(EntityType<FieldType>),
    #[strum(transparent)]
    Parameter(TypeParameterName),
    #[strum(transparent)]
    Opaque(OpaqueType),
}

impl FieldType {
    pub fn inside_cells(&self) -> &FieldType;
}

// crates/isograph_compiler/src/validation/expected_enum.rs
pub(crate) enum NonEnumType {
    #[strum(to_string = "`{0}` is a cell")]
    Cell(FieldType),
    // The other variants stay.
}

// crates/isograph_compiler/src/plugin.rs
pub struct Field {
    /// The type after `to`, such as `Owner` in `field Pet.owner to Owner`. A
    /// selection can select from this type. `FieldType::Cell` stands at each
    /// position where the function returns a cell. `None` is a field without
    /// `to`. Its value is what the function returns, and TypeScript infers the
    /// type.
    pub target: Option<FieldType>,
    // The other members stay.
}
```

No other signature changes, because PR 1 has put `FieldType` into every place that holds the type of a field or of a selection. `inside_cells` returns the type inside the `Cell` layers at the outside of a type, so it returns `Option<Cell<Pet>>` for `Cell<Cell<Option<Cell<Pet>>>>`.

One declaration from start to end:

```ts
export const fetchPresident = iso(`
  field PresidentRef.fetch to Cell<Async<Result<President>>>
`)(({ self }) => latestRecord(…));
```

1. The parser returns a `TypeAnnotation` with the name `Cell` and one type argument. It does this today.
2. The function that resolves the type after `to` returns `FieldType::Cell` around the `FieldType` of `Async<Result<President>>`, and `SelectableDefinition::target` holds it. A plugin returns the same value in `Field::target`.
3. `field_type` returns it to hover, to the graph and to the messages, which print `Cell<Async<Result<President>>>`.
4. For a selection of the field, `selected_type` returns the same type. `selected_target` returns `inside_cells()` of it, which is `Async<Result<President>>`. The braces and the `match` of the selection are on that type, as today. The function returns a `ConstructedField`, whose two functions apply the selection set to the record inside the cell.
5. `typescript_artifacts` writes `ConstructedField<Async<Result<President>>>` as the type that the function returns, from `inside_cells()`. This is the text of today. TypeScript computes the type of the reader from the function, and the reader gets a `ReadonlyCell`, as today.

A `Cell` at another position, as in `to Option<Cell<Number>>`, is written as `ReadonlyCell<number>` in TypeScript. No selection goes through it in this PR. A `match` on the payload of `Some` is the error "The payload of `Some` has type `Cell<Number>`, and `Cell<Number>` is a cell, so it has no variants to match." A selection in braces on it finds only a field on every type, such as `field<T> T.luckyNumber`, whose function receives the cell.

## Why

A block can remove a cell only where the declared type says that a cell stands, and the executor never inspects a value to find one. This PR puts that fact into the declared types before any block reads it, so the PRs of [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) change the compiler and the executor without changing a declaration. `Cell` is a variant of `FieldType` and no entity, so the type of a parameter, of a member and of a payload cannot hold one, and no check has to reject it there.

## Changes

1. [built_in.rs](../../../crates/iso_types/src/built_in.rs#L17-L21): add `CELL` below `OPTION`, and export it from `lib.rs` next to `OPTION`.
2. [iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L100-L141): add the variant `Cell` to the `FieldType` of PR 1, and `inside_cells`. In the functions of `FieldType` that PR 1 writes in the form of those of `IsoType`, `substitute` substitutes inside a `Cell` and keeps it, and `entity_name` returns `None` for it. Add `Cell<Option<Pet>>` to the test `a_type_prints_as_written` ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L186)).
3. [matching.rs](../../../crates/iso_types/src/matching.rs#L21-L38): in `bind`, add the arm `(IsoType::Entity(_), FieldType::Cell(_)) => None`. A type parameter of the parent binds to the whole `FieldType`, with its cells, through the first arm.
4. [declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L369-L495): PR 1 adds three functions for the type after `to`, next to `resolve_type_with`, `unchecked_type` and `check_type`. In each, after the lookup of a type parameter and before the lookup of an entity, the name `CELL` with one type argument gives `FieldType::Cell` of that argument. Another number of arguments gives `TypeArgumentCountError { entity: CELL, declared: 1, passed }`, reported at the annotation as in [declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L434-L437). The three functions for an `IsoType` do not change, so a `Cell` in another type stays "Entity `Cell` is not defined." ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L404-L411)).
5. [selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L371-L386): `written_name` returns `CELL` for a `Cell`, which is the name that the parser gives to `SelectableKind::To` ([selectable_kinds.rs](../../../crates/isograph_compiler/src/selectable_kinds.rs#L21-L25)). `only_type_argument` returns `None` for a `Cell`.
6. [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L266-L273): `selected_target` returns `inside_cells()` of the type after the substitution. `selected_type` below it does not change.
7. [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L45-L54) and [expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L31-L43): add `NonEnumType::Cell`, return it from `entity_type` for a `Cell`, and print it in `found_text` with the arm of `Struct` ([expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L62-L64)).
8. [field_key.rs](../../../crates/isograph_compiler/src/field_key.rs#L106-L113): `FieldOwner::from` returns `EveryType` for a `Cell`.
9. [plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L551-L554): replace the comment of `Field::target` with the one above.
10. [imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L292-L303): `iso_type` writes `ReadonlyCell<…>` around the type inside a `Cell`. [iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L192-L214): `field_overload` passes `target.inside_cells()` to `iso_type`, and `opaque_application` looks inside a `Cell` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L262-L279)). [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L219-L224) does not change, because `WholeRecord` holds what `selected_target` returns.
11. [lib.rs](../../../crates/graphql_plugin/src/lib.rs#L376-L396): `signature` puts `FieldType::Cell` around the three types that `async_result_type` returns. A list of objects keeps the target `Pet`. Its test expects `Cell<Async<Result<Option<Pet>>>>` for `friend` and `Cell<Async<Result<String>>>` for `name` ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L735-L742)).
12. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L59): put `Cell<…>` around the type of the twelve declarations whose function returns `latestRecord(…)`, at the lines 59, 72, 85, 126, 137, 157, 180, 201, 228, 246, 261 and 278, and around the type of `President.Biography` of PR 1. The three declarations with `to String` use `applyDirectly` and stay, and so does every field of `isograph_test_plugin` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L403-L409)).
13. Generated files and fixtures. `./scripts/regenerate-demo-graphs.sh` writes `demos/presidents/graph.mmd` and `graph.dot` with the new types. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files under `crates/isograph_cli/tests/fixtures`. The hover of a GraphQL field changes there, and so does the first line of [compile.expected](../../../crates/isograph_cli/tests/fixtures/compile/graphql-type-with-the-name-of-a-built-in/compile.expected#L1), which gets the target `Cell<Async<Result<Number>>>`. `pnpm --filter presidents-demo iso compile` and `pnpm --filter pets-demo iso compile` must leave `src/__isograph` as it is.
14. Docs under `docs-website/docs`. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1222-L1247) gets the variant `Cell` in the section that PR 1 writes for `FieldType`, and the new comment of `Field::target` ([plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1404-L1407)). `writing-a-plugin.md` does not change, because its plugin returns no cell. [graphql-reference.md](../../../docs-website/docs/plugins/graphql-reference.md#L46) gets `Cell<…>` in the types at the lines 46, 82, 94, 308 and 332, and [graphql.md](../../../docs-website/docs/plugins/graphql.md#L130) at line 130. [pagination.md](../../../docs-website/docs/pagination.md#L49) gets it in the declarations at the lines 49 and 295. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L39) gets it in the type at line 39. [fields.md](../../../docs-website/docs/fields.md#L140-L146) gets one sentence that `Cell<T>` after `to` says where the function returns a cell.

## Tests and demo

- `demos/presidents` declares `Cell` in thirteen fields, and `demos/pets` gets it through the GraphQL plugin for every field except a list of objects. Both demos compile, typecheck and run their tests with generated files that did not change.
- The test of `signature` in the GraphQL plugin and the test `a_type_prints_as_written` show the new types (items 2 and 11).
- One new case `cell-mistakes` under `crates/isograph_cli/tests/fixtures/compile` shows the three errors: `field Root.hear(voice: Cell<String>)`, `to Cell<Pet, Pet>` and a `match` on a payload of the type `Cell<Number>`. [README.md](../../../crates/isograph_cli/tests/fixtures/README.md) says what a case has.

## Checks

An agent runs `cargo` through `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
cargo run --locked --bin build_json_schema && ./scripts/check-git-status.sh
cargo udeps --locked --workspace --all-targets
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
pnpm --filter presidents-demo iso compile && pnpm --filter pets-demo iso compile && ./scripts/check-git-status.sh
./scripts/regenerate-demo-graphs.sh && ./scripts/check-git-status.sh
./scripts/check-file-names.sh
pnpm run format-prettier && ./scripts/check-git-status.sh
pnpm run lint --deny-warnings
pnpm compile-libs
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
```

## Depends on

- The `=>` of a field declaration (PR #2510). It is on `i2`, as commit 87dc9be5c8.
- PR 1, `_` is the opaque type ([opaque-type-underscore.md](./opaque-type-underscore.md)). It is not built and not on `i2`. This PR needs it with `FieldType` next to `IsoType`, as [declared-type-of-a-field.md](./declared-type-of-a-field.md#how-the-compiler-holds-the-type-after-to) shows it.

## Approval

The owner approves this PR, after a subagent that did not write it has reviewed it. It adds a type that an author can write after `to`, and a variant to the API for plugins, and `AGENTS.md` says that the iso syntax and the APIs for authors do not grow without the owner's approval.

## Decisions needed before the build

The first item is decided, and this doc is not yet rewritten for it. The second blocks the build.

- The owner decided what a selection does at the `Cell` layers at the outside of the field's type. The braces of a selection go through them to the named type, as the `ConstructedField` of such a function does today. A `match` on a field whose `Cell` stays is an error until a block removes the `Cell`, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has the rules for blocks. This doc is still written with a `match` that goes through, so these parts change: `inside_cells` holds for braces only, every `match` on such a field is the error of item 7, and the declarations of the GraphQL plugin and of the demos (items 11 to 14) land only once `Cell*` works, with `Cell*` in front of each reader that has such a `match`.
- What happens to a parameter whose type has a `Cell` after the type arguments of the record are put in? [declared-type-of-a-field.md](./declared-type-of-a-field.md#not-decided) has the options, and PR 1 decides it for `_`. With the error, this PR adds the `Cell` to the function from a `FieldType` to an `Option<IsoType>` and to the message at [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L547-L551). With no check, it adds nothing.

These do not block, and the doc builds the option that is stated.

- A project can declare an entity or a type parameter with the name `Cell`. Item 4 resolves a type parameter first and then the layer, and adds no check. An entity `Cell` of a project then cannot be written after `to`, and the reference index lists each `Cell` after `to` as a reference to it ([reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91)). If the name is reserved instead, the PR adds one message next to the one for a type parameter with the name of a type ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L178-L192)).
- Hover and completion for `Cell`. The doc builds neither, so hover on `Cell` shows nothing ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L113-L118)), and completion after `to` does not offer it ([completion.rs](../../../crates/isograph_lsp/src/completion.rs#L413-L440)). Each is one more item with a text that the owner writes.
- TypeScript does not check in this PR that a function returns a cell where `Cell` is written. The function returns `ConstructedField<R>`, and `R` is the same with and without a `Cell` at the outside. The doc builds no check. The PR that lets a function return the cell itself changes this type.
- The message "`Cell<Number>` is a cell" has the form of "`Pet` is a struct". Its text is a proposal.
- The PR for `_` fixes the name of the enum that this doc writes as `FieldType`, and of its variants. `CELL`, `Cell`, `inside_cells` and `NonEnumType::Cell` are proposals of this doc.
