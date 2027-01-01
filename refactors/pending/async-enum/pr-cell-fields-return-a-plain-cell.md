# The function of a field whose type starts with `Cell` returns the cell and nothing else

not behavior-preserving

This PR is not built. It starts from `i2`, which has PR 2524 ([pr-field-functions-return-a-cell.md](../../past/async-enum/pr-field-functions-return-a-cell.md)). The signatures and the overloads of this file were type checked in a throwaway file, and nothing else has run.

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

The file loses `President__funFact__constructed_field` and the import of the function. Each reader gets the type and the value that it gets on `i2`. The plan gets one call, which is `constructOnValueDisposable` here.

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
- `constructOnCellValue` and `constructOnCellValueDisposable` keep their signatures and their code. The plan has the new call directly around the function, and then one call for each `Cell` layer, as on `i2`.

  ```ts
  // to Cell<Async<Result<Option<Pet>>>>, before and after
  field: constructOnCellValue(Root__pet__resolver),
  field: constructOnCellValue(constructOnValue(Root__pet__resolver)),
  // to Cell<Async<Result<String>>> @disposable
  field: constructOnCellValueDisposable(constructOnValueDisposable(President__funFact__resolver)),
  // to Cell<Cell<String>>
  field: constructOnCellValue(constructOnCellValue(constructOnValue(Pet__counter__resolver))),
  ```

- Each function decides one thing. `constructOnValue` says that the function returns the value itself, and `constructOnCellValue` says that one layer is a cell. So the executor gets `onCellValue(applyDirectly(cell))`, which is the `ConstructedField` that it gets on `i2`.

### The generated TypeScript

Each change is for a field with a function of an author or of a plugin whose declared type has one or more `Cell` layers at its outside. A field with `to Option<Cell<Number>>` keeps `ConstructedField<Option<ReadonlyCell<number>>>` in its overload, keeps its `output_type.ts` and gets no `constructOnValue` in the plan.

- In `iso.ts`, the overload demands a function that returns the declared type, with no `ConstructedField<…>` around it. `field_overload` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs)) leaves out `constructed_field(…)` for a target with `cells_at_outside() > 0`, in the branch of a target with a `_` too. The condition `never extends T ? … : never` stays around the type, as in `=> never extends T ? ReadonlyCell<Pet> : never`. A field of a plugin has no overload, and TypeScript checks its function where the plan passes it on.
- In `output_type.ts`, the reader has no parameter and returns `TRead` with one `ReadonlyCell<…>` around it for each layer, and the file has no `…__constructed_field`. `constructed_functions` ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs)) writes only the reader for `cells > 0`, and `output_type_module` asks for the type of the function only if the target has a `_`. The file of `Root.pet` of the GraphQL plugin is the file of `funFact` above with `Root__pet__read`. The `param_type.ts` of a reader keeps its text, such as `ReturnType<typeof President__funFact__read<Type0__Result>>`.
- A `_` is inferred from what the function returns, because `inferred_type` compares `returned` itself with the target. The function of `field President.Biography to Cell<Async<Result<_>>>` returns `loaded(wrapPromise(panel))`.
  - `President__Biography__opaque` on `i2` is `Parameters<Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]>[0] extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - After this PR it is `ReturnType<typeof resolver> extends ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never`.
  - The overload compares the function with `(input: President__Biography__param) => ReadonlyCell<Async<Result<any>>>`.
- In the plan, `function_expression` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs)) writes `constructOnValue` or `constructOnValueDisposable` around the function before the calls for the cells. `RuntimeFunctionName` ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs)) gets the variants `ConstructOnValue` and `ConstructOnValueDisposable`.

### An example from start to end

1. `President.funFact` declares `to Cell<Async<Result<String>>>` and `@disposable`, and its function returns `[cell, cancel]`.
2. `iso` demands an `ItemCleanupPair<ReadonlyCell<Async<Result<string>>>>`, so TypeScript reports a function that returns `[applyDirectly(cell), cancel]`.
3. The step of `funFact` in the plan has `field: constructOnCellValueDisposable(constructOnValueDisposable(President__funFact__resolver))`. At run time, the executor gets `[onCellValue(applyDirectly(cell)), cancel]` from it, constructs the selections below `funFact` on the pending value of `cell`, and constructs them again when `loaded` sets the cell.
4. `RevealFunFact` selects `funFact` without braces. Its `param_type.ts` gives it a `ReadonlyCell<Async<Result<string>>>`, which it reads with `useCell`, as before.

## Why

The owner decided that the function of a field that declares `Cell` returns a `Cell`, and that TypeScript asserts it. On `i2`, the function returns a `ConstructedField` around the cell, and `output_type.ts` asks TypeScript for the return type of `readerSelectionSet` although the generator knows that a reader gets a `ReadonlyCell`.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) and [index.ts](../../../libs/isograph-runtime/src/index.ts) get the two functions, and the generator changes as above.
2. `readField` ([readField.ts](../../../crates/graphql_plugin/src/readField.ts)) returns `mapCell(cellOf(type, field, input), (value) => mapAsyncResult(value, convert))`, without `applyDirectly` around it. `readLinks` does not change.
3. The thirteen functions of `demos/presidents` that return `applyDirectly(cell)` return the cell. Twelve are in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `funFact`, `birthplace`, `facts`, `fetchPresidentWithId`, `fetchPresident`, `fetchTermWithId`, `fetchTerm`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor`. The thirteenth is `Biography` in [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx). `yearsInOffice`, `asString` and `uppercase` declare no `Cell` and keep `applyDirectly`.
4. The comment of `TypeScriptArtifact` ([lib.rs](../../../crates/typescript_artifacts/src/lib.rs)) and [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) say that the function of a field whose target starts with `Cell` returns the cell, and that TypeScript reports a function that returns no constructed field only for another target. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) has no field with `Cell` and does not change.
5. [fields.md](../../../docs-website/docs/fields.md), [isograph-rules.md](../../../docs-website/docs/isograph-rules.md) and [pagination.md](../../../docs-website/docs/pagination.md) show `loaded(…)` in place of `applyDirectly(loaded(…))`, and say that the function returns the cell.
6. The compile commands write `iso.ts` of `demos/presidents`, the `output_type.ts` of each such field of both demos and the copy of `readField.ts` in `demos/pets`.
7. Every plan with `constructOnCellValue` gets the new call, and `git grep -l constructOnCellValue -- demos crates/isograph_cli/tests/fixtures` lists these files on `i2`.
   - `demos/pets/src/__isograph/loadables`: `52434a9079778c9a` and `99fae15394b0d500`.
   - `demos/presidents/src/__isograph/loadables`: `08c2036814789e76`, `108f2bd260eae3c5`, `3e3a43e463de91fe`, `69e1e2a1a39aa6e7` and `d9fef470d82074ea`.
   - The 52 `loadable.ts.expected` files of 49 cases under [compile](../../../crates/isograph_cli/tests/fixtures/compile), which `./scripts/regenerate-lsp-fixtures.sh` writes. Each case is `graphql-` with one of these names: `aliases`, `argument-literals`, `argument-parameters`, `component-on-an-option`, `components-in-components`, `equal-arguments`, `error-of-one-field`, `extended-types`, `field-in-two-components`, `fn-around-when`, `fn-in-a-fn`, `fn-in-a-list`, `fn-on-a-link-to-root`, `fn-on-an-object`, `fn-on-root`, `fn-selects-the-page`, `fn-under-a-link-from-the-project`, `fn-under-two-links`, `fn-with-captured-links`, `fn-with-parameters`, `fn-with-two-requests`, `link-from-the-project`, `link-from-the-project-to-a-known-pet`, `link-from-the-project-with-data`, `link-selected-again`, `link-to-root`, `list-with-an-object-twice`, `names`, `nested-fn`, `node-that-is-not-null`, `node-with-a-required-argument`, `node-with-another-argument`, `objects`, `objects-without-braces`, `pet-page`, `query-type-named-root`, `query-type-with-another-name`, `query-type-with-id`, `query-type-with-node`, `recursive-fn`, `scalar-lists`, `scalars`, `schema-without-node`, `several-pages`, `shared-variables`, `two-links`, `two-types-with-one-id`, `type-without-node` and `when-and-match`.

