# Stores

A store decides whether an equal record and equal arguments share what a field constructed, and whether later data replaces earlier data. The code of a field is the same for every store.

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

- The members of a struct are fields. Nobody writes a function for them. The struct is how the data is held, and a reader selects what it needs.
- A member of the type `Array<X>` applies its selection set to each item.
- The function of a field runs once for a record and its arguments. It receives `{ self, data, parameters }`, and nothing runs it again.
- `self` is the ID of the record, which is the value of its `@id` key. A record without an ID is its own `self`: a `String`, a wrapper struct, a list, an enum value or a struct without `@id`. The `self` of `Root` is `null`.
- The function of `field<T> T.foo` receives the record itself as `self`, also when the record has an ID. The type of `self` is `unknown`, because `T` can be any type, also `Root`, whose `self` is `null`.
- When the parent has an ID, no argument holds the whole record. The function selects the members that it needs and reads them from `data`.
- The parent that the declaration writes decides which of these a function receives, so the compiler knows it for each field.
- `self` never changes. Everything that can change is in `data`.
- `data` is one cell for the whole selection set of the field. The object in it is plain and contains no cell of the framework.
- Whoever wants to hear about a change subscribes: a component with `useCell(data)`, a field with a side effect in its function.
- A side effect belongs in a field with `@disposable`. Its function starts the side effect, and its cleanup ends it. No component needs `useEffect` for it, with any store.

```ts
export type ReadonlyCell<T> = {
  readonly subscribe: (onChange: (value: T) => void) => ItemCleanupPair<T>;
  readonly getUnsafe: () => T;
};
export type Cell<T> = ReadonlyCell<T> & { readonly set: (next: T) => void };
```

`subscribe` returns the current value and calls `onChange` with each later one. `getUnsafe` returns the current value without subscribing, so its caller can miss a change.

The store is part of an environment, which is the first argument of a top-level `fn`. A `fn` inside a field uses the store of its page.

```ts
const environment: Environment = { store: createNoopStore() };

iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(environment, 26);
```

## The three stores

- The no-op store shares nothing and changes nothing. Each call of a `fn` constructs everything, except the values that a `fn` in a selection set [captures](captured-values.md).
- The get-or-create store shares a value while something uses it. Two pages that select a field on one record with equal arguments get one value. It counts the uses of each value. After the last use has ended, it runs the cleanup of the value, immediately or after a time that the app chooses.
- The Pico store also replaces data. It writes the records of a response, constructs the fields behind links that changed, switches these links, and then notifies each subscriber once. It has one node for each record and distinct selection set. A node lists the nodes that it reads when it is created.

The Presidents demo gets a setting for the store next to the checkbox of its fetch cache.

## How long a value lives

Every value is cleaned up. The runtime tells the store when a use of a value starts and when it ends. The store decides when an unused value is cleaned up.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * Starts a use of the value of a field. The cleanup in the result ends this use.
 * `construct` returns a new value with the cleanup that ends the value itself.
 */
type FindOrConstruct = (
  self: unknown,
  name: string,
  args: ReadonlyArray<unknown>,
  construct: () => ItemCleanupPair<unknown>,
) => ItemCleanupPair<unknown>;
```

- The no-op store returns `construct()`. The end of the only use is the end of the value.
- The get-or-create store keeps each value in a reference-counted pointer, with the package `@isograph/reference-counted-pointer`. When the count becomes 0, it cleans up the value and forgets it. With `createGetOrCreateStore({ keepUnusedForMs: 30_000 })` it does so 30 seconds later, and a new use before then takes the value as it is. The default is 0.
- Another store can decide differently, for example keep the last ten unused values. The interface has no word for it.

A value that is kept is not paused. If nobody uses `funFact` for 30 seconds, its request goes on, and so does the side effect of a field with `@disposable`, such as a timer.

A field uses the values that it selected, and a `fn` uses the values that it captured. The runtime holds each value of a plan in a reference-counted pointer too. The plan has one reference until its cleanup, and each field or `fn` that reads the value has its own. The use in the store ends with the last of these references. A store can therefore clean up unused values in any order, and a kept value never reads one that was cleaned up.

For example, `President.Card` selects `funFact`, which sends a request, and the store keeps nothing that is unused:

1. The gallery constructs `funFact` and `Card` of Taft. The plan of the gallery and `Card` refer to `funFact`. The store counts one use of `Card`.
2. The lineage page opens and selects `Card` of Taft. It gets the same `Card`, which now has two uses.
3. The gallery is cleaned up. `Card` has one use left, so it still refers to `funFact`, and the request goes on.
4. The lineage page is cleaned up. `Card` has no use. Its cleanup runs, then the one of `funFact`, which cancels the request. The store has forgotten both.

With 30 seconds, step 4 happens 30 seconds later, unless a page selects `Card` of Taft before then.

A `fn` can be called as long as something uses it, and not only until the cleanup of the plan that constructed it.

## When two arguments are equal

The type of the parameter decides it, as the reader AST does for a result upstream (`libs/isograph-react/src/core/areEqualWithDeepComparison.ts`).

- A `struct` or an `enum`: the members, or the variant and its payload, are equal by their own types.
- An opaque entity: the author gives the comparison with the type. Without one, it has the default comparison of the host language, which is `Object.is` in TypeScript.
- A built-in entity: `String`, `Number`, `Boolean`, `Root` and `Unit` have the default comparison too. `Array<T>` is the only one that needs its own: the host language compares the items in order with the comparison of `T`.
- A type parameter of a generic entity: the comparison of the type argument. A type parameter of a field, as in `field<T> Root.foo(value: T)`: the values are the same by `Object.is`, because the type is not known where the function is generated.

```ts
type DraftValue = { readonly id: string; readonly save: () => void };

