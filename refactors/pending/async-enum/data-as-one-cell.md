# The `data` of every field is one cell

This change makes the executor of the execution plan give every field a `data` that is one `ReadonlyCell` of a plain object, and that holds a new object when a value in the field's selection set changes. Most of the change is in `libs/isograph-runtime/src/executionPlan.ts` and `cell.ts`. The generated plans change in three places: the step of a field that returns no cell, the steps of a `match` and of a list, and the last step of a `fn`. Nothing here is built, and no part of it has run.

## The example

```text
field Root.favoritePet to Pet
field Pet.name to Async<Result<String>>
field Pet.age to Async<Result<Number>>
```

```tsx
export const HomePage = iso(`
  field Root.HomePage => {
    favoritePet {
      name
      PetCard
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const { favoritePet } = useCell(data);
    // favoritePet: { name: Async<Result<string>>; PetCard: … }
    return <favoritePet.PetCard />;
  };
});

export const PetCard = iso(`
  field Pet.PetCard => {
    name
    age
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const { name, age } = useCell(data);
    // name: Async<Result<string>>, age: Async<Result<number>>
    return <Card name={name} age={age} />;
  };
});
```

The function of `Root.favoritePet` returns a cell of the record of a pet, because the favorite pet can change. It holds the record of Makayla first.

## The plan of the example

The compiler generates two plans for this example. They are shown without their arguments and casts, as the compiler generates them today.

```ts
// the plan that runs on the record of Root
steps: [
  /* 0 */ { kind: 'ConstructField', field: Root__favoritePet, data: null, nested: () => petPlan },
  /* 1 */ { kind: 'ConstructOpaqueField', field: Root__HomePage,
            data: [{ alias: 'favoritePet', valueIndex: 0 }] },
]

// petPlan, which runs on the record of one pet
steps: [
  /* 0 */ { kind: 'ConstructField', field: Pet__name, data: null, nested: wholeRecord },
  /* 1 */ { kind: 'ConstructField', field: Pet__age, data: null, nested: wholeRecord },
  /* 2 */ { kind: 'ConstructOpaqueField', field: Pet__PetCard,
            data: [{ alias: 'name', valueIndex: 0 }, { alias: 'age', valueIndex: 1 }] },
],
selectionSets: [
  readFields([{ alias: 'name', valueIndex: 0 }, { alias: 'PetCard', valueIndex: 2 }]),
],
```

- `runPlan` runs the steps of one plan in order on one record. Each step appends its result to the array `values` of that run, and `valueIndex` is a position in this array ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L319-L385)).
- A selection set is a list of `{ alias, valueIndex }`. A plan has one in the `data` of a step, which is what the function of that field receives, and in `selectionSets` of a nested plan, which is what the parent reads on each record.
- `selectionData(selectionSet, values)` builds the object `{ alias: values[valueIndex] }` for both ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L486-L495)).
- A field with `to` has a nested plan. Its step runs `steps` of that plan on the record of the field, and appends one value for each entry of `selectionSets`. `wholeRecord` is the nested plan without steps whose one entry gives the record itself.

## What the executor does today

- Each entry of `values` is a plain value, or a cell that the function of a field returned.
- `data` is a constant cell around the object of `selectionData`, which is built once ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L348-L352)). A value that changes is therefore a cell inside that object, and the component calls `useCell` on it.
- The function of a field with `to` returns a `ConstructedField`, which decides on which records the nested plan runs.

## What the executor does after this change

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

// libs/isograph-runtime/src/executionPlan.ts
type ConstructedRecord = {
  readonly values: Values;
  /** The entries of `values` that are cells. */
  readonly cells: ReadonlySet<ValueIndex>;
  readonly record: unknown;
};

type Reader = (constructedRecord: ConstructedRecord) => ReadonlyCell<unknown>;

function selectionData(
  selectionSet: SelectionSet,
  values: Values,
  cells: ReadonlySet<ValueIndex>,
): ReadonlyCell<SelectionData>;

