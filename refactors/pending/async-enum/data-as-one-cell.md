# The cell functions of the runtime, and `data` without a cell around it

These three PRs put the functions that create and derive a cell into `@isograph/runtime`, make the stores cache an error as a value, and remove the constant cell that the executor puts around `data`. They are the run-time parts below [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md), which has the rule for the cells that a reader gets, the function that builds the cell of a block, and the differences from upstream. This doc has no example with an `Array`, and it states no rule for a type that has a `Cell` and an `Array`. Nothing in this doc is built, and nothing has run.

## The example

```tsx
// Pet.name: Cell<Async<Result<String>>>
// Pet.age: Cell<Async<Result<Number>>>
// data: ReadonlyCell<Async<Result<{ readonly age: number; readonly name: string }>>>
export const PetCard = iso(`
  field Pet.PetCard => Cell* Async(*await) Result(*catch) {
    *catch *await name
    *catch *await age
  }
`)(({ data }) => …);
```

## The cell functions

```ts
// libs/isograph-runtime/src/cell.ts
export function createCell<T>(initial: T): Cell<T>;
export function mapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U>;
export function flatMapCell<T, U>(
  cell: ReadonlyCell<T>,
  f: (value: T) => ReadonlyCell<U>,
): ReadonlyCell<U>;
export function collectCells<T>(
  cells: ReadonlyArray<ReadonlyCell<T>>,
): ReadonlyCell<ReadonlyArray<T>>;

// crates/graphql_plugin/src/constructLatest.ts
export function constructLatest<T, C>(
  cell: ReadonlyCell<T>,
  construct: (value: T) => ItemCleanupPair<C>,
): ItemCleanupPair<ReadonlyCell<C>>;
```

