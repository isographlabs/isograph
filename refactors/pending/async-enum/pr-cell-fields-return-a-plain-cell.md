# The function of a field whose type starts with `Cell` returns the cell itself, without `applyDirectly`

not behavior-preserving

This PR is not built. It starts from `i2`, which has PR 2524 ([pr-field-functions-return-a-cell.md](./pr-field-functions-return-a-cell.md)). The signatures and the overloads of this file were type checked in a throwaway file, and nothing else has run.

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

// demos/presidents/src/__isograph/entities/President/fields/funFact/output_type.ts
// before
export declare function President__funFact__read<TRead>(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<
  typeof constructedField.readerSelectionSet<unknown, ReadonlyCell<TRead>>
>;
// after, the whole file
import type { ReadonlyCell } from '@isograph/runtime';

export declare function President__funFact__read<TRead>(): ReadonlyCell<TRead>;
```

The file loses `President__funFact__constructed_field` and the import of the function. The plan keeps `field: constructOnCellValueDisposable(President__funFact__resolver)`, and each reader gets the type and the value that it gets on `i2`.

## What

### The functions of the runtime

```ts
// libs/isograph-runtime/src/executionPlan.ts, exported from index.ts

/**
 * `field` returns a cell. The selections below the field are constructed on
 * each value that the cell holds, and each reader gets a cell.
 */
export function constructOnCellValue<TInput, R>(
  field: (input: TInput) => ReadonlyCell<R>,
): (input: TInput) => ConstructedField<R>;
/** The same for a field with `@disposable`. */
export function constructOnCellValueDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<ReadonlyCell<R>>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>>;
/** `field` returns a `ConstructedField` whose record is a cell. */
export function constructOnInnerCellValue<TInput, R>(
  field: (input: TInput) => ConstructedField<ReadonlyCell<R>>,
): (input: TInput) => ConstructedField<R>;
/** The same for a field with `@disposable`. */
export function constructOnInnerCellValueDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<ConstructedField<ReadonlyCell<R>>>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>>;
```

- `constructOnCellValue(field)` returns `(input) => onCellValue(applyDirectly(field(input)))`, and `constructOnCellValueDisposable(field)` does the same with the cell of the pair and keeps the cleanup of the pair. `onCellValue` and `constructLatest` do not change, so the executor gets the `ConstructedField` that it gets on `i2`. With `cell` for what `field` returns, its `mergedSelectionSet` returns `constructLatest(cell, constructRecord)`, and its `readerSelectionSet` returns `mapCell(constructed, read)`.
- The other two functions are for each further `Cell` layer at the outside of a type, and they have the signatures and the code that `constructOnCellValue` and `constructOnCellValueDisposable` have on `i2`. A field with `to Cell<Cell<String>>` has `constructOnInnerCellValue(constructOnCellValue(…))` in the plan. The `constructOnCellValue(constructOnCellValue(…))` of `i2` is an error of TypeScript after this PR, because the inner call returns a function that returns a `ConstructedField`.

### The generated TypeScript

Each change is for a field with a function of an author or of a plugin whose declared type has one or more `Cell` layers at its outside. A field with `to Option<Cell<Number>>` keeps `ConstructedField<Option<ReadonlyCell<number>>>` in its overload and keeps its `output_type.ts`.

- In `iso.ts`, the overload demands a function that returns the declared type, with no `ConstructedField<…>` around it. `field_overload` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs)) leaves out `constructed_field(…)` for a target with `cells_at_outside() > 0`, in the branch of a target with a `_` too. The condition `never extends T ? … : never` stays around the type, as in `=> never extends T ? ReadonlyCell<Pet> : never`. A field of a plugin has no overload, and TypeScript checks its function where the plan passes it to `constructOnCellValue`.
- In `output_type.ts`, the reader has no parameter and returns `TRead` with one `ReadonlyCell<…>` around it for each layer, and the file has no `…__constructed_field`. `constructed_functions` ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs)) writes only the reader for `cells > 0`, and `output_type_module` asks for the type of the function only if the target has a `_`. The file of `Root.pet` of the GraphQL plugin is the file of `funFact` above with `Root__pet__read`. The `param_type.ts` of a reader keeps its text, such as `ReturnType<typeof President__funFact__read<Type0__Result>>`.
- A `_` is inferred from what the function returns, because `inferred_type` compares `returned` itself with the target. The function of `field President.Biography to Cell<Async<Result<_>>>` returns `loaded(wrapPromise(panel))`.
  - `President__Biography__opaque` on `i2` is `Parameters<Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]>[0] extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - After this PR it is `ReturnType<typeof resolver> extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - The overload compares the function with `(input: President__Biography__param) => ReadonlyCell<Async<Result<any>>>`.
- In the plan, `function_expression` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs)) writes `constructOnCellValue` or `constructOnCellValueDisposable` around the function, and one of the two other functions for each further layer. `RuntimeFunctionName` ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs)) gets the variants `ConstructOnInnerCellValue` and `ConstructOnInnerCellValueDisposable`.

### An example from start to end

1. `President.funFact` declares `to Cell<Async<Result<String>>>` and `@disposable`, and its function returns `[cell, cancel]`.
2. `iso` demands an `ItemCleanupPair<ReadonlyCell<Async<Result<string>>>>`, so TypeScript reports a function that returns `[applyDirectly(cell), cancel]`.
3. The step of `funFact` in the plan has `field: constructOnCellValueDisposable(President__funFact__resolver)`. At run time, the executor gets `[onCellValue(applyDirectly(cell)), cancel]` from it, constructs the selections below `funFact` on the pending value of `cell`, and constructs them again when `loaded` sets the cell.
4. `RevealFunFact` selects `funFact` without braces. Its `param_type.ts` gives it a `ReadonlyCell<Async<Result<string>>>`, which it reads with `useCell`, as before.

## Why

The owner decided that the function of a field that declares `Cell` returns a `Cell`, and that TypeScript asserts it. On `i2`, the function returns a `ConstructedField` around the cell, and `output_type.ts` asks TypeScript for the return type of `readerSelectionSet` although the generator knows that a reader gets a `ReadonlyCell`.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) and [index.ts](../../../libs/isograph-runtime/src/index.ts) get the four functions, and the generator changes as above.
2. `readField` ([readField.ts](../../../crates/graphql_plugin/src/readField.ts)) returns `mapCell(cellOf(type, field, input), (value) => mapAsyncResult(value, convert))`, without `applyDirectly` around it. `readLinks` does not change.
3. The thirteen functions of `demos/presidents` that return `applyDirectly(cell)` return the cell. Twelve are in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `funFact`, `birthplace`, `facts`, `fetchPresidentWithId`, `fetchPresident`, `fetchTermWithId`, `fetchTerm`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor`. The thirteenth is `Biography` in [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx). `yearsInOffice`, `asString` and `uppercase` declare no `Cell` and keep `applyDirectly`.
4. The comment of `TypeScriptArtifact` ([lib.rs](../../../crates/typescript_artifacts/src/lib.rs)) and [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) say that the function of a field whose target starts with `Cell` returns the cell, and that TypeScript reports a function that returns no constructed field only for another target. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) has no field with `Cell` and does not change.
5. [fields.md](../../../docs-website/docs/fields.md), [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) and [pagination.md](../../../docs-website/docs/pagination.md) show `loaded(…)` in place of `applyDirectly(loaded(…))`, and say that the function returns the cell.
6. The compile commands write `iso.ts` of `demos/presidents`, the `output_type.ts` of each such field of both demos and the copy of `readField.ts` in `demos/pets`. No plan of a demo and no expected file under `crates/isograph_cli/tests/fixtures` changes.

