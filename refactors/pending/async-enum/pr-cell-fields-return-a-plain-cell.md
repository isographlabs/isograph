# The function of a field whose type starts with `Cell` returns the cell and nothing else

not behavior-preserving

This PR is not built. It starts from `i2`, where the function returns a constructed field around the cell ([pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md)) and the plan has a step of its own for each `Cell` that braces go into ([pr-member-braces-select-from-the-value-in-a-cell.md](../../past/async-enum/pr-member-braces-select-from-the-value-in-a-cell.md)). The signatures, the `satisfies` and the steps of this file were type checked in a throwaway file, and nothing else has run. The section ["Decisions needed before the build"](#decisions-needed-before-the-build) has two questions.

```ts
// demos/presidents/src/data-layer/fields.ts
// field President.funFact(cache: ResponseCache @global) to Cell<Async<Result<String>>> @disposable
// loaded(wrapper) is a ReadonlyCell<Async<Result<string>>>.
// before
return [applyDirectly(loaded(wrapper)), cancel];
// after
return [loaded(wrapper), cancel];

// demos/presidents/src/__isograph/iso.ts
// The overload of `field President.funFact` demands a function that returns a Type0__Result.
// before
type Type0__Result = ItemCleanupPair<
  ConstructedField<ReadonlyCell<Async<Result<string>>>>
>;
// after
type Type0__Result = ItemCleanupPair<ReadonlyCell<Async<Result<string>>>>;
```

Each reader gets the type and the value that it gets on `i2`.

## What

### The functions of the runtime

```ts
// libs/isograph-runtime/src/executionPlan.ts, exported from index.ts

/** The selections below the field are constructed on what `field` returns. */
export function constructOnValue<TInput, R>(
  field: (input: TInput) => R,
): (input: TInput) => ConstructedField<R>;

/** The same for a field with `@disposable`. */
export function constructOnValueDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<R>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>>;
```

- `constructOnValue(field)` returns `(input) => applyDirectly(field(input))`. `constructOnValueDisposable(field)` does the same with the value of the pair and keeps the cleanup of the pair.
- The step of each field with a function whose type starts with `Cell` has the new call around the function, once, whatever is inside the outermost `Cell` and whether the selection has braces. The steps with `constructOnCellValue` do not change.

  ```ts
  // to Cell<Async<Result<String>>> @disposable
  field: constructOnValueDisposable(President__funFact__resolver)
  // to Cell<Async<Result<Option<Pet>>>>, a field of a plugin
  field: constructOnValue(Root__pet__resolver satisfies (input: never) => ReadonlyCell<unknown>)
  // in its nested plan, before and after
  field: constructOnCellValue
  ```

### The generated TypeScript

Each change is for a field with a function of an author or of a plugin whose declared type starts with `Cell`. A field with `to Option<Cell<Number>>` keeps `ConstructedField<Option<ReadonlyCell<number>>>` in its overload, keeps its `output_type.ts` and gets no `constructOnValue` in the plan.

- In `iso.ts`, the overload demands a function that returns the declared type, with no `ConstructedField<…>` around it. `field_overload` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs)) leaves out `constructed_field(…)` for such a target, in the branch of a target with a `_` too. The condition `never extends T ? … : never` stays around the type, as in `=> never extends T ? ReadonlyCell<Pet> : never`.
- A field of a plugin has no overload. The `satisfies` that `function_that_returns` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs)) writes around its function demands the cell, or the pair of the cell and a cleanup.
- In `output_type.ts`, the reader does not ask for the return type of `readerSelectionSet`, and the file has no `…__constructed_field` and no import of the function, except for a target with a `_`.
- A `_` is inferred from what the function returns. The function of `field President.Biography to Cell<Async<Result<_>>>` returns `loaded(wrapPromise(panel))`.
  - `President__Biography__opaque` on `i2` is `Parameters<Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]>[0] extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - After this PR it is `ReturnType<typeof resolver> extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - The overload compares the function with `(input: President__Biography__param) => ReadonlyCell<Async<Result<any>>>`.
- `RuntimeFunctionName` ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs)) gets the variants `ConstructOnValue` and `ConstructOnValueDisposable`. Whether a type starts with `Cell` is the first layer that the memo `field_outside_layers` returns.

### An example from start to end

