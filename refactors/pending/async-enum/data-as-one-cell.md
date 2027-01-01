# The `data` of every field is one cell

This change makes the runtime build the `data` of every field as one `ReadonlyCell` whose object is replaced when a value in the field's selection set changes, so that a component calls `useCell(data)` once and reads plain values. It follows the PRs in [async-enum-prs.md](./async-enum-prs.md). Nothing here is built, and no part of it has run.

## The code today

- `runPlan` runs the steps of a plan in order on one record, and no step waits ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L333-L377)). The `data` of a step is a constant cell around an object that is built once ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L348-L352)).
- The function of a field with `to` returns a `ConstructedField` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L179-L187)). Its `mergedSelectionSet` decides on which records and when the nested plan runs, and its `readerSelectionSet` decides what each reader gets ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L423-L438)). A list is a function that calls `constructRecord` on each item ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L231-L247)).
- The step of a field without `to` gives the reader what the function returned ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L372-L374)). The compiler calls such a field opaque ([schema.rs](../../../crates/isograph_compiler/src/schema.rs#L46-L49)).
- An arm of a `match` is a step with the function `selectVariant`, which constructs only for a record of its variant ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L208-L224)). `readMatch` gives the first arm whose value is not `null` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L260-L270)).
- A call of a `fn`, top-level or nested, runs its plan and returns the last value with a cleanup ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L299-L317), [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L440-L474)).
- `constructLatest` of the GraphQL plugin constructs each later value of a cell of the store, sets its own cell and then disposes the previous value ([store.ts](../../../crates/graphql_plugin/src/store.ts#L186-L207)). `readLink` and `readLinks` call it, and `readScalar` only maps the cell ([store.ts](../../../crates/graphql_plugin/src/store.ts#L209-L245)).
- `subscribe` of a cell returns the current value and calls `onChange` with each later one, and `getUnsafe` returns the current value ([cell.ts](../../../libs/isograph-runtime/src/cell.ts#L3-L8)). `useCell` gives both to `useSyncExternalStore` ([index.ts](../../../libs/isograph-react/src/index.ts#L11-L25)). React compares two results of `getUnsafe` with `Object.is`, so a cell returns the same value until it changes ([store.ts](../../../crates/graphql_plugin/src/store.ts#L159-L161)).
- TypeScript computes the type that a reader gets at a field with `to` from `readerSelectionSet` ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L248-L256), [output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs#L81-L125)).
- `President.zoom` and `President.isFavorite` have no `to` and return a cell ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L15-L33)). `ZoomControls` reads the cell with a second `useCell` and writes it with `set` ([ZoomablePortrait.tsx](../../../demos/presidents/src/application/components/ZoomablePortrait.tsx#L40-L56)).

## The example

```text
field Root.pet(id: String) to Async<Result<Option<Pet>>>
field Pet.age to Async<Result<Number>>
```

```tsx
export const PetPage = iso(`
  field Root.PetPage(id: String) => {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            age
            PetCard
          }
        }
      }
    }
  }
`)(({ data }) => {
  return function PetPageComponent() {
    const { pet } = useCell(data);
    if (pet.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (pet.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    if (pet.value.value.kind === 'Option.None') {
      return <p>There is no pet with this ID.</p>;
    }
    const { age, PetCard } = pet.value.value.value;
    return (
      <>
        <PetCard />
        <Age age={age} />
      </>
    );
  };
});
```

```ts
data: ReadonlyCell<{
  readonly pet:
    | { readonly kind: 'Async.Pending'; readonly value: Record<PropertyKey, never> }
    | {
        readonly kind: 'Async.Ready';
        readonly value:
          | { readonly kind: 'Result.Err'; readonly value: Record<PropertyKey, never> }
          | {
              readonly kind: 'Result.Ok';
              readonly value:
                | { readonly kind: 'Option.None'; readonly value: Record<PropertyKey, never> }
                | {
                    readonly kind: 'Option.Some';
                    readonly value: {
                      readonly age: Async<Result<number>>;
                      readonly PetCard: Pet__PetCard__output_type;
                    };
                  };
            };
      };
}>;
```

