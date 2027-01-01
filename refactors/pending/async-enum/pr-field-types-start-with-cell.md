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

The function of `birthplace` returned a cell before this PR, and no type said so. The same change applies to eleven other fields of `demos/presidents` and to every field of the GraphQL plugin except a list of objects, such as `Root.pet`, whose type was `Async<Result<Option<Pet>>>` and is `Cell<Async<Result<Option<Pet>>>>`. Each function returns what it returned before, and TypeScript does not check yet that it returns a cell. That change to TypeScript is the next PR, [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md), so this PR is the first of two steps.

The PR is built as the commit "The fields of the GraphQL plugin and of the presidents demo declare `Cell`" (9f0e9e59f6 in the worktree `fields-declare-cell`), and it is not on `i2` yet.

## What

### What changes for an author

- Hover, the graph of the demo and each message show the type with its `Cell`, as in ``Field `Cell<Async<Result<Option<Pet>>>>.name` is not defined.``
- Braces and a `match` on a field with a function go through each `Cell` at the outside of its declared type, with and without `Cell*` in front of the selection set. `=> { match pet(id) { Pending => {} Ready => {} } }` and `=> Cell* { match pet(id) { Pending => {} Ready => {} } }` are both valid and give the same reader. [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md) makes the first one an error.
- A member of a struct with a `Cell` keeps its type, because its cell is a part of the value. Braces on it are on the `Cell`.
- `iso` demands a `ConstructedField<R>` from the function of a field, where `R` is the type inside those `Cell` layers. For `to Cell<Async<Result<String>>>` that is `ConstructedField<Async<Result<string>>>`, so `latestRecord(…)` and `readField(…)` type check as before. The type of a `_` is inferred from the same type.
- `President.funFact`, which declared its `Cell` since [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md) and returned `applyDirectly(loaded(wrapper))`, returns `latestRecord(loaded(wrapper))` again.
- A field of the GraphQL plugin with a list of objects, such as `Root.pets`, keeps the type `Pet` of one item.
- No type in front of a selection set acts before [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), so a reader with `Cell*` gets what it got before, and each component keeps every `useCell`.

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

- `selected_target` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs)) keeps its signature. For a field with a function of an author or of a plugin, it returns `inside_cells()` of the declared type, before the type arguments of the record are put in. For a member of a struct and a field of the compiler, it returns the type as it is.
- `field_overload` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs)) matches on `inside_cells()` of the target, and `inferred_type` ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs)) passes `inside_cells()` of the type.
- `async_result_type` of the GraphQL plugin ([lib.rs](../../../crates/graphql_plugin/src/lib.rs)) puts the entity `Cell` around the `Async<Result<…>>` that it returns.

### An example from start to end

`PetPage` of `demos/pets` has `=> Cell* { match pet(id) { Pending => {} Ready => match { … } } }`, and its literal does not change.

1. The GraphQL plugin returns the field `Root.pet` with the target `Cell<Async<Result<Option<Pet>>>>`. Hover and error messages show this type.
2. `selected_target` returns `Async<Result<Option<Pet>>>` for the selection, so the `match` has the variants `Pending` and `Ready`.
3. The generated files of `demos/pets` do not change. At run time, the function of `Root.pet` returns what it returned before, and `pet` in `data` is a cell.

## Why

`Cell*` in front of a selection set will remove a cell. The compiler can only do this if the type of the field says that there is a cell.

## Changes

1. `CELL`, `inside_cells`, `selected_target`, `field_overload` and `inferred_type`, as above. The `///` comment of `Field.target` in [plugin.rs](../../../crates/isograph_compiler/src/plugin.rs) says that a selection selects from the value in the cell.
2. `async_result_type` of the GraphQL plugin, with the two types in its test.
3. [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `Cell<…>` goes around the type of `birthplace`, `facts`, `PresidentId.fetch`, `PresidentRef.fetch`, `TermId.fetch`, `TermRef.fetch`, `Root.presidents`, `Root.presidentsConnection`, `Root.term`, `Root.neighbor` and `Term.predecessor`, and `funFact` returns `latestRecord(loaded(wrapper))`. `President.Biography` gets `to Cell<Async<Result<_>>>` ([BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx)).
4. [TimelinePage.tsx](../../../demos/presidents/src/application/pages/TimelinePage.tsx): the nested `fn` `loadMoreTerms` gets `Cell*`. A block needs braces, so a call returns an object with the cell, and `loadPage` reads the key.

   ```tsx
   // loadMoreTerms: fn(after: Option<Cursor>) => Cell* {
   //   match presidentsConnection(pageSize, after) { … }
   // }
   const [page, cleanup] = loadMoreTerms(after);
   return [page.presidentsConnection, cleanup] as const;
   ```

   Every other reader of both demos with a `match` on such a field has `Cell*` since commits on `i2` that are no part of this PR.

5. Generated files of `demos/presidents`: `iso.ts`, the `param_type.ts` of `RevealFunFact` and of `TimelinePage`, the plan of `loadMoreTerms`, and the two graphs. No generated file of `demos/pets` changes. The first line of `compile.expected` of the compile case `graphql-type-with-the-name-of-a-built-in` shows the type with `Cell`.
6. Docs under `docs-website/docs`: `mental-model.md`, `fields.md`, `isograph-rules.md`, `pagination.md`, `graphql-reference.md`, `graphql.md`, `plugin-api.md` and `presidents-demo.md` show the types with `Cell`.

## Tests and demo

- `a_cell_at_the_outside_of_a_target_is_not_in_the_constructed_field` in `generate_artifacts.rs` asserts `ConstructedField<never extends T ? Pet : never>` for `to Cell<Pet>` with braces on it, and `ConstructedField<Option<ReadonlyCell<number>>>` for `to Option<Cell<Number>>`.
- The test of the built-in entities asserts that `Cell` has one type parameter.
- The test of `signature` of the GraphQL plugin asserts `Cell<Async<Result<Option<Pet>>>>` and `Cell<Async<Result<String>>>`.
- [generatedPlan.test.ts](../../../demos/presidents/test/generatedPlan.test.ts) reads the key `presidentsConnection` of the object that `loadMoreTerms` returns.

Both demos compile, type check and run their tests with this PR.

## Depends on

- [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), for the entity `Cell` and its TypeScript type, and [opaque-type-underscore.md](../../past/async-enum/opaque-type-underscore.md), for `inferred_type`. Both are on `i2`.
- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) and [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), for `Cell*` after the `=>` of `loadMoreTerms`. Both are on `i2`.
- It needs no code of [pr-entry-validation.md](./pr-entry-validation.md). With both PRs, an entry before a field of the GraphQL plugin needs `Cell*` before the type of the entry, which each reader of the demos has.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes the declared type of every field of the GraphQL plugin, which is what a plugin returns through the API for plugins.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner. The owner decided that the function of a field that declares `Cell` returns the cell, and [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md) builds that.

### Built as written

- The fields declare `Cell` in this PR, and `Cell*` acts in [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md). Between the two, the compiler resolves braces and a `match` on the type without its `Cell` layers, first without a condition and after [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md) only for the layers that a type in front of a selection set removes, and at run time the cell is still at the field. The other option is one PR that declares the cells and makes `Cell*` act.
- A `match` and braces on such a field are valid without `Cell*` after this PR. The error comes with [pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md).
- `loadMoreTerms` selects its `match` without an alias, so the key of the object is `presidentsConnection`.
