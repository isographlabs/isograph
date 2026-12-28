# Stores

An environment provides a store. The store receives each call that constructs a field on a record, and decides whether the function of the field runs. `data` is always a cell. The stores differ in what they keep for a record: the no-op store keeps nothing, the get-or-create store keeps the values of its fields, and the Pico store also keeps the members of the record, which later data can change. The code of a field is the same for every store.

## The model

```ts
export const Header = iso(`
  field President.Header { name }
`)(({ self, data }) => {
  log('constructing', `President(${self}).Header`);
  return function Header() {
    const { name } = useCell(data);
    return <h1>{name}</h1>;
  };
});
```

- The members of a struct are fields. Nobody writes a function for them.
- A member of the type `Array<X>` applies its selection set to each item.
- `self` is the ID of the record, which is the value of its `@id` key. A record without an ID is its own `self`: a `String`, a wrapper struct, a list, an enum value or a struct without `@id`. The `self` of `Root` is `null`.
- The function of `field<T> T.foo` receives the record itself as `self`, also when the record has an ID. The type of `self` is `unknown`.
- A function that needs members of a record with an ID selects them and reads them from `data`.
- `self` never changes. Everything that can change is in `data`, which is one cell for the whole selection set of the field.
- A side effect belongs in a field with `@disposable`. Its function starts it, and its cleanup ends it. No component needs `useEffect` for it.

`subscribe` of a cell returns the current value and calls `onChange` with each later one. `getUnsafe` returns the current value without subscribing, so its caller can miss a change.

The environment is the first argument of a top-level `fn`. A `fn` inside a field uses the store of its page.

## How cells combine

1. Each field on a record has a cell. The cell of a field without `to` never changes. Its value is what the function returned, also if that is a cell of the author, such as `isFavorite`. Only a member and a field with `to` can get another value.
2. A selection set combines the cells of its selections into one cell with one object. There is a new object only if one of the selected values is another value by `Object.is`. This cell is the `data` of a field or the result of a `fn`.
3. A selection set on a field with `to` follows the record of the field. For the same record, nothing is constructed. For another record, the runtime constructs the selection on it, switches to it, and then cleans up the old one. Two records are the same if their IDs are the same, or the records themselves if they have no ID.
4. The function of a field runs once for a record and its arguments. `applyCell(data, f)` makes `f(object)` the record of the field, for each object of `data`. `f` is pure and can run again.
5. A change ends at a subscriber: a component, a field with a side effect, or the caller of a `fn`.
6. A write has two parts. First everything is brought up to date, where a switch waits for the switches that it depends on. Then each subscriber whose value changed is called once. A response is one write. A write in `onChange` is a write of its own.

For example, `Term.Card` selects `start` and `yearsInOffice`, and a page shows the Card of Taft, 1909 to 1913:

- A response changes `start` to 1908. `yearsInOffice` switches to another text. Then Card gets one object, `{ start: 1908, yearsInOffice: '1908–1913' }`. No function of a field on Taft runs again, and the component keeps its state.
- The same response again changes nothing, and no subscriber is called.
- The page gets the term of Wilson. The runtime constructs his Card, switches, and cleans up the Card of Taft. The page gets one object.

Rule 2 is a derived node of Pico, and rule 3 is its join. The first two stores never write, so each cell has one value there. Only the Pico store has code for a change.

```ts
// from libs/isograph-runtime/src/cell.ts, after
declare const dataCellBrand: unique symbol;
/** The type of `data`. Only the runtime creates one. */
export type DataCell<T> = ReadonlyCell<T> & { readonly [dataCellBrand]: true };
// from libs/isograph-runtime/src/executionPlan.ts, after
export const applyCell = <T, R>(data: DataCell<T>, recordOf: (value: T) => R): ReturnType<typeof applyDirectly<R>> =>
  applyDirectly(recordOf(data.getUnsafe()));
// from demos/presidents/src/data-layer/fields.ts, the end of `yearsInOffice`, after
return applyCell(data, ({ start, end }) => (start === end ? String(start) : `${start}–${end}`));
// the type of a `fn`, after
(environment: Environment, ids: ReadonlyArray<PresidentId>) => ItemCleanupPair<ReadonlyCell<{ readonly terms: Terms }>>
```

## The three stores

