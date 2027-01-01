# `Cell<T>` is a built-in type with a TypeScript type

not behavior-preserving

## What

This PR declares the entity `Cell<T>` in `built_ins.iso`, next to `Array<T>`, and gives it the TypeScript type `ReadonlyCell<T>` of `@isograph/runtime`. `Cell` is an entity like every other one, so it can be written wherever a type can: after `to`, in the type of a parameter, of a member and of a payload, and as a type argument. No enum of the compiler gets a variant for it. Where the compiler has to know that a layer is a cell, it compares the name of the entity with `CELL`, as it does with `ARRAY` for a list. No field of a plugin or of a demo declares a `Cell` in this PR, and nothing changes in a plan or at run time. Nothing in this doc is built, and nothing has run. The line numbers are those of commit 9cda7d7d11 on `i2`.

```iso
entity Cell<T> @readonly @provided @description(
  "A cell. It holds a value of type `T`, and it can hold another value later."
)
```

```rust
// crates/iso_types/src/built_in.rs
pub static CELL: LazyLock<EntityName> =
    LazyLock::new(|| OpaqueBuiltIn::Cell.into_str().intern().to());

pub enum OpaqueBuiltIn {
    Array,
    Boolean,
    Cell,
    Number,
    Root,
    String,
    Unit,
}

// crates/iso_types/src/iso_type.rs
impl IsoType {
    pub fn inside_cells(&self) -> &IsoType;
}

// crates/typescript_artifacts/src/native_type.rs
pub(crate) enum NativeType {
    String,
    Number,
    Boolean,
    Array,
    Cell,
    Null,
}

// crates/isograph_compiler/src/validation/expected_enum.rs
pub(crate) enum NonEnumType {
    #[strum(to_string = "`{0}` is a cell")]
    Cell(EntityType),
    // The other variants stay.
}
```

`inside_cells` returns the type inside the `Cell` layers at the outside of a type, so it returns `Option<Cell<Pet>>` for `Cell<Cell<Option<Cell<Pet>>>>`.

One declaration from start to end:

```ts
export const favoritePet = iso(`
  field Root.favoritePet to Cell<Pet>
`)(…);

export const HomePage = iso(`
  field Root.HomePage => {
    favoritePet {
      name
    }
  }
`)(…);
```

1. The parser returns a `TypeAnnotation` with the name `Cell` and one type argument. It does this today.
2. `resolve_type_with` finds the entity `Cell` of `built_ins.iso` and checks the number of its type arguments. It returns `IsoType::Entity` with the name `Cell` and the argument `Pet`, as it returns one with the name `Array` for `Array<Pet>`.
3. `field_type` returns it to hover, to the graph and to the messages, which print `Cell<Pet>`.
4. For the selection `favoritePet { name }`, `selected_target` returns `Cell<Pet>`. `favoritePet` has a function of an author, so the braces are on `inside_cells()` of it, which is `Pet`, and `name` is the field `Pet.name`.
5. `typescript_artifacts` writes `ConstructedField<Pet>` as the type that the function of `favoritePet` returns, from `inside_cells()`. This is the text for `to Pet`. TypeScript computes the type of the reader from the function.

What follows from the declaration:

