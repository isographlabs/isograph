# The type after `to` of every field whose value changes over time starts with `Cell`, and no function changes

not behavior-preserving

```ts
// demos/presidents/src/data-layer/fields.ts
// before
iso(
  `field President.birthplace(cache: ResponseCache @global) to Async<Result<String>> @disposable`,
);
// after
iso(
  `field President.birthplace(cache: ResponseCache @global) to Cell<Async<Result<String>>> @disposable`,
);
```

The function of `birthplace` returned a cell before this PR, and no type said so. The same change applies to eleven other fields of `demos/presidents` and to every field of the GraphQL plugin except a list of objects, such as `Root.pet`, whose type was `Async<Result<Option<Pet>>>` and is `Cell<Async<Result<Option<Pet>>>>`. Each function returns what it returned before, and TypeScript does not check yet that it returns a cell. That change to TypeScript is the next PR, [pr-field-functions-return-a-cell.md](../../pending/async-enum/pr-field-functions-return-a-cell.md), so this PR is the first of two steps.

The PR is built as PR 2521 (commit 1f8415054d), and it is not on `i2` yet.

## What

### What changes for an author

- Hover, the graph of the demo and each message show the type with its `Cell`, as in ``Field `Cell<Async<Result<Option<Pet>>>>.name` is not defined.``
- Braces and a `match` on a field with a function go through each `Cell` at the outside of its declared type, with and without `Cell*` in front of the selection set. `=> { match pet(id) { Pending => {} Ready => {} } }` and `=> Cell* { match pet(id) { Pending => {} Ready => {} } }` are both valid and give the same reader. [pr-braces-inside-a-cell-need-cell-in-front.md](../../pending/async-enum/pr-braces-inside-a-cell-need-cell-in-front.md) makes the first one an error.
- A member of a struct with a `Cell` keeps its type, because its cell is a part of the value. Braces on it are on the `Cell`.
- `iso` demands a `ConstructedField<R>` from the function of a field, where `R` is the type inside those `Cell` layers. For `to Cell<Async<Result<String>>>` that is `ConstructedField<Async<Result<string>>>`, so `latestRecord(…)` and `readField(…)` type check as before. The type of a `_` is inferred from the same type.
- `President.funFact`, which declared its `Cell` since [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md) and returned `applyDirectly(loaded(wrapper))`, returns `latestRecord(loaded(wrapper))` again.
- A field of the GraphQL plugin with a list of objects, such as `Root.pets`, keeps the type `Pet` of one item.
- No type in front of a selection set acts before [pr-blocks-in-types-and-plans.md](../../pending/async-enum/pr-blocks-in-types-and-plans.md), so a reader with `Cell*` gets what it got before, and each component keeps every `useCell`.

### The types and signatures

```rust
// crates/iso_types/src/built_in.rs
pub static CELL: LazyLock<EntityName>;

// crates/iso_types/src/iso_type.rs
impl FieldType {
    /// The type inside the `Cell` layers at the outside, such as
    /// `Option<Cell<Pet>>` for `Cell<Cell<Option<Cell<Pet>>>>`.
    pub fn inside_cells(&self) -> &Self;
}
```

- `field_target` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs)) returns `inside_cells()` of the declared type for a field with a function of an author or of a plugin, which are `SelectableFunction::Attached` and `SelectableFunction::Plugin`. For a member of a struct, it returns the type as it is.
- No reader of `field_target` changes. `selected_target` reads it for braces and a `match`, [iso.rs](../../../crates/typescript_artifacts/src/iso.rs) reads it for the overload of `iso`, and [output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs) reads it for the inferred type of a `_`. So all three use the type inside the cells.
- `async_result_type` of the GraphQL plugin ([lib.rs](../../../crates/graphql_plugin/src/lib.rs)) puts the entity `Cell` around the `Async<Result<…>>` that it returns.

### An example from start to end

`PetPage` of `demos/pets` has `=> Cell* { match pet(id) { Pending => {} Ready => match { … } } }`, and its literal does not change.

1. The GraphQL plugin returns the field `Root.pet` with the target `Cell<Async<Result<Option<Pet>>>>`. Hover and error messages show this type.
2. `field_target` returns `Async<Result<Option<Pet>>>` for `Root.pet`, so the `match` has the variants `Pending` and `Ready`.
3. The generated files of `demos/pets` do not change. At run time, the function of `Root.pet` returns what it returned before, and `pet` in `data` is a cell.

## Why

`Cell*` in front of a selection set will remove a cell. The compiler can only do this if the type of the field says that there is a cell.

## Changes

1. `CELL`, `inside_cells` and the arm of `field_target`, as above. The `///` comment of `Field.target` in [plugin.rs](../../../crates/isograph_compiler/src/plugin.rs) says that a selection selects from the value in the cell.
2. `async_result_type` of the GraphQL plugin, with the two types in its test.
3. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `Cell<…>` goes around the type of `birthplace`, `facts`, `PresidentId.fetch`, `PresidentRef.fetch`, `TermId.fetch`, `TermRef.fetch`, `Root.presidents`, `Root.presidentsConnection`, `Root.term`, `Root.neighbor` and `Term.predecessor`, and `funFact` returns `latestRecord(loaded(wrapper))`. `President.Biography` gets `to Cell<Async<Result<_>>>` ([BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx)).
4. Generated files of `demos/presidents`: `iso.ts`, the `param_type.ts` of `RevealFunFact`, and the two graphs. No reader of a demo changes. No generated file of `demos/pets` changes. The first line of `compile.expected` of the compile case `graphql-type-with-the-name-of-a-built-in` shows the type with `Cell`.
5. Docs under `docs-website/docs`: `mental-model.md`, `fields.md`, `isograph-rules.md`, `pagination.md`, `graphql-reference.md`, `graphql.md`, `plugin-api.md` and `presidents-demo.md` show the types with `Cell`.

## Tests and demo

- `a_cell_at_the_outside_of_a_target_is_not_in_the_constructed_field` in `generate_artifacts.rs` asserts `ConstructedField<never extends T ? Pet : never>` for `to Cell<Pet>` with braces on it, and `ConstructedField<Option<ReadonlyCell<number>>>` for `to Option<Cell<Number>>`.
- The test of the built-in entities asserts that `Cell` has one type parameter.
- The test of `signature` of the GraphQL plugin asserts `Cell<Async<Result<Option<Pet>>>>` and `Cell<Async<Result<String>>>`.

Both demos compile, type check and run their tests with this PR.

## Depends on

- [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md), for the entity `Cell` and its TypeScript type, which is on `i2`.
- It needs no code of [pr-entry-validation.md](./pr-entry-validation.md). With both PRs, an entry before a field of the GraphQL plugin needs `Cell*` before the type of the entry, which each reader of the demos has.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes the declared type of every field of the GraphQL plugin, which is what a plugin returns through the API for plugins.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner. The owner decided that the function of a field that declares `Cell` returns the cell, and [pr-field-functions-return-a-cell.md](../../pending/async-enum/pr-field-functions-return-a-cell.md) builds that.

### Built as written

- The fields declare `Cell` in this PR, and `Cell*` acts in [pr-blocks-in-types-and-plans.md](../../pending/async-enum/pr-blocks-in-types-and-plans.md). Between the two, the compiler resolves braces and a `match` on the type without its `Cell` layers, and at run time the cell is still at the field. The other option is one PR that declares the cells and makes `Cell*` act.
- A `match` and braces on such a field are valid without `Cell*` after this PR. The error comes with [pr-braces-inside-a-cell-need-cell-in-front.md](../../pending/async-enum/pr-braces-inside-a-cell-need-cell-in-front.md).
