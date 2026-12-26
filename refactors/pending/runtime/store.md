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
- The get-or-create store shares a value while something uses it. Two pages that select a field on one record with equal arguments get one value. After the last user has cleaned up, the store has forgotten the value, and the next page constructs it again. To send no request then is the task of the data layer, such as the fetch cache of the demo.
- The Pico store also replaces data. It writes the records of a response, constructs the fields behind links that changed, switches these links, and then notifies each subscriber once. It has one node for each record and distinct selection set. A node lists the nodes that it reads when it is created.

The Presidents demo gets a setting for the store next to the checkbox of its fetch cache.

## How long a value lives

Each value that a plan constructs has users. A plan uses the value of each of its steps until its cleanup. A field uses the values that it selected, and a `fn` uses the values that it captured. When a value loses its last user, its cleanup runs, and it stops using others.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/** The value of a step. `cleanup` runs when `users` becomes 0. */
type Shared = {
  readonly value: unknown;
  readonly cleanup: CleanupFn;
  users: number;
};

/**
 * Returns the `Shared` that the store has for this field, or the result of
 * `construct`. `forget` runs when that result loses its last user.
 */
type FindOrConstruct = (
  self: unknown,
  name: string,
  args: ReadonlyArray<unknown>,
  construct: (forget: CleanupFn) => Shared,
) => Shared;
```

The runtime counts the users. A store only finds a value and forgets it, so it does not decide how long a value lives. The no-op store calls `construct` each time.

For example, `President.Card` selects `funFact`, which sends a request:

1. The gallery constructs `funFact` and `Card` of Taft. `funFact` has two users, the plan of the gallery and `Card`. `Card` has one, the plan.
2. The lineage page opens and selects `Card` of Taft. It gets the same `Card`, which now has two users.
3. The gallery is cleaned up. `Card` has one user left, so `funFact` has one too, and its request goes on.
4. The lineage page is cleaned up. `Card` has no user. Its cleanup runs, then the one of `funFact`, which cancels the request. The store has forgotten both.

A `fn` can be called as long as something uses it, and not only until the cleanup of the plan that constructed it.

## When two arguments are equal

The type of the parameter decides it, as the reader AST does for a result upstream (`libs/isograph-react/src/core/areEqualWithDeepComparison.ts`).

- `Array<T>`: the lists have equal items in order.
- A `struct` or an `enum`: the members, or the variant and its payload, are equal by their own types.
- An opaque entity, and a type parameter: the values are the same by `Object.is`. This holds for `String`, `Number` and `Boolean`, and for every entity whose type the host language defines. Such a value can contain functions, promises or private state, and Isograph does not look into it.

`self` is compared by `Object.is`. It is the ID, or the record itself when the record has no ID.

A comparison without the type cannot follow this rule. The one of `recycleNodesInto` in Relay goes into each plain object, so two empty drafts `{ text: '' }` of an opaque `entity Draft` would be equal, and two pages would edit one draft. `areEqual` of `fbjs` also finds two promises equal.

The runtime does not know the types, so the compiler generates a function for each struct and enum that a parameter uses. A struct that contains itself calls its own function, and a generic one takes the functions of its type arguments.

```ts
// for `struct Range { from: Number, labels: Array<String> }`
export const equalRange = (a: Range, b: Range): boolean =>
  Object.is(a.from, b.from) && equalArray(Object.is)(a.labels, b.labels);
```

`equalArray` is a function of the runtime. A parameter with an opaque type needs no generated function.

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
- Step 5: how the store gets the generated function of a parameter. A step that refers to it adds to the execution plan.
- Step 5: how a store recognizes a record for `field<T> T.describe`. The function receives the record as `self`, so the step has `selfKey: null`, also for a `President` with an ID. Two pages then share `describe` only when they share the response. The type of the record, which a step will state, can also give the store the key of the ID.
- Step 6: how a store finds the records inside a response, and when it releases a record.
- Step 6: Pico needs joins for nodes that list what they read, to follow a link such as `user.bestFriend.name`. The [draft](https://github.com/isographlabs/isograph/pull/1029) has none.
- Step 6: what a `fn` returns when its result can change. Until then it returns a plain value.
- Later: when two IDs that are structs are equal.