## Tests

- Three test files call a function that changes, and these calls lose `applyDirectly` and `mergedSelectionSet`. The three tests of `the value of a cell` in `libs/isograph-runtime/test/executionPlan.test.ts` pass `constructOnValue(() => cell)` and `constructOnValueDisposable(() => [name, cleanup])` to the functions for the cell. `demos/pets/test/graphqlStore.test.ts` reads the cell that `readField(…)(input)` returns, and `demos/presidents/test/favorites.test.ts` reads the cell of the pair that `presidents(…)` returns.
- `a_cell_at_the_outside_of_a_target_is_in_the_constructed_field` in `generate_artifacts.rs` gets a name that fits and these expectations: `=> never extends T ? ReadonlyCell<Pet> : never` in the overload, `Root__favoritePet__read<TRead>(): ReadonlyCell<TRead>` in `output_type.ts`, and `field: constructOnCellValue(constructOnValue(Root__favoritePet__resolver))` in the plan.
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

No question of this PR needs the owner before the build.

### Built as written

- After this PR, the function of a field whose type has a `Cell` at its outside returns the value itself, and the function of every other field with `to` still returns a `ConstructedField`, such as `applyDirectly(record)`. The executor still gets a `ConstructedField` from every step, and these places still build one with logic of their own:
  - `onCellValue` in [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) (line 225 on `i2`) builds the `ConstructedField` of a cell, because the executor runs the plan below a field only through `mergedSelectionSet`.
  - `selectVariant` returns `inactiveVariant` (line 247) for a variant that is not active. It constructs nothing and gives each reader `null`, and a function that returns a value cannot say that nothing is constructed.
  - `selectListMember` (line 270) constructs the selections on each item of an array, until [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md) replaces it.
  - `readLinks` ([readLinks.ts](../../../crates/graphql_plugin/src/readLinks.ts)) of the GraphQL plugin is the function of a field with a list of objects. The field declares the type of one record, and its value is a cell with an `Async`, a `Result` and an array of records. It can return that value itself only when the field declares that type, which needs the braces on a list.
  - No function of a demo builds one. `promisedRecord` and `promisedRecords` in [external-data-sources.md](../../../docs-website/docs/external-data-sources.md) do, because their fields declare the type of one record and the records arrive in a `PromiseWrapper`.
- The plan of every field with a `Cell` at the outside of its type grows by one call.
- `output_type.ts` of such a field does not read the function any more. TypeScript then reports a function of a plugin that returns no cell only if a `fn` reaches the field, where the plan passes the function on. On `i2`, `…__constructed_field` reports a function that returns no `ConstructedField` also for a selected field that no `fn` reaches.
- `constructOnCellValue(selectMember('mood'))` of [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md) stays as it is, because `selectMember` returns a `ConstructedField`. `constructOnItems` of [pr-braces-are-on-each-item-of-a-list.md](./pr-braces-are-on-each-item-of-a-list.md) type checks with the calls of this PR in both orders. `constructOnItems(constructOnCellValue(constructOnValue(f)))` constructs on each item of a list in a cell, and `constructOnCellValue(constructOnItems(constructOnValue(f)))` on the value of each cell in a list.
