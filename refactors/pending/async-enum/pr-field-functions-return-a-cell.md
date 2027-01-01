# The function of a field whose type starts with `Cell` returns the cell, and TypeScript checks it

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commit "The fields of the GraphQL plugin and of the presidents demo declare `Cell`" ([pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), PR 2521).

It changes generated TypeScript and adds one function to `@isograph/runtime`. The compiler resolves every selection as before, the plan has the same steps, and every reader gets what it got before.

The function of a field with `to Cell<…>` returns the cell.

```ts
// demos/presidents/src/data-layer/fields.ts
// field President.funFact(cache: ResponseCache @global) to Cell<Async<Result<String>>> @disposable
// loaded(wrapper) is a ReadonlyCell<Async<Result<string>>>.

// before
return [latestRecord(loaded(wrapper)), cancel];
// after
return [applyDirectly(loaded(wrapper)), cancel];
```

The overload of `iso` for that field demands the cell, so TypeScript reports a function that returns something else.

```ts
// demos/presidents/src/__isograph/iso.ts
// before
ItemCleanupPair<ConstructedField<Async<Result<string>>>>;
// after
ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<string>>>>>;
```

## What

### The runtime function

Before this PR, `latestRecord` in the function of the author constructs the selections below the field on each value of the cell. After it, the generated plan does that, with one function around the function of the field.

```ts
// libs/isograph-runtime/src/executionPlan.ts, exported from index.ts

/**
 * `field` returns a `ConstructedField` whose record is a cell. The selections
 * below the field are constructed on each value that the cell holds, and each
 * reader gets a cell.
 */
export function constructOnCellValue<TInput, R, TConstructed>(
  field: (input: TInput) => ConstructedField<ReadonlyCell<R>, TConstructed>,
): (input: TInput) => ConstructedField<R, TConstructed>;

/** The same for a field with `@disposable`. */
export function constructOnCellValueDisposable<TInput, R, TConstructed>(
  field: (
    input: TInput,
  ) => ItemCleanupPair<ConstructedField<ReadonlyCell<R>, TConstructed>>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R, TConstructed>>;

// libs/isograph-runtime/src/cell.ts. index.ts does not export it.
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>>;
```

With `inner` for what `field` returns, the result has these two functions.

```ts
mergedSelectionSet: (constructRecord) =>
  inner.mergedSelectionSet((cell) => constructLatest(cell, constructRecord)),
readerSelectionSet: (constructed, read) =>
  inner.readerSelectionSet(constructed, (cell) => mapCell(cell, read)),
```

- For `inner = applyDirectly(cell)`, the result is what `latestRecord(cell)` returns today.
- `constructLatest` is the code of `constructLatest` of the GraphQL plugin ([constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts)), with one check more. When its cell is set to the value that it holds, so that `Object.is(current, next)` holds, it does nothing. It runs no plan and no cleanup, and it does not set its own cell. `set` of `createCell` calls its subscribers also for an identical value, so the check is needed.
- A new object is another value, also if it has the same `kind` and the same record in it. The selections below the field are then constructed again, as today.

### The generated TypeScript

Three generated texts change, each for a field with a function of an author or of a plugin whose declared type has a `Cell` at its outside.

```ts
// 1. iso.ts: the overload demands the declared type with its cells, as shown above.

// 2. The plan, as in demos/pets/src/__isograph/loadables/99fae15394b0d500/loadable.ts
// before
field: Root__pet__resolver,
// after
field: constructOnCellValue(Root__pet__resolver),
// and for a field with @disposable
field: constructOnCellValueDisposable(President__funFact__resolver),

// 3. output_type.ts of the field
// before
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
// after
): ReturnType<typeof constructedField.readerSelectionSet<unknown, ReadonlyCell<TRead>>>;
```

- The plan has one call for each `Cell` layer at the outside of the declared type, so a field with `to Cell<Cell<String>>` has `constructOnCellValue(constructOnCellValue(…))`, and its `output_type.ts` has `ReadonlyCell<ReadonlyCell<TRead>>`.
- The `param_type.ts` of a reader keeps its text, such as `ReturnType<typeof Root__pet__read<…>>`, and TypeScript computes the same type from it as before, which is a `ReadonlyCell<…>`. No component changes.
- In `output_type.ts` of a field with a `_`, the type of the `_` is inferred from the declared type with its cells. For `President.Biography` that is `ReadonlyCell<Async<Result<infer TOpaque>>>` in place of `Async<Result<infer TOpaque>>`.

```rust
// crates/iso_types/src/iso_type.rs
impl FieldType {
    /// The number of `Cell` layers at the outside, which is 2 for
    /// `Cell<Cell<Option<Cell<Pet>>>>`.
    pub fn cells_at_outside(&self) -> usize; // new
}
```

- Today, [iso.rs](../../../crates/typescript_artifacts/src/iso.rs) and [output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs) read the type of a field from the memo `field_target`. Since PR 2521, `field_target` returns `inside_cells()` of the declared type for a field with a function, so `field_overload` writes `ConstructedField<Async<Result<string>>>`, and `inferred_type` infers a `_` from `Async<Result<infer TOpaque>>`.
- In this PR, both files read the memo `field_type`, which returns the declared type, and a type that is `_` is no target for them, as in `field_target`. `field_overload` and `inferred_type` then receive `Cell<Async<Result<String>>>`, and `typescript_type` writes `ReadonlyCell<…>` for the `Cell`. Neither function changes.
- `constructed_functions` ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs)) writes `ReadonlyCell<…>` around `TRead`, once for each `Cell` layer at the outside of the declared type.
- `function_expression` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs)) writes the calls around the function for `SelectableFunction::Attached` and `SelectableFunction::Plugin`. `RuntimeFunctionName` ([imports.rs](../../../crates/typescript_artifacts/src/imports.rs)) gets the two names.
- `field_target` and `selected_target` do not change, so braces and a `match` are resolved as before this PR.