```ts
// 1. before the response
{ pet: { kind: 'Async.Pending', value: {} } }

// 2. after the response, for Makayla
{
  pet: {
    kind: 'Async.Ready',
    value: {
      kind: 'Result.Ok',
      value: {
        kind: 'Option.Some',
        value: {
          age: { kind: 'Async.Ready', value: { kind: 'Result.Ok', value: 11 } },
          PetCard,
        },
      },
    },
  },
}

// 3. after a later response with the age 12
// The object in `data` and the four objects from `pet` down to the one that holds `age` are new.
// `PetCard` is the function of object 2.
```

- `age` is selected without a selection set, so its value is its record. A failed request gives `{ kind: 'Async.Ready', value: { kind: 'Result.Err', value: null } }`.
- `getUnsafe` of `data` returns the current object also when nobody has subscribed, because React calls it during a render, before it subscribes.

## What the function of a field returns

The function of a field with `to T` returns a `T` or a `ReadonlyCell<T>`, in a pair with a cleanup if the field is `@disposable`. It runs once for each construction of the field.

```ts
// demos/presidents/src/__isograph/iso.ts
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.term', $T>,
): <
  F extends (
    input: Root__term__param,
  ) => ItemCleanupPair<
    Async<Result<Option<Term>>> | ReadonlyCell<Async<Result<Option<Term>>>>
  >,
>(
  field: F,
) => F;
```

```ts
export const term = iso(`
  field Root.term(
    termId: TermId
    cache: ResponseCache @global
  ) to Async<Result<Option<Term>>> @disposable
`)(({ parameters: { termId, cache } }) => {
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
  return [loaded(wrapper), cancel];
});
```

`loaded` is the function of [presidents-fields-as-async-result.md](./presidents-fields-as-async-result.md), which returns a `ReadonlyCell<Async<Result<R>>>`.

- A function that computes from its `data` returns a cell that is derived from `data`, because `data.getUnsafe()` gives only the object at the construction. `PresidentRef.fetch` reads `data.getUnsafe().Id!.fetch` today ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L134-L142)) and returns `mapCell(data, …)` after this change.
- The compiler writes the type that a reader gets from the selection set alone, as it does for a member of a struct today ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L243)). `Root__pet__read` and `Root__pet__constructed_field` are no longer generated.

## What the runtime does

```ts
// libs/isograph-runtime/src/executionPlan.ts
type Values = { readonly [index: ValueIndex]: ReadonlyCell<unknown> };

type Reader = (constructedRecord: ConstructedRecord) => ReadonlyCell<unknown>;

type FieldFn<TInput> = (input: TInput) => unknown;

type DisposableFieldFn<TInput> = (input: TInput) => ItemCleanupPair<unknown>;

export function readFields(selectionSet: SelectionSet): Reader;

function constructLatest(
  records: ReadonlyCell<unknown>,
  constructRecord: (record: unknown) => ItemCleanupPair<ConstructedRecord>,
  selectionSets: ReadonlyArray<Reader>,
): ItemCleanupPair<ReadonlyArray<ReadonlyCell<unknown>>>;
```

```ts
// libs/isograph-runtime/src/cell.ts
export function createCell<T>(initial: T): Cell<T>;

export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U>;
```

- `runPlan` runs the steps in order as today, so all fields on one record are constructed in one call, and each request is sent before a response arrives.
- Each value of a step is a cell. The cell of `readFields` holds the object of a selection set. When one of its values changes, it holds a new object, and every other key holds the value that it held before. The `data` of a step is this cell for the step's own selection set.
- The step of a field with `to` passes the cell that its function returned to `constructLatest`. A function that returned a plain record gives a cell that never changes. `constructLatest` runs the nested plan on the current record and returns one cell for each reader, which holds what that reader reads on the current record.
- For a later record, `constructLatest` first runs the nested plan on the new record, then sets the cell of each reader, and then runs the cleanup of the previous record. This is the order of `constructLatest` in the plugin today.
- The cleanup of the step ends the subscription to the cell of the function, cleans up the current record and then runs the cleanup of the function.

In the example, the age 12 reaches `data` in these steps.

1. The store sets its cell of the age of Makayla. The function of `Pet.age` returned a cell that maps this cell, and the step of `age` has subscribed to it.
2. The value of the step of `age` is the new record. The cell of `{ age, PetCard }` holds a new object with the `PetCard` of before.
3. The arms `Some`, `Ok` and `Ready` each give a new `{ kind, value }`, and the value of the step of `pet` is the last of them.
4. The `data` of `PetPage` holds a new object, and `useCell(data)` renders the component.