- A `Cell` at another position, as in `to Option<Cell<Number>>` or in the parameter `voice: Cell<String>`, is written as `ReadonlyCell<number>` and `ReadonlyCell<string>` in TypeScript.
- A `match` on a field whose outermost layer is a `Cell` is an error, because a cell has no variants. With `field Root.pet to Cell<Async<Result<Option<Pet>>>>`, `match pet { … }` gets "`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is a cell, so it has no variants to match. `Cell*` in front of the selection set removes the cell." Without this PR's variant, the message would say "is an opaque entity".
- `to Cell<Pet, Pet>` is the error "Wrong number of type arguments: `Cell` takes 1, and this type passes 2.", from the declaration.
- No value that iso can write is a cell. `Cell { … }` as a value gets today's message for an opaque entity ([lib.rs](../../../crates/iso_value_check/src/lib.rs#L575-L581)), so an argument for a parameter of the type `Cell<String>` is a variable of that type.
- An entity `Cell` of a project or of a plugin is a second definition of a built-in name, and gets today's error "Entity `Cell` is defined more than once." ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L550-L562)). A type parameter `Cell` gets today's error "The type parameter `Cell` has the name of a type, so the name would refer to two types." ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L178-L192)).
- Hover on `Cell` shows `entity **Cell**` and the description ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L113-L118)). Go to definition leads to `built_ins.iso`, the reference index lists each `Cell` in a type ([reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91)), and completion of a type offers `Cell` ([completion.rs](../../../crates/isograph_lsp/src/completion.rs#L413-L440)). No code changes for these.

## Why

A block can remove a cell only where the declared type says that a cell stands, and the executor never inspects a value to find one. This PR gives the types that fact before any block reads it. `Cell` is a declared entity, so its hover, its definition, its use in every type and the check of its type arguments come from the code for every entity.

## Changes

1. [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L12-L14): add the declaration of `Cell<T>` above, between `Boolean` and `Never`. The test `the_entities_that_the_compiler_names_are_declared` gets `assert_eq!(parameter_count(*CELL), 1.wrap_some());` ([built_ins_file.rs](../../../crates/isograph_compiler/src/built_ins_file.rs#L110)).
2. [built_in.rs](../../../crates/iso_types/src/built_in.rs#L9-L32): add `OpaqueBuiltIn::Cell` and `CELL` in the form of `ARRAY`, and export `CELL` from `lib.rs` next to `ARRAY`. With the variant, `provided_error` accepts `@provided` on the declaration ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L542-L543)).
3. [native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L5-L24): add `NativeType::Cell`, and return it from `native_type` for `OpaqueBuiltIn::Cell`. The types artifact then writes no alias for `Cell`, as for `Array` ([types_artifact.rs](../../../crates/typescript_artifacts/src/types_artifact.rs#L31)). In [iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs#L27-L41), `typescript_entity_type` takes the name from `imports.runtime_type_identifier(RuntimeTypeName::ReadonlyCell)` for it, where it takes `ReadonlyArray` for `Array`, and the type arguments follow as for every entity. `wrapper_form` puts it into the arm of `Array` ([iso_type_alias.rs](../../../crates/typescript_artifacts/src/iso_type_alias.rs#L60-L67)).
4. [iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L100-L106): add `inside_cells`, which goes into the one argument of an entity while its name is `*CELL`.
5. Three places pass the type of a field to the body of its selection: [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L797), [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1099-L1111) and [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L286-L295). For a field with a function of an author or of a plugin, which is `SelectableFunction::Attached` or `Plugin`, each passes `inside_cells()` of the type if the selection has braces with selections or no braces, and the type as it is if the selection has a `match`. For a member of a struct, each passes the type as it is. `selected_target` does not change ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L266-L273)). The braces of an arm stay on the payload as it is.
6. [resolve_selection.rs](../../../crates/isograph_compiler/src/resolve_selection.rs#L64-L69): `enum_type` gets the arm `EntityKeyword::Entity if name == *CELL => NonEnumType::Cell`, next to the arm for `*ARRAY`. [expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L31-L43) gets the variant, `found_text` prints it with the arm of `List` ([expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L62-L64)), and `expected_enum_message` adds the sentence "`Cell*` in front of the selection set removes the cell." for it ([expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L6-L15)).
7. [iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L192-L214): `field_overload` passes `target.inside_cells()` to `iso_type`. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L219-L224) does not change, because `WholeRecord` holds the type that item 5 passes.
8. Generated files and fixtures. `pnpm --filter presidents-demo iso compile` and `pnpm --filter pets-demo iso compile` write the `built_ins.iso` of each demo under `src/__isograph/sources`, and no other file under `__isograph` changes. `./scripts/regenerate-lsp-fixtures.sh` writes the expected files under `crates/isograph_cli/tests/fixtures`: each `entities.expected` gets the line of `Cell`, and each position in `built_ins.iso` below the new declaration moves down.
9. Docs under `docs-website/docs`. `Cell<T>` joins the built-in types in [fields.md](../../../docs-website/docs/fields.md#L47), in [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L34) and in [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L36) at the lines 36, 228 and 469. [fields.md](../../../docs-website/docs/fields.md#L140-L146) gets one sentence that `Cell<T>` in the type after `to` says where the function returns a cell. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1242-L1247) says that `*CELL` is an `EntityName` like `*ARRAY`.

## Tests and demo

- No demo declares a `Cell` in this PR, because a `match` on such a field is an error until `Cell*` stands in front of its reader. The GraphQL plugin and the presidents demo get their declarations in the PR of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md). Both demos compile, typecheck and run their tests, and only their `built_ins.iso` changes.
- The test of item 1 shows the declaration.
- The case `match-errors` under `crates/isograph_cli/tests/fixtures/lsp` gets a field with `to Cell<String>` and a `match` on it, next to its `match` on a list and on an opaque entity. [README.md](../../../crates/isograph_cli/tests/fixtures/README.md) says what a case has.
- One new test in [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs) compiles the example above and `field Kennel.weight to Option<Cell<Number>>`. It asserts that the braces of `favoritePet { name }` are valid, that the function of `favoritePet` returns a `ConstructedField<Pet>`, and that the type of `weight` has `ReadonlyCell<number>` with its import from `@isograph/runtime`.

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

No PR that is not on `i2`. [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) and this PR do not depend on each other. If the PR of [opaque-type-underscore.md](./opaque-type-underscore.md) is on `i2` first, the type of a field is a `FieldType`, and `inside_cells` and the arm of item 6 are written for its variant `Entity` in the same way.

## Approval

The owner approves this PR, after a subagent that did not write it has reviewed it. It adds a built-in type that an author can write, and `AGENTS.md` says that the iso syntax and the APIs for authors do not grow without the owner's approval.

## Decisions needed before the build

The owner decides:

- What are the braces of a member of a struct on, and what does the reader get for the member without braces, if the type of the member has a `Cell` at the outside, as `favorite` in `struct Kennel { favorite: Cell<Pet> }`? The docs state the braces that go through a `Cell` only for the type after `to`, where `Cell` could be written until now. This blocks change 5.
  - The braces are on the type as it is, and the reader gets a `ReadonlyCell<Pet>` for `favorite` without braces. `favorite { name }` is then today's error for a field that `Cell<Pet>` does not have. This file is written with this option, because the value of the member is the cell, and no function stands between the executor and the cell.
  - The braces go through the cell, as at a field with a function. Then the executor runs the nested plan on the value that a cell holds, which [data-as-one-cell.md](./data-as-one-cell.md#not-decided) leaves open, and the member needs a function of its own, as a list member has `SelectListMember`.

Built as written:

- The label is `not behavior-preserving`, because the generated `built_ins.iso` of every project changes, and a project or a plugin that declares an entity or a type parameter `Cell` gets an error.
- The description of `Cell` in `built_ins.iso` and the sentence about `Cell*` in the message are texts of this doc. `built_ins.iso` writes each description with `@description`, so `Cell` has this form too.
- The message at a `match` points to `Cell*`, and `Cell*` removes a cell only from the PR of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) on.
- A field can be declared on `Cell<T>`, as on every entity. The braces of a field with a function go through the `Cell` layers at its outside, so such a field is selected only in the braces of a member of a struct and of an arm whose type is a cell.
- TypeScript does not check that a function returns a cell where the type after `to` has a `Cell` at the outside. The function returns `ConstructedField<R>`, and `R` is the same with and without that `Cell`. [data-as-one-cell.md](./data-as-one-cell.md#not-decided) has the open question about a function that returns the cell itself.
- `CELL`, `inside_cells`, `NativeType::Cell` and `NonEnumType::Cell` are names of this doc.
