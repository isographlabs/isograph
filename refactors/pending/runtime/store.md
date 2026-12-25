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
- Whoever wants to hear about a change subscribes: a component with `useCell(data)`, an effect in its constructor.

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
- The get-or-create store keeps the first construction for a record, a field and its arguments, and releases nothing. The same `fn` with the same arguments returns the first result, also when that result is an error. Asking again after an error is left to the project.
- The Pico store also replaces data. It writes the records of a response, constructs the fields behind links that changed, switches these links, and then notifies each subscriber once. It has one node for each record and distinct selection set. A node lists the nodes that it reads when it is created.

The Presidents demo gets a setting for the store next to the checkbox of its fetch cache.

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
- Step 5: when two arguments are equal. The [comparison of field arguments](record-cache.md) lists the cases: `-0` and `0`, lists, structs, enum values, and host objects or functions.
- Step 5: how a store recognizes a record for `field<T> T.describe`. The function receives the record as `self`, so the step has `selfKey: null`, also for a `President` with an ID. The store then constructs `describe` again after each request, and a component that it returns is mounted again. The type of the record, which a step will state, can also give the store the key of the ID.
- Step 6: how a store finds the records inside a response, and when it releases a record.
- Step 6: Pico needs joins for nodes that list what they read, to follow a link such as `user.bestFriend.name`. The [draft](https://github.com/isographlabs/isograph/pull/1029) has none.
- Step 6: what a `fn` returns when its result can change. Until then it returns a plain value.
- Later: when two IDs that are structs are equal.