### The functions that change

- `readField` of the GraphQL plugin, which is the function of each field that is not a list of objects:

  ```ts
  // crates/graphql_plugin/src/readField.ts
  export const readField =
    <T>(type: string, field: string, convert: Convert<T>) =>
    (input: Input) =>
      applyDirectly(
        mapCell(cellOf(type, field, input), (value) =>
          mapAsyncResult(value, convert),
        ),
      );
  ```

- `readLinks` of the GraphQL plugin does not change. A field with a list of objects declares no `Cell`, so its function keeps `constructLatest.ts` of the plugin.
- The thirteen functions of `demos/presidents` that return `latestRecord(…)` return `applyDirectly(…)` with the same argument. Twelve are in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts): `funFact`, `birthplace`, `facts`, `fetchPresidentWithId`, `fetchPresident`, `fetchTermWithId`, `fetchTerm`, `presidents`, `presidentsConnection`, `term`, `neighbor` and `predecessor`. The thirteenth is `Biography` in [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx). `latestRecord` has no caller left and is deleted from [latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts).
- The pages of `docs-website/docs` that show such a function show `applyDirectly(loaded(…))`: [fields.md](../../../docs-website/docs/fields.md), [pagination.md](../../../docs-website/docs/pagination.md), which loses the code of `latestRecord`, and [presidents-demo.md](../../../docs-website/docs/presidents-demo.md). [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) and [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) get the sentence that the function of a field returns a value of the type of the field.

### An example from start to end

1. `President.funFact` declares `to Cell<Async<Result<String>>>`, and its function returns `[applyDirectly(cell), cancel]`.
2. `iso` demands an `ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<string>>>>>`, and the function has that type.
3. The step of `funFact` in the generated plan has `field: constructOnCellValueDisposable(President__funFact__resolver)`. At run time, the step constructs the selections below `funFact` on the pending value of `cell`, and its value is a cell.
4. `RevealFunFact` selects `funFact` without braces, so it gets a `ReadonlyCell<Async<Result<string>>>` and reads it with `useCell`, as before.
5. The request settles, and `loaded` sets `cell` to a new object. `constructLatest` constructs the selections below on the new value, sets its own cell and cleans up the run before.

## Why

The owner decided that the function of a field that declares `Cell` returns a `Cell`, and that TypeScript asserts it. After [pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), the type says `Cell`, and the function returns a `ConstructedField` that hides the cell, which TypeScript cannot check.

## Tests

- In `libs/isograph-runtime/test/executionPlan.test.ts`, a step with `constructOnCellValue(() => applyDirectly(cell))` and a nested plan of one disposable field runs on `createCell('Makayla')`. Its value is a cell that holds `{ card: 'Makayla' }`. After `set('Mimi')` it holds `{ card: 'Mimi' }`, and the cleanup of the first run has run once.
- A second test there sets the cell to the identical object and asserts that the field was constructed once and that no cleanup has run. It then sets a new object around the same record and asserts that the field was constructed twice.
- A third test does the first one with `constructOnCellValueDisposable` and asserts that the cleanup of the pair runs.
- `a_cell_at_the_outside_of_a_target_is_not_in_the_constructed_field` in `generate_artifacts.rs` gets the new expectation: `ConstructedField<ReadonlyCell<never extends T ? Pet : never>>` in the overload, `constructOnCellValue(` in the plan and `ReadonlyCell<TRead>` in `output_type.ts`.

Both demos compile, type check and run their tests with this PR. `demos/pets` shows the change with every field of the GraphQL plugin, and `demos/presidents` with the thirteen functions.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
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

## Depends on

[pr-field-types-start-with-cell.md](../../past/async-enum/pr-field-types-start-with-cell.md), after which each field that returns a cell declares it.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. The generated plan grows by the call of `constructOnCellValue` around the function of a field. The API for plugins does not grow. It changes no core library: `libs/isograph-runtime` is not in the list of `AGENTS.md`.

## Decisions needed before the build

### The owner decides

- When are two values of a cell the same, so that nothing below the field is constructed again?
  - Two values are the same only if `Object.is` holds. This file is written with this option. A data layer that wants no new construction sets the identical object again, or does not set its cell at all when nothing changed.
  - Two values are also the same if they are the same variants around the same record. Then the call in the plan gets one argument more, which has the `kind` of the variant with the type argument for each enum layer directly inside the `Cell`, as in `['Async.Ready', 'Result.Ok', 'Option.Some']`, and the compiler computes it. A data layer can then set a new `Ready(Ok(record))` around the same record without a new construction.
  - No code of today benefits from the second option. `write` of the store of the GraphQL plugin compares the new value with the one that its cell holds and sets nothing for an equal one ([store.ts](../../../crates/graphql_plugin/src/store.ts)). A record of the plugin is a new `{ id }` object for each converted value, so a comparison by record never finds the same record there. `loaded` of the presidents demo sets its cell once.

### Built as written

- A `set` of the cell of a field with a value that is not identical constructs every selection below that field again and cleans up the ones before, as today. A `set` with the identical value does nothing. A field that is selected without braces and without a `match` has nothing below it, and its reader gets the new value from the cell.
- A field with `@disposable` has a function of its own, as it has a kind of step of its own. The other option is one function that checks whether `field` returned a pair.
- `constructLatest` of the runtime is not exported, and the plugin keeps its file for `readLinks`.
- The names `constructOnCellValue`, `constructOnCellValueDisposable` and `cells_at_outside` are proposals.