export const Draft = iso(`entity Draft`)<DraftValue>((a, b) => a.id === b.id);
export const Environment = iso(`entity Environment`)<{ readonly url: string }>();
export const Box = iso(`entity Box<T>`)<<T>() => BoxValue<T>>(
  (equalT) => (a, b) => a.label === b.label && equalT(a.item, b.item),
);
```

The comparison of a generic entity receives one comparison for each type parameter. `iso.ts` has these types:

```ts
type Equal<T> = (a: T, b: T) => boolean;
// from libs/isograph-runtime/src/isoTypes.ts, after
export type Entity = <TBacking>(equal?: Equal<TBacking>) => TBacking;
// for `entity Box<T>`, with one parameter for each type parameter
<TBacking extends () => unknown>(
  equal?: (equalT: Equal<unknown>) => Equal<ReturnType<TBacking>>,
) => TBacking
```

`T` is `unknown` in the comparison, so the function can only pass a value of the type `T` to `equalT`. Nothing checks the answer of the function. If it says that two different drafts are equal, two pages share one draft.

`self` is compared by `Object.is`. It is the ID, or the record itself when the record has no ID.

A comparison without the type cannot follow this rule. The one of `recycleNodesInto` in Relay goes into each plain object, so two empty drafts `{ text: '' }` of an opaque `entity Draft` would be equal, and two pages would edit one draft. `areEqual` of `fbjs` also finds two promises equal.

The runtime does not know the types, so the compiler generates a function for each struct and enum that a parameter uses. A struct that contains itself calls its own function, and a generic one takes the functions of its type arguments.

```ts
// for `struct Range { from: Number, labels: Array<String> }`
export const equalRange = (a: Range, b: Range): boolean =>
  Object.is(a.from, b.from) && equalArray(Object.is)(a.labels, b.labels);
```

`equalArray` is a function of the runtime, and the comparison of `Array<T>` in the list of the generator. The store and the core of the compiler do not mention `Array` for equality. A parameter with an opaque type needs no generated function.

## The steps

- Step 1: the members of a struct are fields. This is step 1 of [compiler-architecture.md](../compiler-architecture.md).
- Step 2: `self` is the ID, which is the value of the key with the directive `@id`. This step is done.
- Step 5: the get-or-create store, and the setting in the demo. A `fn` in a selection set calls the store of its environment. Today it runs its plan without asking a store.
- Step 6: the Pico store. Until then, the value of `data` never changes.
- Step 7: a request that depends on a field that can change.

Steps 3 and 4 are done. The other steps keep their numbers, because other docs refer to them.

The stores are built one after another. Step 5 starts when the whole demo works with the no-op store, and step 6 when it works with the get-or-create store. Nothing in steps 1, 2 and 5 is designed for Pico at the expense of the first two stores.

Steps 1 and 2 do not depend on an open question.

## Open questions

- Step 5: which store the demo starts with.
- Step 5: what two pages share of a field with `to` when they select different things on its record. The function of the field runs once, so they share the request. `mergedSelectionSet` is called once today, and each page needs its own call.
- Step 5: how the store gets the generated function of a parameter. A step that refers to it adds to the execution plan.
- Step 5: how a store recognizes a record for `field<T> T.describe`. The function receives the record as `self`, so the step has `selfKey: null`, also for a `President` with an ID. Two pages then share `describe` only when they share the response. The type of the record, which a step will state, can also give the store the key of the ID.
- Step 6: how a store finds the records inside a response, and when it releases a record.
- Step 6: Pico needs joins for nodes that list what they read, to follow a link such as `user.bestFriend.name`. The [draft](https://github.com/isographlabs/isograph/pull/1029) has none.
- Step 6: what a `fn` returns when its result can change. Until then it returns a plain value.
- Later: when two IDs that are structs are equal.