function constructLatest(
  records: ReadonlyCell<unknown>,
  constructRecord: (record: unknown) => ItemCleanupPair<ConstructedRecord>,
): ItemCleanupPair<ReadonlyCell<ConstructedRecord>>;
```

1. The kind of a step says whether its entry of `values` is a cell. The executor never looks at a returned value to find out. An entry is a plain value if the field has the directive of [What the function of a field returns](#what-the-function-of-a-field-returns) and no nested plan, and if it is the function of a nested `fn`. Every other entry is a cell. `runPlan` adds the index of each cell to `cells`. A value that cannot change, such as a component, is never put into a cell.
2. `selectionData` returns a cell and no longer an object. `getUnsafe` builds the object from `values[valueIndex].getUnsafe()` for an index in `cells` and from `values[valueIndex]` for any other, and returns the same object until one of the cells has changed. `subscribe` subscribes to the cells in the list and calls `onChange` with a new object when one of them changes. For a list without a cell, it returns a constant cell. It is derived in the way of `mapCell` of the GraphQL plugin today ([mapCell.ts](../../../crates/graphql_plugin/src/mapCell.ts)): it holds no subscription until a caller subscribes.
3. The `data` of a step is `selectionData(step.data, values, cells)`. The constant cell around it goes away.
4. The step of a field with the directive calls the function and gets the record. If the step has a nested plan, it runs it once on that record and appends the cell that each `read` in `nested.selectionSets` gives. If it has none, it appends the record. This is what a `ConstructOpaqueField` step does today.
5. The step of any other field calls the function and gets a cell of the field's record. It calls `constructLatest` with that cell and with `(record) => runPlan(nested.steps, …, record)`. For each `read` in `nested.selectionSets`, it appends `flatMapCell(constructed, read)`.
6. `constructLatest` runs `constructRecord` on the current record and holds the result in a cell. It subscribes to `records` at once. For a later record, it runs `constructRecord` on the new record, sets its cell, and then runs the cleanup of the previous record. Its cleanup ends the subscription and cleans up the current record. This is `constructLatest` of the GraphQL plugin today, which moves into the runtime ([constructLatest.ts](../../../crates/graphql_plugin/src/constructLatest.ts)).
7. `readFields(selectionSet)` is `({ values, cells }) => selectionData(selectionSet, values, cells)`, and `readRecord` is `({ record }) => createConstantCell(record)`. Both return the same cell for the same constructed record.
8. `flatMapCell(cell, f)` holds what the cell `f(cell.getUnsafe())` holds. It changes when that inner cell changes, and when `cell` changes.

## The example, step by step

`runPlan` runs the first plan on the record of Root.

1. Step 0 calls the function of `Root.favoritePet` and gets the cell F, which holds the record of Makayla. `constructLatest` runs `petPlan` on that record:
   1. Step 0 calls the function of `Pet.name` and gets the cell N. Value 0 of this run holds what N holds.
   2. Step 1 does the same for `Pet.age` with the cell A. Value 1 holds what A holds.
   3. Step 2 gets `data = selectionData([name: 0, age: 1], values)`. This is the `data` of `PetCard`, a cell of `{ name, age }`. The function returns the component, and value 2 is that component.
2. The entry of `selectionSets` gives `selectionData([name: 0, PetCard: 2], values)` on this run, a cell P of `{ name, PetCard }`. Value 0 of the first plan is `flatMapCell(constructed, read)`, which holds what P holds.
3. Step 1 gets `data = selectionData([favoritePet: 0], values)`. This is the `data` of `HomePage`, a cell of `{ favoritePet: { name, PetCard } }`.

Three changes:

- The store sets A to the age 12. The `data` of `PetCard` lists value 1, so it holds a new `{ name, age }`, and `PetCard` renders. P does not list value 1, so the `data` of `HomePage` does not change.
- The store sets N. The `data` of `PetCard` holds a new object. P lists value 0, so P holds a new `{ name, PetCard }`, value 0 of the first plan changes, and the `data` of `HomePage` holds a new object. Both components render.
- F holds the record of Mimi. `constructLatest` runs `petPlan` on it, which gives new cells and a new `PetCard`. Value 0 of the first plan holds what the P of Mimi holds, and the `data` of `HomePage` holds a new object. Then the run on the record of Makayla is cleaned up.

## What the function of a field returns

Every field declares `to T`. The declaration says two things that do not depend on each other, and the step in the plan has a kind for each case, as it has for `@disposable` today.

- Whether the function returns a cell. The function of a field with `to T` returns a `ReadonlyCell<T>`. With a directive that says that the value never changes, it returns a `T`.
- How far into `T` the executor acts. It acts on the enums and lists of `T`, and on nothing inside an opaque part, which [opaque-wrapper.md](./opaque-wrapper.md) declares.

A component is a field with an opaque type and the directive: its function returns the component, and no cell is made. `President.zoom` is the same: its `T` is an opaque cell that a component writes to, and the function returns that cell as its `T`. A field without `to`, as the example and the code have it today, is this case, and its step is the `ConstructOpaqueField` step.

The function returns a pair with a cleanup if the field is `@disposable`. The function runs once for each run of its plan. `ConstructedField`, `applyDirectly`, `CheckedConstructedField` and `ConstructedOnRecord` go away.

- A function that computes from its `data` returns `mapCell(data, …)`, because `data.getUnsafe()` gives only the object at that moment.
- An opaque entity such as `String` or a project's `entity ResponseCache` is where the executor ends. It acts on the enums and lists of the declared type and on nothing inside the entity.

## An arm of a `match` and a list

Today an arm of a `match` is a step whose function is `selectVariant`, and a list member is a step whose function is `selectListMember`. Both return a `ConstructedField`, which says that the nested plan runs on no record, or on each item. A function that returns one record cannot say this. Step 5 therefore covers only a field with exactly one record, and [Not decided](#not-decided) has the options for the other two. With either option:

- Only the arm of the current variant is constructed. A record of another variant is a later record, as in step 6.
- The nested plan runs on each item of a list, and the parent reads one cell of a `ReadonlyArray`. A change in one item gives a new array in which every other item is the object of before.
- `readMatch` takes the first arm whose value is not `null` today ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L260-L270)). The value of an arm is a cell after this change, and a cell is never `null`. `readMatch` therefore returns a cell that holds `{ kind, value }` of the arm whose cell holds a value that is not `null`.

## The value of a `fn`

The last step of a `fn` is generated as a step with the selection set `[{ alias: 'value', valueIndex }]` and the function `(input) => input.data.getUnsafe().value` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L363-L392)). `execute` returns what this step appended. After this change, that function would read `data` once, and the caller would never get a later value. This step goes away, and [Not decided](#not-decided) has the options for how `execute` gets the value.

## Several changes together

`set` calls each listener before it returns, and the GraphQL plugin writes the cells of one response one after the other ([fetch.ts](../../../crates/graphql_plugin/src/fetch.ts#L81-L104)). A `PetCard` whose `name` and `age` change with one response gets two objects. React renders once, with the second. A function that subscribed to `data` itself receives both.

## The stores

A store caches an error like any other value and knows nothing about results. The cell of the GraphQL store has `write` and no `writeError` or `clearError`. `fetch.ts` writes `Result.Err` with `write`.

## The PRs

No PR changes a core library.

1. `createCell`, `mapCell` and `flatMapCell` are in `@isograph/runtime`. This PR is a behavior-preserving addition.
2. The stores cache an error as a value. This PR depends on PR 4 of [async-enum-prs.md](./async-enum-prs.md).
3. The executor does steps 1 to 8. The function of every field changes with it, in the GraphQL plugin, the test plugin and both demos, and `typescript_artifacts` writes the new types. This PR depends on all PRs of [async-enum-prs.md](./async-enum-prs.md) and on the five blocking decisions below.

## The differences from upstream

- Upstream reads the whole selection set of a fragment again from the store after each write. Here only the cells that list the changed value change, because the runtime has no store.
- Upstream calls the function of a client field again at each read. Here it runs once for each run of its plan, because a function can send a request or create a cell.
- Upstream calls its subscribers once for one response. Here each written field gives one new object.
- Upstream keeps the component of a fragment in a cache, so a read after a change returns the same function. Here a later record runs its plan again.

## Not decided

These five block PR 3:

- How does a step say that its nested plan runs on a variant or on each item of a list? The plan gets a kind of step for each, or `selectVariant` and `selectListMember` stay functions that return a `ConstructedField` which only the runtime uses. With the second, the executor has to know which functions return a `ConstructedField` and which return a cell, and the plan has to say that too.
- What is the directive that says that the value of a field with `to` never changes? It needs a name. The alternative is a wrapper in the type after `to`, such as `to Cell<T>` for a function that returns a cell, with `to T` for one that returns a `T`.
- Does `constructLatest` run the nested plan again if the cell of the record holds the same record again? `mapCell(data, ({ favoritePet }) => favoritePet)` sends the same pet again when another field of `data` changed. Step 6 then runs the plan again, and each component below is a new function, which React mounts again. With a check by `Object.is` in `constructLatest`, it does nothing for the same record.
- How does `execute` get the value of a `fn`?
  - The plan of a `fn` says which entry of `values` is its value, and `execute` returns that entry. It is a cell if the entry is one. `fn() => { age }` then returns a cell, and `fn() => HomePage` returns the component, because the entry of a component is a plain value.
  - The last step stays, and its function returns `mapCell(input.data, ({ value }) => value)`. Every `fn` then returns a cell, and an entrypoint calls `useCell` on it to get its component.
- What is the type of a call of a `fn`? It follows from the item above: `ItemCleanupPair<ReadonlyCell<T>>` or `ItemCleanupPair<T>` by the kind of the entry, or `ItemCleanupPair<ReadonlyCell<T>>` for every `fn`.

These do not block it:

- What is kept when a later list arrives? Step 6 keeps nothing, so a list that gets one more pet runs the nested plan on every pet again, and React mounts each `PetCard` again. Keeping needs a rule for when two items are the same: `Object.is`, the `@id` key or the position.
- What does a component field write after `to`? The example has none, as the code today.
- Can several calls of `set` give one object? That needs a function in the cell API that groups them.
- What does a cell of the GraphQL store hold before its first write? The store knows `Async.Pending`, or `cell` takes the first value as an argument.
- Is the response cache of the presidents demo a store in this sense? If it keeps a failed response, "Try again" gets the same error.