- The no-op store shares nothing and changes nothing. Each call of a `fn` constructs everything, except the values that a `fn` in a selection set [captures](../../past/runtime/captured-values.md).
- The get-or-create store shares a value while something uses it. Two pages that select a field on one record with equal arguments get one value. After the last use has ended, it cleans up the value, immediately or after a time that the app chooses.
- The Pico store also replaces data. It has one node for each record and distinct selection set. A node lists the nodes that it reads when it is created.

The Presidents demo starts with the no-op store. A checkbox "Keep what a page constructed for 30 seconds", next to the one of the fetch cache, gives the pages that open next `createGetOrCreateStore({ keepUnusedForMs: 30_000 })`. Each time it is turned on, it starts with an empty store.

## How a step finds its value

A store finds the value of a field by the record, the field and the arguments. Each of the four steps `Construct…` gets the property `identity: FieldIdentity | null`:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/** `name` is the parent and the name of the field. `equal` has the comparison of each entry of `args`, in order. */
type FieldIdentity = { readonly name: string; readonly equal: ReadonlyArray<Equal<never>> };
// generated by crates/typescript_artifacts/src/execution_plan.rs, after
{ kind: 'ConstructDisposableField', field: Root__neighbor__resolver, identity: { name: 'Root.neighbor', equal: [Object.is, equalNeighbor] }, selfKey: null, args: [/* two pairs */], data: null, nested: record_plan__d41b07b674d733de },
```

The runtime asks the store exactly when `identity` is not `null`. The planner decides it and stores the text of `written_field_name` in `ExecutionPlanStep.identity: Option<WrittenFieldName>`:

- A field with a function of the author has an identity if neither the field nor its parent has a type parameter. The name then states the type of the record: `Term.Card` with the ID 26 is not `Invoice.Card` with the ID 26, and `Page<Number>.sum` is not `Page<String>.sum`. Upstream uses the type, the ID, the field and the variables too (`libs/isograph-react/src/core/FragmentReference.ts:75`).
- A field with a type parameter has `identity: null`, and each page constructs it. One plan of `field<T> Page<T>.Title` runs on a `Page<Term>` and on a `Page<President>`, so its step cannot state the type of the record. With an identity, `draft<TermId>(5)` and `draft<Year>(5)` of `field Root.draft<T>(initial: T)` would share one value.
- A step that only reads another value of its page has `identity: null`: a member of a struct, a variant, the object of a selection set, and a field that takes its record out of the value of the step beside it. Its result belongs to this page. The step that it reads can have an identity. For example, a request whose text depends on the page is a step of its own, with the text and the variables as `args`.
- The step of a `fn` has no `identity`. Each page has its own function, and the fields in its plan ask the store.

What the store holds is what the function returns, without the pair of a `@disposable` field. For a field with `to`, this is the `ConstructedField`, before `mergedSelectionSet`. Each page calls `mergedSelectionSet` on it with its own nested plan, and the result belongs to the page.

## What `mergedSelectionSet` must respect

`mergedSelectionSet` is called once for each use of the field, at any time between the function of the field and its cleanup, also after the response has arrived.

- Each call calls `constructRecord` once for each record and returns its own result and cleanup. The cleanup ends only what this call constructed.
- After this cleanup, the call does not call `constructRecord` any more.
- It starts nothing that all uses share. A request starts in the function of the field and ends in the cleanup of the field.
- `readerSelectionSet` is pure, because the Pico store calls it again. The author needs to know nothing else about cells.
- It passes the same records to each call. If it created a record, a field on a record without an ID would not be found again.

`applyDirectly` respects this, and so do `promisedRecord` and `promisedRecords` of the demo, because `transpose` does not construct after its cleanup.

A request that failed is a value too, so "Retry" on the timeline would find it again. `presidentsConnection` gets the parameter `attempt: Number`, and the page passes the next number at each call of `loadMoreTerms`.

## How long a value lives

The runtime tells the store when a use of a value starts and when it ends. The store decides when an unused value is cleaned up.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/** `findOrConstruct` starts a use of a value, and the cleanup in its result ends this use. `construct` returns a new value with the cleanup of the value itself. */
export type Store = {
  readonly findOrConstruct: (self: unknown, name: string, args: ReadonlyArray<unknown>, equal: ReadonlyArray<Equal<unknown>>, construct: () => ItemCleanupPair<unknown>) => ItemCleanupPair<unknown>;
};
/** The values of one step have one pointer, whose cleanup is the one of the step. A step without a cleanup, such as a member, has the pointer of the field that its record came from. */
type PlanValue = { readonly value: unknown; readonly pointer: ReferenceCountedPointer<unknown> | null };
/** `source` is the field that `record` came from, or `null` for the record of a top-level `fn`. */
function runPlan(store: Store, plan: ExecutionPlan, variables: Variables, record: unknown, source: ReferenceCountedPointer<unknown> | null, capturedValues: ReadonlyArray<PlanValue>): ItemCleanupPair<ConstructedRecord>;
// from libs/isograph-runtime/src/getOrCreateStore.ts, in a `Map` by name and `self`
type Entry = { readonly self: unknown; readonly args: ReadonlyArray<unknown>; readonly value: unknown; readonly cleanup: CleanupFn; uses: number; keepUntil: number; timeout: ReturnType<typeof setTimeout> | undefined };
/** A store belongs to one project, because the name in `identity` does not contain the project. */
export function createGetOrCreateStore(options?: { readonly keepUnusedForMs?: number }): Store;
```