## Tests

- Three test files call a function that changes, and these calls lose `applyDirectly` and `mergedSelectionSet`. The three tests of `the value of a cell` in `libs/isograph-runtime/test/executionPlan.test.ts` pass `() => cell` and `() => [name, cleanup]`. `demos/pets/test/graphqlStore.test.ts` reads the cell that `readField(…)(input)` returns, and `demos/presidents/test/favorites.test.ts` reads the cell of the pair that `presidents(…)` returns.
- A fourth test there runs a step with `constructOnInnerCellValue(constructOnCellValue(() => outer))`, where `outer` is a cell that holds `createCell('Makayla')`. The value of the step is a cell of a cell that holds `{ card: 'Makayla' }`, and after `set('Mimi')` on the inner cell it holds `{ card: 'Mimi' }`.
- `a_cell_at_the_outside_of_a_target_is_in_the_constructed_field` in `generate_artifacts.rs` gets a name that fits and these expectations: `=> never extends T ? ReadonlyCell<Pet> : never` in the overload, `Root__favoritePet__read<TRead>(): ReadonlyCell<TRead>` in `output_type.ts`, and `constructOnInnerCellValue(constructOnCellValue(Root__motto__resolver))` in the plan for a new field `Root.motto to Cell<Cell<String>>`.
- Both demos compile, type check and run their tests. `demos/pets` shows the change with each field of `readField`, and `demos/presidents` with the thirteen functions and with the `_` of `Biography`.