## Arms, lists, a nested `fn` and an opaque value

- The record of an enum does not change during one run of the nested plan, so only the arm of its variant constructs, as today. A record of another variant is a later record of the field, so `age` and `PetCard` of Makayla are constructed when `pet` becomes `Ready`.
- For a list, the nested plan runs on each item, and the reader gets one `ReadonlyArray` of the objects of the items. A change in one item gives a new array in which every other item is the object of before. A later list is a later record of the field.
- The plan of a nested `fn` runs as today. Its value is the last value of its steps, which is a cell after this change.
- The step of an opaque field puts the value that the function returned into a cell that never changes. The runtime does not subscribe to this value and does not read it, so the reader gets it as the function returned it, and `data` never changes because of it.

## Several changes together

`set` calls each listener before it returns ([store.ts](../../../crates/graphql_plugin/src/store.ts#L45-L48), [createCell.ts](../../../demos/presidents/src/data-layer/createCell.ts#L9-L12)), and `Cell` has no function that groups several calls of `set` ([cell.ts](../../../libs/isograph-runtime/src/cell.ts#L10-L12)). Each `set` therefore gives one new object in each `data` that contains the value.

- The GraphQL plugin writes the cells of one response one after the other ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L81-L104)). A `PetCard` whose `name`, `age` and `tagline` all change with one response gets three objects, and the first has the new `name` with the old `age` and `tagline`.
- Both demos use React 18.3.1 ([package.json](../../../demos/pets/package.json#L19-L20), [package.json](../../../demos/presidents/package.json#L17-L18)). It renders a change of `useSyncExternalStore` in a microtask, so the component renders once, with the third object. This statement comes from the source of `react-dom` and was not run.
- A function that subscribed to `data`, as `tabTitle` does ([tabTitle.ts](../../../demos/presidents/src/application/tabTitle.ts#L26)), receives all three objects.

## The stores

A store caches an error like any other value and knows nothing about results.

- The cell of the GraphQL store has `write` and no `writeError` or `clearError` ([store.ts](../../../crates/graphql_plugin/src/store.ts#L14-L23)). `fetch.ts` writes `Result.Err` with `write` where it calls `writeError` today, and it writes the pending value where it calls `clearError` ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L131-L157)).
- The response cache of the presidents demo forgets a failed request ([fetchCache.ts](../../../demos/presidents/src/data-layer/fetchCache.ts#L36)). [Not decided](#not-decided) asks whether it is such a store.

## What goes away

- In the GraphQL plugin, `constructLatest` moves into the runtime, and the halves `mergedSelectionSet` and `readerSelectionSet` of `read` go away, which are `readLink` and `readLinks` today. The function of every field maps the cell of the store, as `readScalar` does today. PR 1 removes the private `createCell` and `mapCell` of `store.ts`.
- In the presidents demo, `latestRecord` goes away, and `promisedRecords` if it still exists ([promisedRecord.ts](https://github.com/isographlabs/isograph/blob/55f1802affb2838b62e3a8e80dac2b8d0c41d5c7/demos/presidents/src/data-layer/promisedRecord.ts#L17-L30)). No function calls `applyDirectly`, so `Term.yearsInOffice` returns `years`. PR 1 removes `createCell.ts`.
- In both demos, no component calls a second `useCell` for a field with `to`, such as `useCell(president.fetch)`.
- The runtime no longer has `ConstructedField`, `applyDirectly`, `CheckedConstructedField` and `ConstructedOnRecord`.
- The test plugin no longer calls `applyDirectly` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L407-L418)).

## What changes in the plan, the syntax and the APIs

- In the execution plan, the function of a step returns a record or a cell of it, and a `Reader` returns a cell. Two more changes depend on [Not decided](#not-decided): how a step says that its function returns a cell, and how a step says that its record is a variant or a list.
- The iso syntax does not change, unless the owner chooses a directive for a function that returns a cell. The syntax for an opaque value is a later change.
- The API for authors of fields changes in the return type of the function of a field with `to` and in the type of `data`, which has no cell inside. The type of a `fn` and the export of `createCell` and `mapCell` are in [Not decided](#not-decided).
- The function of a field of a plugin follows the same contract. The trait `Plugin` does not change.

## The PRs

No PR changes a core library. `useCell` stays as it is, and the pagination hooks keep the signatures of [pagination-hooks-on-async-result.md](../../past/async-enum/pagination-hooks-on-async-result.md) if a call of a `fn` returns a cell.

1. `createCell` and `mapCell` are in `@isograph/runtime`. This PR is a behavior-preserving refactor. It depends on the decision about the export and on no other PR. It changes `libs/isograph-runtime/src/cell.ts` and `index.ts`, `crates/graphql_plugin/src/store.ts`, `demos/presidents/src/data-layer/createCell.ts` and the files that import it, and `local-updates.md`, `external-data-sources.md` and `refetching.md` in `docs-website/docs`.
2. The stores cache an error as a value. This PR depends on PR 4 of [async-enum-prs.md](./async-enum-prs.md) and on the decision about the first value of a cell. It changes `crates/graphql_plugin/src/store.ts` and `fetch.ts`, `demos/pets/test/graphqlStore.test.ts` and `graphqlRequest.test.ts`, and `docs-website/docs/plugins/graphql-reference.md`. It changes `demos/presidents/src/data-layer/fetchCache.ts` if the response cache is such a store.
3. A variant and the items of a list are kinds of steps. This PR is a behavior-preserving refactor that changes the execution plan. It exists only with the first option of the decision about these steps, and it depends on the decision about lists. It changes `libs/isograph-runtime/src/executionPlan.ts`, `index.ts` and `test/executionPlan.test.ts`, `crates/typescript_artifacts/src/generated_plan.rs` and `imports.rs`, and the generated files of both demos and of the fixtures in `crates/isograph_cli/tests`.
4. The function of a field returns its record or a cell, and the runtime builds `data`. This PR depends on PRs 1 and 3 if they exist, on all PRs of [async-enum-prs.md](./async-enum-prs.md), and on the decisions about a returned cell, opaque fields, what is kept and a call of a `fn`. The contract changes for all fields together, so the PR changes these files.
   - `libs/isograph-runtime/src/executionPlan.ts`, `isoTypes.ts` and `index.ts`, with `test/executionPlan.test.ts` and `test/isoTypes.test.ts`.
   - `crates/typescript_artifacts/src/iso.rs`, `output_type.rs`, `param_type.rs`, `loadable.rs`, `imports.rs`, `generated_names.rs` and `lib.rs`, with `tests/generate_artifacts.rs`.
   - `crates/graphql_plugin/src/store.ts`, `crates/isograph_test_plugin/src/lib.rs`, and the seven `page.ts` files of the fixtures `crates/isograph_cli/tests/fixtures/compile/graphql-*` that call `applyDirectly` or return a `ConstructedField`.
   - `data-layer/fields.ts` and `data-layer/latestRecord.ts` in `demos/presidents/src`, and the components and pages there that call a second `useCell`.
   - `HomePage.tsx`, `PetCard.tsx`, `PetDetails.tsx` and `PetPage.tsx` in `demos/pets/src`.
   - The tests and the generated files of both demos.
   - `design-docs/mental-model.md`, `fields.md`, `match.md`, `isograph-rules.md`, `external-data-sources.md`, `how-isograph-works/runtime.md`, `how-isograph-works/babel-plugin.md`, `plugins/plugin-api.md` and `plugins/writing-a-plugin.md` in `docs-website/docs`.

## The differences from upstream

- Upstream reads the whole selection set of a fragment again from the store after each write, for each fragment that read a written record ([subscribe.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/subscribe.ts#L63-L162), [read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L59-L129)). Here the step of the changed field sets its cell, and only the objects above it are built again. The reason is that the runtime has no store. The function of a field is the only source of its value.
- Upstream calls the function of a client field again at each read ([read.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/read.ts#L567-L600)). Here it runs once for each construction. The reason is that a function can send a request or create a cell.
- Upstream keeps the unchanged parts by comparing the old object and the new one along the reader AST ([areEqualWithDeepComparison.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/areEqualWithDeepComparison.ts#L55-L121)). Here an unchanged part is not built again, so nothing is compared.
- Upstream calls `callSubscriptions` once for one response, so one response gives a component one new object ([makeNetworkRequest.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/makeNetworkRequest.ts#L253-L271)). Here each written field gives one. There is no reason yet, and [Not decided](#not-decided) has the options.
- Upstream keeps the component of a fragment in a cache under its record, field and variables, so a read after a change returns the same function ([componentCache.ts](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/componentCache.ts#L7-L27)). Here a later record constructs its fields again. The decision about what is kept says whether the component below it is a new function.

## Not decided

- How does the runtime know that a function returned a cell?
  - The runtime tests the returned value for `subscribe`. Nothing else changes. The runtime then treats a record with a member `subscribe` as a cell.
  - The declaration says it with a directive, as `@disposable` says that the function returns a pair. The iso syntax gets the directive, and the step says it as the kinds with `Disposable` do today ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L42-L65)).
- Which fields are opaque before a syntax for it exists?
  - Every field without `to` is opaque, as its step is today. `zoom`, `isFavorite` and every component stay as they are, and the runtime subscribes to a returned cell only for a field with `to`.
  - No field is opaque until the syntax exists, and the runtime also subscribes to a cell that a field without `to` returns. The type that the reader gets is then the type in the cell, which only TypeScript knows.
- Does a component that reads an opaque cell call a second `useCell`? `ZoomControls`, `NameplateControls` ([NameplateControls.tsx](../../../demos/presidents/src/application/components/NameplateControls.tsx#L14-L21)) and `Portrait` ([Portrait.tsx](../../../demos/presidents/src/application/components/Portrait.tsx#L22-L23)) do today.
  - It does. The rule of one `useCell` holds for the values that are not opaque.
  - It does not. The cell, its value and the function that sets it are three fields. An opaque field returns the cell, a second field selects it and returns it with a `to`, and a third selects it and returns `set`. The component then reads the number from `data`.
- What is kept when a later record arrives?
  - Nothing is kept, as in `constructLatest` today. A list that gets one more pet constructs every pet again. Each `PetCard` is then a new function, so React mounts it again, and a cell such as the one of `zoom` is created again with its first value.
  - The runtime compares the old record and the new one. An enum with the same `kind` keeps its arm and compares the payload, and a list keeps its items. This needs a rule for when two records or two items are the same, by `Object.is`, by the `@id` key or by position, and the plan has to say it.
- What does a call of a `fn` return, top-level or nested?
  - It returns `ItemCleanupPair<ReadonlyCell<T>>`. The type of every `fn` changes, and a component that shows the result of a nested `fn` calls `useCell` on it. The pagination hooks of [pagination-hooks-on-async-result.md](../../past/async-enum/pagination-hooks-on-async-result.md) take this type.
  - It returns `ItemCleanupPair<T>` with the value at the call. A later value does not reach the caller, so `loadFacts: fn() => { name, funFact, birthplace }` has to select a component, whose `data` is a cell, and the pagination hooks get no later value.
- Can several calls of `set` give one object?
  - They cannot. The section above says what follows.
  - The cell API gets a function that runs several calls of `set` and calls the listeners afterwards, and `fetch.ts` writes a response inside it. This changes what `subscribe` guarantees, and a cell that does not come from `createCell` of the runtime, such as the one of `createLocalStorage` ([storage.ts](../../../libs/isograph-runtime/src/storage.ts#L18-L51)), is not in the group.
- How does a step say that its record is a variant or a list? The function of such a step cannot say it any more, because a function returns one record. The answer also depends on the decision about lists in [async-enum-prs.md](./async-enum-prs.md). Its first option, `field<T> Array<T>.items to T`, does not fit this design, because that function returns many records for the type `T`.
  - The plan gets a kind of step for a variant and one for the items of a list.
  - `selectVariant` and `selectListMember` stay functions, with a contract inside the runtime that an author cannot use.
- What does a cell of the GraphQL store hold before its first write, if the store knows nothing about results?
  - The store knows `Async`, and a new cell holds `Async.Pending`.
  - `cell` takes the first value as an argument, and the function of the field passes `Async.Pending`.
- Is the response cache of the presidents demo a store in this sense? If it keeps a failed response, "Try again" gets the same error, which adds to the open point about `retry` in [presidents-requests-as-async-result.md](./presidents-requests-as-async-result.md).
- Does `@isograph/runtime` export `createCell` and `mapCell`? Without the export, the runtime, the plugin and the demo each keep their own.