- The no-op store returns `construct()`. The end of the only use is the end of the value.
- The get-or-create store counts the uses of each value. When the count becomes 0, it cleans up the value and forgets it. With `createGetOrCreateStore({ keepUnusedForMs: 30_000 })` it does so 30 seconds later, unless a new use starts before then. The 30 seconds of a value start again whenever a use of it ends, but not when the use ends because the store cleans up the value that used it. So what only this value used is cleaned up together with it, without another 30 seconds, and what a page used 10 seconds ago stays for the other 20 seconds. With `Infinity`, the store never cleans up and starts no timer. With a finite time, the timer delays the exit of a Node process.

A value can be cleaned up less than 30 seconds after a page used it, if a kept field also used it through the same page. For example, a top-level `fn` selects `funFact` and `details: fn() => Header`, and `Header` selects `funFact`:

1. The page calls `details()` and ends this call after 1 second. `Header` is kept until second 31.
2. The page closes at 30.9 seconds. `funFact` stays, because `Header` still uses it.
3. At second 31, `Header` is cleaned up, and `funFact` with it, 0.1 seconds after the page has closed.

The page and `Header` share one use of `funFact` in the store, through one pointer, so the store does not learn that the page ended its use. Nothing reads a value that was cleaned up. The next page only constructs `funFact` again, which sends its request again. The same happens to `Card` if the page selects `term { Card }` and `Header` selects this `term`.

A value that is kept is not paused. If nobody uses `funFact` for 30 seconds, its request goes on, and so does the side effect of a field with `@disposable`, such as a timer.

A field uses the values that it selected, and a `fn` uses the values that it captured. A function that receives the record itself, such as the one of a member, uses the field that the record came from. The runtime holds each value of a plan in a reference-counted pointer, in `PlanValue`. The plan has one reference until its cleanup, and each field or `fn` that reads the value has its own. The use in the store ends with the last of these references. A store can therefore clean up unused values in any order, and a kept value never reads one that was cleaned up.

- The cleanup of a page ends its use of each step in reverse order. A step with `to` first cleans up the result of `mergedSelectionSet`, which releases the nested fields, and then ends its use of the field.
- The cleanup of a field runs first, and then the field releases what it used.
- A field that reads a member keeps the field that gave the record. If two requests return one president and `tabTitle` read the `name` of the first one, this request is cleaned up after `tabTitle`.

For example, `President.Card` selects `funFact`, which sends a request, and the store keeps nothing that is unused:

1. The gallery constructs `funFact` and `Card` of Taft. The plan of the gallery and `Card` refer to `funFact`. The store counts one use of `Card`.
2. The lineage page opens and selects `Card` of Taft. It gets the same `Card`, which now has two uses.
3. The gallery is cleaned up. `Card` has one use left, so it still refers to `funFact`, and the request goes on.
4. The lineage page is cleaned up. `Card` has no use. Its cleanup runs, then the one of `funFact`, which cancels the request.

A `fn` can be called as long as something uses it, and not only until the cleanup of the plan that constructed it. If the store keeps `RevealFunFact`, its `loadFacts` works after the page has closed. When the last use of the `fn` ends, the calls that are still open are cleaned up, then what the `fn` captured. After that, a call throws.

A page can close while a response or a call of a `fn` is constructed. Each record of the response and each call has uses of its own, so the construction goes on, and then everything is cleaned up.

The function of a field must not throw. If it does, the store has no entry for it, because it adds one after `construct` returned, and the next page calls the function again. The call of the page returns no cleanup, as today, so the values of its earlier steps stay in the store. What they use stays too, such as the request whose response was being constructed, or what a `fn` captured. The runtime itself throws in `readMatch`, for a variant that the project does not declare.