## Checks

```sh
# `cargo` is the one of ~/code/pico/plan-iso/scripts/limited_cargo.py.
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
pnpm compile-libs && pnpm --filter @isograph/runtime test && pnpm --filter @isograph/react test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Decisions needed before the build

### The owner decides

- How does the plan say a second `Cell` layer at the outside of a type, as in `to Cell<Cell<String>>`? On `i2`, the plan has one call of the same function for each layer. That no longer fits, because the function of the field returns a cell and each call returns a function that returns a `ConstructedField`. No plan of a demo or of a fixture has such a field.
  - A second pair of functions is for each further layer, as in `constructOnInnerCellValue(constructOnCellValue(f))`. This file is written with this option, and the two names are proposals. The plan of a field with one layer keeps its text. The runtime exports four functions, and only tests use the second pair.
  - `constructOnCellValue` and `constructOnCellValueDisposable` keep the signatures of `i2`, and a new pair of functions returns `applyDirectly` of what the function of the field returns, as in `constructOnCellValue(constructOnCellValue(constructOnValue(f)))`. Each function then decides one thing, and the demos use all four. The plan of every field with a `Cell` gets one call more, so each expected plan of the fixtures changes.
  - One call gets the number of layers, as in `constructOnCellValue(f, 2)`. The runtime exports two functions. Every such call in every plan gets a number, and the runtime casts the value in a cell to a cell for each further layer, because TypeScript cannot derive that type from a number.

### Built as written

- After this PR, the function of a field whose type has a `Cell` at its outside returns the value itself, and the function of every other field with `to` still returns a `ConstructedField`, such as `applyDirectly(record)`. The executor still gets a `ConstructedField` from every step, and these places still build one with logic of their own:
  - `onCellValue` in [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) (line 225 on `i2`) builds the `ConstructedField` of a cell, because the executor runs the plan below a field only through `mergedSelectionSet`.
  - `selectVariant` returns `inactiveVariant` (line 247) for a variant that is not active. It constructs nothing and gives each reader `null`, and a function that returns a value cannot say that nothing is constructed.
  - `selectListMember` (line 270) constructs the selections on each item of an array, and the rules for lists are put aside.
  - `readLinks` ([readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts)) of the GraphQL plugin is the function of a field with a list of objects. The field declares the type of one record, and its value is a cell with an `Async`, a `Result` and an array of records, so it also waits for the rules for lists.
  - No function of a demo builds one. `promisedRecord` and `promisedRecords` in [external-data-sources.md](../../../docs-website/docs/external-data-sources.md) do, because their fields declare the type of one record and the records arrive in a `PromiseWrapper`.
- `output_type.ts` of such a field does not read the function any more. TypeScript then reports a function of a plugin that returns no cell only if a `fn` reaches the field, where the plan calls `constructOnCellValue`. On `i2`, `…__constructed_field` reports a function that returns no `ConstructedField` also for a selected field that no `fn` reaches.
- [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) writes `constructOnCellValue(selectMember('mood'))`. `selectMember` returns `applyDirectly(self[name])`, so after this PR that file needs `constructOnInnerCellValue(selectMember('mood'))`. A member has no `output_type.ts` and no overload of `iso`.
