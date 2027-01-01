# The PRs that make `Async` an enum and the demos match on every enum

These seven PRs put `=>` in front of the selection set of a field declaration, give each field that loads data a declared type with `Async` and each field that can fail a declared type with `Result`, and rewrite both demos so that a selection set handles these enums with `match` and a component reads them by `kind`. They use the `match`, the `when` and the field functions that exist today. The list of the PRs says which of them are built.

## The code today

- The function of a field with `to` returns a `ConstructedField` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L179-L187)). It decides when `constructRecord` runs and in which structure the reader gets the results. TypeScript computes the reader's type from `readerSelectionSet` ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L248-L256)). The compiler knows only the type after `to`.
- The GraphQL plugin declares `to Pet` or `to Option<Pet>` for a field with an object, and no type for any other field ([lib.rs](../../../crates/graphql_plugin/src/lib.rs#L388-L405)). Its functions give the reader a `ReadonlyCell<PromiseWrapper<…>>` ([store.ts](../../../crates/graphql_plugin/src/store.ts#L210-L245)).
- In the presidents demo, `Root.presidentsConnection` gives the reader a `PromiseWrapper` with `promisedRecord` ([promisedRecord.ts](../../../demos/presidents/src/data-layer/promisedRecord.ts#L8-L15)), and the facts of a president are a `Request`, which is a cell of a `PromiseWrapper` with a `retry` ([request.ts](../../../demos/presidents/src/data-layer/request.ts#L6-L9)).
- A component calls `readPromise`, which throws the promise or the error ([PromiseWrapper.ts](../../../libs/isograph-runtime/src/PromiseWrapper.ts#L69-L80)), below a `Suspense` and an error boundary.
- `match` handles the enum at a field, and `=> match` handles an enum in its payload ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L182-L185)). An arm selects fields on the payload. At run time a record chooses its arm by its `kind` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L217-L224)).
- The test plugin declares no field that loads data or fails ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L41-L141)). The fields of the presidents demo that load data are fields of the demo.

## A field whose record changes

A field with the type `Async<Result<X>>` has one record at a time, which is an enum value, and a later record takes its place. Its function returns a `ConstructedField` whose structure is a cell. `readLink` of the GraphQL plugin does this today for a `PromiseWrapper` ([store.ts](../../../crates/graphql_plugin/src/store.ts#L186-L229)).

```ts
{
  mergedSelectionSet: <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ) => ItemCleanupPair<ReadonlyCell<C>>;
  readerSelectionSet: <C, T>(
    constructed: ReadonlyCell<C>,
    read: (constructedRecord: C) => T,
  ) => ReadonlyCell<T>;
}
```

- `mergedSelectionSet` calls `constructRecord` on the current record. For each later record it calls `constructRecord`, sets the cell, and then runs the cleanup of the previous record.
- The reader gets a `ReadonlyCell` at the field. With a `match`, the cell holds the value of the `match`. Without a selection set, it holds the record.
- The fields in an arm are constructed while the record has the variant of that arm.
- The execution plan and the executor do not change, and only PR 1 changes the iso syntax. `data` stays one cell whose object never changes, and a component calls `useCell` once for each field with such a type.

[graphql-fields-as-async-result.md](./graphql-fields-as-async-result.md) has the example.

## A list inside an enum

A `match` on a field with the type `Async<Result<Array<Pet>>>` gives the list, and the selection set of the arm is on each item:

```iso
match pets {
  Pending => {}
  Ready => match {
    Err => {}
    Ok => { id, PetCard }
  }
}
```

- The syntax does not change. A member of a struct with the type `Array<X>` has its selection set on each `X` already ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L675-L678)).
- The runtime gets a function `selectListVariant` next to `selectVariant`, as `selectListMember` is next to `selectMember` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L217-L247)). The compiler uses it for a variant whose payload is a list, and the reader gets a `ReadonlyArray` in that arm.
- These PRs do not build it. The demos select no items of a list inside an enum. A field of the GraphQL plugin with a list of objects keeps the object as its target and its selection set on each object.

## The PRs

1. [field-declaration-arrow.md](./field-declaration-arrow.md) puts `=>` between the head of a field declaration and its selection set. It depends on no other PR. It changes the iso syntax, so the owner approves it.
2. [async-built-in-enum.md](../../past/async-enum/async-built-in-enum.md) declares `Async<T>`. It is built.
3. [result-with-one-type-parameter.md](../../past/async-enum/result-with-one-type-parameter.md) changes `Result<T, E>` to `Result<T>`. It is built.
4. [graphql-fields-as-async-result.md](./graphql-fields-as-async-result.md) changes the GraphQL plugin and the pets demo. It depends on 1, 2 and 3. The owner approves it.
5. [presidents-fields-as-async-result.md](../../past/async-enum/presidents-fields-as-async-result.md) changes the fields of the presidents demo that point to a president or a term. It is built.
6. [pagination-hooks-on-async-result.md](./pagination-hooks-on-async-result.md) changes the pagination hooks of `@isograph/react` and the timeline page. It depends on 1 and 5. The hooks are a core library, so the owner approves every change.
7. [presidents-requests-as-async-result.md](./presidents-requests-as-async-result.md) changes `funFact`, `birthplace` and `facts`. It depends on 1 and 5. It changes only a demo, so it lands without approval.

Each PR also updates the guide pages that show the code it changes. The doc of PR 1 lists its pages. For PRs 2 to 7, these pages show `readPromise` or `PromiseWrapper`: `index.md`, `quickstart.md`, `loadable-fields.md`, `pagination.md`, `refetching.md`, `parameters.md`, `external-data-sources.md`, `data-driven-dependencies.md`, `isograph-rules.md`, `how-isograph-works/runtime.md`, `plugins/graphql.md` and `plugins/graphql-reference.md`, all in `docs-website/docs`.

## The difference from upstream

- Upstream has one `networkRequest: PromiseWrapper<void, any>` for a whole fragment ([FragmentReference.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/FragmentReference.ts#L70)). After these PRs, each field has an `Async<Result<…>>` value of its own. The reason is that the type of each field states whether it loads and whether it can fail.
- Upstream suspends or throws in a read, as `suspendIfInFlight` and `throwOnNetworkError` say ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L971-L983)). After these PRs, no read suspends or throws, and the component branches on `kind`. The reason is the same.

## Not decided

- `PromiseWrapper.ts` stays in `@isograph/runtime` after these PRs. The response cache of the presidents demo still returns a `PromiseWrapper`, and that cache is no field. It is not decided whether the file leaves the runtime.