## When two arguments are equal

The type of the parameter decides it, as the reader AST does for a result upstream (`libs/isograph-react/src/core/areEqualWithDeepComparison.ts`).

- A `struct` or an `enum`: the members, or the variant and its payload, are equal by their own types.
- A wrapper of a `String`, `Number` or `Boolean`, such as `TermId`, is this primitive value in TypeScript, so its comparison is `Object.is`.
- An opaque entity: the author gives the comparison with the type. Without one, it has the default comparison of the host language, which is `Object.is` in TypeScript.
- A built-in entity: `String`, `Number`, `Boolean`, `Root` and `Unit` have the default comparison too. `Array<T>` is the only one that needs its own: the host language compares the items in order with the comparison of `T`.
- A type parameter of a generic entity: the comparison of the type argument. A type parameter of a field: the field has no identity, so nothing is compared.

```ts
type DraftValue = { readonly id: string; readonly save: () => void };

export const Draft = iso(`entity Draft`)<DraftValue>((a, b) => a.id === b.id);
export const Box = iso(`entity Box<T>`)<<T>() => BoxValue<T>>(
  (equalT) => (a, b) => a.label === b.label && equalT(a.item, b.item),
);
```

The comparison of a generic entity receives one comparison for each type parameter. `iso.ts` uses these types, and gives the literal of `entity Box<T>` the type `GenericEntity<readonly [equalT: Equal<unknown>]>`:

```ts
// from libs/isograph-runtime/src/isoTypes.ts
export type Equal<T> = (a: T, b: T) => boolean;
export type Entity = <TBacking>(...equal: [] | [equal: Equal<TBacking>]) => TBacking;
export type GenericEntity<TEquals extends ReadonlyArray<Equal<unknown>>> = <
  TBacking extends () => unknown,
>(
  ...equal: [] | [equal: (...equals: TEquals) => Equal<ReturnType<TBacking>>]
) => TBacking;
```

`T` is `unknown` in the comparison, so the function can only pass a value of the type `T` to `equalT`. If the function says that two different drafts are equal, two pages share one draft.

`self` is compared by `Object.is`.

The runtime does not know the types, so the compiler generates a function for each struct and enum that a parameter uses. A struct that contains itself calls its own function, and a generic one takes the functions of its type arguments.

```ts
// for `struct Range { from: Number, labels: Array<String> }`
export const equalRange = (a: Range, b: Range): boolean =>
  Object.is(a.from, b.from) && equalArray(Object.is)(a.labels, b.labels);
```

The functions are in the generated file `__isograph/equal.ts`, and a step refers to them in `identity.equal`. For `Option<Cursor>` it is `equalOption(Object.is)`. The comparison of an opaque entity is the value of the author's call: the Babel and SWC plugins replace ``iso(`entity Draft`)<DraftValue>(equal)`` by `equal`, so the generator writes `Draft as unknown as Equal<Draft>`. For `Box<Number>` it writes `(Box as unknown as (equalT: Equal<number>) => Equal<Box<number>>)(Object.is)`. `Equal<unknown>` is not enough, because the comparison of a `Box<Draft>` is an argument of `equalOption` in a comparison of `Option<Box<Draft>>`. `TypeScriptLiteralContext::Exported` also says whether the call has an argument, and without one the generator writes `Object.is`. `equalArray` is a function of the runtime.

## The steps

- Step 1: the members of a struct are fields. This is step 1 of [compiler-architecture.md](../compiler-architecture.md).
- Step 5: the get-or-create store, and the setting in the demo.
- Step 6: the Pico store. Until then, the value of `data` never changes.
- Step 7: a request that depends on a field that can change.

Steps 2 to 4 are done. The stores are built one after another. Step 6 starts when the whole demo works with the get-or-create store. Nothing before it is designed for Pico at the expense of the first two stores.

## The PRs of step 5

