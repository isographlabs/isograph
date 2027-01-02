# The function of a field whose type starts with `Cell` returns the cell

not behavior-preserving

This is built, as [PR 2574](https://github.com/isographlabs/isograph/pull/2574).

The function of a field with `to Cell<…>` returns the cell. With `@disposable`, it returns the pair of the cell and a cleanup.

```ts
// demos/presidents/src/data-layer/fields.ts, shortened
export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) to Cell<Async<Result<String>>> @disposable
`)(({ parameters: { cache }, self }) => {
  const [wrapper, cancel] = cache.fetch<string>(`/fun-fact?id=${self}`);
  return [loaded(wrapper), cancel];
});

// demos/presidents/src/__isograph/iso.ts, the type that this function must return
type Type0__Result = ItemCleanupPair<ReadonlyCell<Async<Result<string>>>>;
```

The function of every other field with `to` returns a `ConstructedField`, such as `applyDirectly(option)` for `to Option<Cell<Number>>`.

## What

### The functions of the runtime

The generated plan puts one of these two functions of `@isograph/runtime` around the function of the field. The result is a `ConstructedField` whose record is the cell.

```ts
// libs/isograph-runtime/src/executionPlan.ts
export function constructOnValue<TInput, R>(
  field: (input: TInput) => R,
): (input: TInput) => ConstructedField<R>;

export function constructOnValueDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<R>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>>;
```

### The generator

```rust
// crates/iso_types/src/iso_type.rs
impl FieldType {
    pub fn starts_with_cell(&self) -> bool;
}

// crates/typescript_artifacts/src/imports.rs
enum RuntimeFunctionName { /* … */ ConstructOnValue, ConstructOnValueDisposable }

// crates/typescript_artifacts/src/output_type.rs
fn output_type_artifact(db, client, field) -> DiagnosticResult<Option<(ArtifactPath, String)>>;
```

- `param_type.ts` has the type of what is selected, without a reader from `output_type.ts`. So a field whose type starts with `Cell` has no `output_type.ts`.
- If this type contains a `_`, the file exists and has only the type in place of the `_`:

  ```ts
  // President/fields/Biography/output_type.ts, for `to Cell<Async<Result<_>>>`
  export type President__Biography__opaque = ReturnType<typeof resolver> extends
    ReadonlyCell<Async<Result<infer TOpaque>>> ? TOpaque : never;
  ```

- No `iso` call checks the function of a plugin. The plan checks it with `satisfies`, so TypeScript reports a function that returns no cell only if a `fn` reaches the field.

### The GraphQL plugin

Every field of the GraphQL plugin is `@disposable`. Its cleanup ends the subscriptions of its cell to the store.

```ts
// crates/graphql_plugin/src/readField.ts
readField<R>(field: GraphQLField, convert: Convert<R>):
  (input: Input) => ItemCleanupPair<ReadonlyCell<Async<Result<R>>>>;

// the step of `Pet.stats` in a plan of demos/pets
field: constructOnValueDisposable(
  Pet__stats__resolver satisfies (input: never) => Type0__ItemCleanupPair,
),
```

### From the literal to the value

1. `President.funFact` declares `to Cell<Async<Result<String>>> @disposable`, and its function returns `[cell, cancel]`.
2. `iso` demands a `Type0__Result`, so TypeScript reports a function that returns `[applyDirectly(cell), cancel]`.
3. The step in the plan has `field: constructOnValueDisposable(President__funFact__resolver)`, which returns `[applyDirectly(cell), cancel]` to the runtime.
4. `RevealFunFact` selects `funFact` in `loadFacts: fn() => Cell* Result(*catch) Async(*await) { … }`. A call of `loadFacts` returns a cell and a cleanup, and `funFact` is a `string` in the value of this cell.

## Why

The type after `to` says that the value is a cell, and the function returns this type. An author writes no `applyDirectly` around a cell.

## Tests and demo

- [executionPlan.test.ts](../../../libs/isograph-runtime/test/executionPlan.test.ts) runs steps with `constructOnValue` and `constructOnValueDisposable`.
- `the_function_of_a_field_whose_target_starts_with_cell_returns_the_cell` in [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs) shows the overload and the plan.
- In `demos/presidents`, the functions in [fields.ts](../../../demos/presidents/src/data-layer/fields.ts) and [BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx) return their cells. In `demos/pets`, every field of the GraphQL plugin does.