1. `President.funFact` declares `to Cell<Async<Result<String>>>` and `@disposable`, and its function returns `[cell, cancel]`.
2. `iso` demands an `ItemCleanupPair<ReadonlyCell<Async<Result<string>>>>`, so TypeScript reports a function that returns `[applyDirectly(cell), cancel]`.
3. The step of `funFact` has `field: constructOnValueDisposable(President__funFact__resolver)`. The executor gets `[applyDirectly(cell), cancel]` from it, which is what it gets on `i2`.
4. `RevealFunFact` selects `funFact` without braces. Its `param_type.ts` gives it a `ReadonlyCell<Async<Result<string>>>`, which it reads with `useCell`, as before.

## Why

The function of a field that declares `Cell` returns a `Cell`, and TypeScript asserts it. On `i2`, the function returns a `ConstructedField` around the cell.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) and [index.ts](../../../libs/isograph-runtime/src/index.ts) get the two functions, and the generator changes as above.
2. The fourteen functions of `demos/presidents` that return `applyDirectly(cell)` return the cell. Thirteen are in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `isFavorite`, `funFact`, `birthplace`, `facts`, `fetchPresidentWithId`, `fetchPresident`, `fetchTermWithId`, `fetchTerm`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor`. The fourteenth is `Biography` in [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx). `yearsInOffice`, `asString` and `uppercase` declare no `Cell` and keep `applyDirectly`.
3. `readField` ([readField.ts](../../../crates/graphql_plugin/src/readField.ts)) depends on the first question below. `readLinks` declares the type of one record and does not change. [pr-graphql-list-fields-declare-their-list.md](./pr-graphql-list-fields-declare-their-list.md) removes it.
4. The comment of `TypeScriptArtifact` ([lib.rs](../../../crates/typescript_artifacts/src/lib.rs)) and [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) say that the function of a field whose target starts with `Cell` returns the cell, and that TypeScript reports a function that returns no constructed field only for another target.
5. [fields.md](../../../docs-website/docs/fields.md), [isograph-rules.md](../../../docs-website/docs/isograph-rules.md), [local-updates.md](../../../docs-website/docs/local-updates.md), [pagination.md](../../../docs-website/docs/pagination.md) and [unwrapping.md](../../../docs-website/docs/unwrapping.md) show the cell in place of `applyDirectly(…)` around it, and say that the function returns the cell.
6. The compile commands write `iso.ts` of `demos/presidents`, the `output_type.ts` of each such field and each plan with a step of such a field, and `./scripts/regenerate-lsp-fixtures.sh` writes the expected files of the compile cases.

## Tests

- In `libs/isograph-runtime/test/executionPlan.test.ts`, the tests of the value of a cell have `constructOnValue(() => cell)` and `constructOnValueDisposable(() => [name, cleanup])` as the field of the step. `demos/presidents/test/favorites.test.ts` reads the cell of the pair that `presidents(…)` returns.
- `a_cell_at_the_outside_of_a_target_is_in_the_constructed_field` in `generate_artifacts.rs` gets a name that fits and expects `=> never extends T ? ReadonlyCell<Pet> : never` in the overload and `field: constructOnValue(Root__favoritePet__resolver)` in the plan.
- Both demos compile, type check and run their tests. `demos/presidents` shows the change with the fourteen functions and with the `_` of `Biography`.

## Decisions needed before the build

### The owner decides

1. What does `readField` of the GraphQL plugin return? The decision is that it returns the plain cell, `mapCell(cellOf(…), …)`. `cellOf` returns the cell together with a cleanup that ends its subscriptions to the store, and `readField` runs this cleanup in `mergedSelectionSet`. The fields of the plugin have no `@disposable`, so a function that returns only the cell has no place for the cleanup.
2. What is the reader in `output_type.ts`? The decision is that it returns `TRead` with one `ReadonlyCell<…>` around it for each `Cell` at the outside of the type. On `i2`, the `TRead` that `param_type.ts` passes has these cells already, so the reader would be `President__funFact__read<TRead>(): TRead`, which returns its type argument.

### Built as written

- The function of a field whose type starts with `Cell` returns the value itself, and the function of every other field with `to` still returns a `ConstructedField`, such as `applyDirectly(record)`. `promisedRecord` and `promisedRecords` in [external-data-sources.md](../../../docs-website/docs/external-data-sources.md) build one, because their fields declare the type of one record and the records arrive in a `PromiseWrapper`.
- `output_type.ts` of such a field does not read the function any more. TypeScript then reports a function of a plugin that returns no cell only if a `fn` reaches the field, where the plan passes the function on. On `i2`, `…__constructed_field` reports a function that returns no `ConstructedField` also for a selected field that no `fn` reaches.