1. The steps have `identity` with `name`: #2231.
2. `Store` has only `findOrConstruct`, still without `equal`: #2232.
3. `transpose` receives the function that constructs: #2233.
4. The runtime holds the values of a plan in reference-counted pointers. A `fn` can be called while a field uses it, and its open calls end with it: #2239. It lands together with number 10, because the no-op store does not need the counts.
5. `applyCell` and `DataCell`: #2250, above number 13. `yearsInOffice` uses `applyCell`.
6. The result of a `fn` is a cell: #2251. This changes its generated type, `load` of the three pagination hooks, `mental-model.md`, and `App`, `FavoritesPage` and `RevealFunFact` of the demo.
7. An opaque entity accepts a comparison, in `iso.ts`, the Babel plugin and the SWC plugin: #2241.
8. The compiler writes `equal.ts`, and the runtime has `equalArray`: #2242.
9. `identity` and `findOrConstruct` have `equal`: #2243.
10. `createGetOrCreateStore`: #2246. It replaces #2026 and #2112. The use of a comparison in the demo, `entity PresidentIds`, is #2245, below it.
11. `presidentsConnection` has the parameter `attempt`: #2247.
12. The function that loads the Favorites page receives its environment. This is #2248, which replaces #2115.
13. The checkbox in the demo, with the cell for the environment from #2029: #2249. The descriptions of `zoom` and `tabTitle` no longer promise what only the no-op store does, and `presidents-demo.md` describes the checkbox.

## Open questions

- Step 5: what should `tabTitle` do while the store keeps it? It sets the title when it is constructed and restores it in its cleanup. If a user goes from Madison to Monroe and back within 30 seconds, nothing is constructed, and the tab says "James Monroe" until his field is cleaned up.
- Step 5: may `applyCell` accept only `data`, by the type `DataCell`? This doc says yes. The first two stores read the cell once, so a cell of the author would silently keep its old value.
- Step 5: may a component on a type without an ID lose its state when its record changes? This doc says yes, by rule 3. If the user in an `Option<User>` changes, `field Option<User>.Card` is constructed again, because its `self` would otherwise be old.
- Step 5: who ends a call of a `fn`? This doc says its caller, as for a call of a top-level `fn`. The hooks of React do it when their component is unmounted. If the caller forgets it, the end of the `fn` ends the call, but not if the call itself uses the `fn`. In `field President.Card { load: fn() => Card }`, an open call of `load` uses the shared `Card`, and `Card` uses `load`, so both stay after the page has closed. The end of the page cannot end the calls that the page made: every page that shares `Card` calls the same function `load`, and a call does not say which page it comes from.
- Step 5: does each field or `fn` that holds a value need its own use in the store? This doc says no, because the only cost is a request that is sent again. The pointers would stay, because they also count values that no store has: a `fn`, a field with a type parameter, and what the selection set of a field with `to` constructed. `findOrConstruct` would have to return an object that can start another use, and the no-op store would create a count for each value in place of the pointer of the runtime. This corrects `funFact` in the example under "How long a value lives", but not `Card` under `term`: its use belongs to the result of `mergedSelectionSet`, which the page and `Header` still share. For `Card`, the end of the use by the page would also have to go down through the results of all nested selection sets.
- Step 6: how the Pico store follows the result of `applyCell`, and which functions `Store` gets for rules 2 and 3, so that the runtime has one walk over a plan.
- Step 6: what does a paginated list do when the cell of one of its pages gets another request? `useOneRequestInFlight` reads the cell of each page, but two things are wrong for a request that has not succeeded. It collects only pages whose current request has succeeded, so the items of an earlier page disappear while its new request is pending or after it has failed, and `useSkipLimitPagination` then loads the next page from the wrong position. And a request that arrives through the cell of the latest page keeps the old `requestId`, so an error boundary with this key still shows the error of the old request.
  - Option 1: a cell gets a new request only after it has succeeded, as [mutations.md](mutations.md) says for a refetch. The items never disappear, and this holds for each reader of the cell, also for a component that reads the first page and would otherwise suspend. The pending or failed refetch has to be reported in another way.
  - Option 2: the hook keeps the last value of each page that succeeded. The cell can then show a pending or failed refetch, but each other reader of a cell needs the same code.
  - This doc recommends option 1. With both options, `requestId` must also count a request that arrives through the cell of the latest page, because a request that failed can be followed by one that succeeded.
  - If the page belongs to another record afterwards, the list should start again, because its cursors belong to the old list. By rule 3, a list in a field on this record does so already, because the field is constructed again. If the component belongs to a parent record, the ID of the record as its React `key` does the same.
- Step 6: how a store finds the records inside a response, and when it releases a record.
- Step 6: Pico needs joins for nodes that list what they read, to follow a link such as `user.bestFriend.name`. The [draft](https://github.com/isographlabs/isograph/pull/1029) has none.
- Later: when two IDs that are structs are equal.