- `createCell(initial)` returns a cell that holds `initial`. `set` stores the next value and then calls each listener that was subscribed when `set` began and is still subscribed at its turn. It exists as `createWritableCell` in the GraphQL plugin ([createWritableCell.ts](../../../crates/graphql_plugin/src/createWritableCell.ts#L3-L21)) and as `createCell` in the presidents demo. PR 1 moves it.
- `createConstantCell(value)` returns a cell that always holds `value`, and whose `subscribe` never calls its listener. It exists in the runtime ([cell.ts](../../../libs/isograph-runtime/src/cell.ts#L14-L19)), and `removeLayers` calls it for a block that collects no cell.
- `mapCell(cell, f)` returns a cell that holds `f` of the value of `cell`. It subscribes to `cell` only while a caller is subscribed to it, and `f` runs once for each value of `cell`. It exists in the GraphQL plugin ([mapCell.ts](../../../crates/graphql_plugin/src/mapCell.ts#L6-L24)). PR 1 moves it.
- `flatMapCell(cell, f)` returns a cell that holds what the cell `f(value)` holds, for the current value of `cell`. It subscribes to `cell` and to that inner cell only while a caller is subscribed to it. When `cell` holds a new value, it calls `f` once, subscribes to the new inner cell, ends the subscription to the previous one, and then calls each listener. It is new.
- `collectCells(cells)` returns a cell that holds the array of what the cells hold, in their order. It subscribes to the cells only while a caller is subscribed to it. Each `set` of one cell gives a new array and one call of each listener. It is new.
- `getUnsafe` of each derived cell returns the same value until a cell that it reads holds another value, because `useCell` passes `getUnsafe` to `useSyncExternalStore` ([index.ts](../../../libs/isograph-react/src/index.ts#L12-L26)).
- `flatMapCell` and `collectCells` land with their first caller, which is `removeLayers` in the PR of [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md).
- `constructLatest(cell, construct)` returns a cell that holds what `construct` returned for the latest value of `cell`, and a cleanup. It subscribes to `cell` at once. For a later value, it calls `construct`, sets its cell, and then runs the cleanup of the previous value. It exists in the GraphQL plugin ([constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts#L9-L28)) and stays there. `latestRecord` of the presidents demo has the same code ([latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts#L35-L55)).

## A record inside a cell

`Root.favoritePet` has the type `Cell<Pet>`, and a reader selects `favoritePet { name }`. The function of the field returns a `ConstructedField` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L180-L188)), as the function of each field of the GraphQL plugin does today ([readField.ts](../../../crates/graphql_plugin/src/readField.ts#L11-L24)). The built `Cell` type demands a `ConstructedField<ReadonlyCell<Pet>>` from the function of a field with `to Cell<Pet>`, whose record is the cell and not the record inside it. The question of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md#decisions-needed-before-the-build) about what such a function returns decides whether this section holds as written.

- `mergedSelectionSet` is `constructLatest(cell, construct)`. The executor passes a `construct` that runs the nested plan on one record, so the plan runs on the record of Makayla, and again on the record of Mimi when the cell holds Mimi. The run on Makayla is then cleaned up.
- `readerSelectionSet` is `mapCell(constructed, read)`. Each reader gets a `ReadonlyCell<{ readonly name: … }>`, which is the `Cell` of the declared type around the object of the braces.
- A block that removes this `Cell` collects that cell like the cell of a field without braces. The executor does not call `constructLatest`, and no PR of this doc changes a `ConstructedField`.

## `data` has no cell around it

`runPlan` builds the object of a selection set with `selectionData` and puts it into `createConstantCell` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L349-L353)). A value that changes is a cell inside that object, so `PetCard` calls `useCell` on `data` and then on each field ([PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L13-L16)). PR 3 passes the object itself.

- `FieldInput.data` becomes a `SelectionData | null` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L151-L156)). The `data` of a field is a `ReadonlyCell` only if `Cell` stands first in front of its selection set, and `removeLayers` builds that cell.
- `returnData` returns `data` in place of `data.getUnsafe()` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L250-L254)). That is the object that it returns today, so the step of an aliased selection set and every generated plan stay as they are.
- `param_type.rs` writes the object of the selection set as the type of `data`, without `ReadonlyCell` ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L59)).
- `runPlan` is the only caller of `createConstantCell`. PR 3 deletes the function if `removeLayers` has not landed.
- The functions of 22 fields read `data` through a cell and change. These are `HomePage`, `PetCard`, `PetDetails` and `PetPage` in `demos/pets`, and 18 fields in `demos/presidents`. `President.tabTitle` subscribes to `data` ([tabTitle.ts](../../../demos/presidents/src/application/tabTitle.ts#L18-L27)), and its listener is never called today.
- In `PetCard` without a block, `useCell(data)` goes away, and `useCell(pet.name)` becomes `useCell(data.name)`.

## The plan of the example

This is the plan that the compiler generates today for the selections of the example without the items in front and the entries. It is shown without arguments and casts.

```ts
// petPlan, which runs on the record of one pet
steps: [
  /* 0 */ { kind: 'ConstructField', field: Pet__age, data: null, nested: wholeRecord },
  /* 1 */ { kind: 'ConstructField', field: Pet__name, data: null, nested: wholeRecord },
  /* 2 */ { kind: 'ConstructOpaqueField', field: Pet__PetCard, data: [{ alias: 'age', valueIndex: 0 }, { alias: 'name', valueIndex: 1 }] },
],
```

PR 3 changes no part of it. Values 0 and 1 are the cells A and N of `age` and `name`, and step 2 gets `{ age: A, name: N }` as `data`, with no cell around it. With the block of the example, steps 0 and 1 and the `data` of step 2 stay, and the `field` of step 2 is `removeLayers(petCardBlock, Pet__PetCard)`. PR 5 of track B generates it, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#run-time) says how `removeLayers` reads the block.

```ts
const result = { kind: 'Removed', block: 0, index: 2, payload: null };
const asyncResult = { kind: 'Removed', block: 0, index: 1, payload: result };
const cell = { kind: 'Removed', block: 0, index: 0, payload: asyncResult };
const petCardBlock = {
  enums: ['Cell', 'Async.Ready', 'Result.Ok'],
  selections: [
    { alias: 'age', layers: cell },
    { alias: 'name', layers: cell },
  ],
};
```

## The stores

A store caches an error like any other value and knows nothing about results. The cell of the GraphQL store has `write`, `writeError` and `clearError` today ([store.ts](../../../crates/graphql_plugin/src/store.ts#L8-L16)). After PR 2 it has only `write`, which takes the `Result` that the cell then holds, and `fetch.ts` writes `Result.Err` with it.

## The PRs

No PR changes a core library, and the three land in any order.

1. `createCell` and `mapCell` are in `@isograph/runtime`. [pr-cell-functions-in-runtime.md](./pr-cell-functions-in-runtime.md) has its description. It is a behavior-preserving addition.
2. The stores cache an error as a value. [pr-stores-cache-an-error.md](./pr-stores-cache-an-error.md) has its description. It depends on PR 4 of [async-enum-prs.md](./async-enum-prs.md).
3. `data` has no cell around it. [pr-data-without-a-constant-cell.md](./pr-data-without-a-constant-cell.md) has its description and the list of its files. It changes the type of `data` for every author, so the owner approves it.

## Not decided

No item blocks a PR of this doc.

- Does `constructLatest` run the nested plan again if its cell holds the same record again? It does today. With a check by `Object.is`, it does nothing for the same record, and the components below keep their state.
- Can several calls of `set` give a block one value? A response that writes `name` and `age` gives the `data` of the example two values. That needs a function in the cell API that groups them.
- What does a cell of the GraphQL store hold before its first write? The store knows `Async.Pending`, or the function that creates the cell takes the first value as an argument.
- Is the response cache of the presidents demo a store in this sense? If it keeps a failed response, "Try again" gets the same error.
- Does a function return the cell itself where its type has a `Cell` around a record, so that the executor calls `constructLatest` and `ConstructedField` goes away? The PR of [pr-fields-declare-cell.md](./pr-fields-declare-cell.md) meets it first, because `iso` demands a `ConstructedField<ReadonlyCell<…>>` from the function of a field that declares `to Cell<…>`. [declared-type-of-a-field.md](./declared-type-of-a-field.md#not-decided) has the TypeScript question that it depends on.
- Does `constructLatest` move into the runtime, so that the GraphQL plugin and the presidents demo share it? No PR of this doc moves it.
- Not active, because it concerns a list: what is kept when a cell holds a later list? `constructLatest` keeps nothing, so the nested plan runs on every item again.
- Not active, because it concerns a list: how does a step say that its nested plan runs on each item of a list? [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md#decisions-needed-before-the-build) has this question.
