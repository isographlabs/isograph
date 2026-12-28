# GraphQL requests and the store

The GraphQL fetch and the GraphQL store are globals that the app provides. The plugin adds one step to the plan of a `fn`, and the step fetches what the store lacks. Nothing of this doc is built.

## What the author and the app write

```tsx
export const Foo = iso(`field Root.Foo { currentUser { name, email } }`)(({ data }) => () => {
  const { name, email } = readPromise(useCell(data).currentUser);
  return <p>{readPromise(useCell(name))} {readPromise(useCell(email))}</p>;
});
// the app
const graphqlFetch: GraphQLFetch = ({ text, variables }) =>
  fetch(url, { method: 'POST', headers, body: JSON.stringify({ query: text, variables }) }).then((response) => response.json());
iso(`fn() => Foo`)({ graphqlStore: createGraphQLStore(), graphqlFetch });
```

- The author writes no request. The fields of the query type are fields on `Root`. `name` and `email` are each a cell, and a read suspends while the store has no value.
- `fn`s that receive one store share it, which is the normalized cache. A `fn` with a store of its own shares nothing.
- On login the app starts its pages with a new store. With the old store, the check finds the `currentUser` of the old login and sends nothing.

## What the plugin declares

The plugin makes these from the schema and returns them as Rust values, not as iso text. The comment names the function of the library.

```iso
struct User { id: String @id }
field Root.currentUser(graphqlStore: GraphQLStore @global) to User          // readLink('currentUser')
field User.name(graphqlStore: GraphQLStore @global)                         // readScalar('name')
field User.email(graphqlStore: GraphQLStore @global)                        // readScalar('email')
field User.bestFriend(graphqlStore: GraphQLStore @global) to Option<User>   // readOptionalLink('bestFriend')
```

- The plugin also declares the entities `GraphQLStore` and `GraphQLFetch` and names the type that the library exports for each. The generator prints the import, so the plugin writes no TypeScript and the author declares nothing.
- For a field, the plugin names a function of the library and gives it constant data, and the generator prints the import and the call. The constant is the name of the field in the schema and not its iso name, because the two can differ (`a_`, `true_`).

## The store, v0

```ts
// from libs/isograph-graphql/src/store.ts
export type GraphQLStore = {
  /** Gets or creates the cell of one field of one record. The cell is pending until the field is written. */
  readonly cell: (record: string, field: string, args: unknown) => Cell<PromiseWrapper<unknown>>;
};
export function createGraphQLStore(): GraphQLStore;
export type GraphQLFetch = (request: { readonly text: string; readonly variables: { readonly [name: string]: unknown } }) => Promise<unknown>;
```

- The store is get or create. It never removes a cell, and it has no garbage collection. A write sets the cell of each field that it has a value for. The store keeps what it is given and judges nothing.
- A cell that a read created holds a pending `PromiseWrapper`. The first write resolves the promise of that wrapper and sets the cell to a resolved wrapper, so a reader that suspended continues and a subscriber receives the value. A later write sets the cell to a new resolved wrapper.
- The key of a record whose type has `id: String @id` is the ID. `Root` has one fixed key. The key of any other record is made from the key of its parent, the field, its arguments and its position in a list.
- The value of a link is the key of the record and its `__typename`.

## The step that the plugin adds (needs approval)

The step is a field that the plugin declares, with ordinary `@global` parameters.

```iso
field Root.checkOrFetch(graphqlStore: GraphQLStore @global, graphqlFetch: GraphQLFetch @global) @provided @disposable
```

For the plan of `fn() => Foo`, the plugin returns `AddedStep { field, constant }` with this field and the operation as the constant. Core prints the step after the steps of the plan, so no value index of the plan changes, and the step runs after the functions of the fields. The value of the `fn` is the value that its reader reads, not the value of the last step. No field reads the value of the step.

```ts
// generated in the record plan of the `fn`, with an existing kind of step
{ kind: 'ConstructDisposableOpaqueField', field: checkOrFetch(operation), selfKey: null, data: null,
  args: [['graphqlStore', { kind: 'Global', name: 'graphqlStore' }], ['graphqlFetch', { kind: 'Global', name: 'graphqlFetch' }]] },
// operation = { text: 'query { currentUser { id name email } }', normalizationAst: [{ kind: 'Linked', field: 'currentUser', selections: [/* id, name, email */] }] }
```

- `checkOrFetch` walks the normalization AST from `Root` through the store, as the `DataChecker` upstream does. If the store has a value for each field, it does nothing. Otherwise it calls `graphqlFetch` and writes `data` of the answer into the store, through the same AST, in one write. Its cleanup drops an answer that has not arrived.
- The plugin makes the text and the normalization AST. The text has `id` where the type has one and `__typename` where the type is an interface or a union.
- The variables of the request are made from the variables of the `fn`, and they are not the same values. An enum value becomes its name in the schema, the keys of an input object become their names in the schema, and `None` becomes `null`. A variable of the `fn` that is passed where the schema wants an `ID!` and where it wants a `String!` becomes two variables of the request. The operation says for each variable of the request which variable of the `fn` it is made from and how. The step receives the variables of the `fn` as arguments: `AddedStep` gets `arguments`, a list of pairs in the order of the declaration, for the parameters of `checkOrFetch` without `@global`, and `PlanSelection` gets the same list for a selection.
- Each plugin receives the plan of the `fn` as the author wrote it, with the fields of the author and of every plugin, and with no step that a plugin added. A plugin returns only steps to add, and core adds them in the order of the plugins in the config. Core keeps them in the memo `added_steps`, with the key `LoadablePlanKey`. The types of this interface are in `plugin-steps.md`.
- The globals of the added field count as globals of the `fn`, so TypeScript requires `graphqlFetch` where the app starts it.
- The plugin reports an error for two selections whose fields would wait forever: a `fn` in a selection set on a record other than `Root`, whose request would need a field of `Root` that returns the record, such as `node(id)`, and a field of the plugin on a record that an author's field supplied, which the check does not reach.

## What the functions of the fields do

- `readScalar('name')` gets or creates the cell of `name` of the record in the store and returns it. For a type with `@id`, `self` is the ID, as today. For a type without `@id`, `self` is the record, and the record holds its store key.
- `readLink('currentUser')` gets or creates the cell of the link and waits for the value of that link only. When the link has its first value, the selection set under it is applied to the record, and the reader's `PromiseWrapper` resolves. The record is `{ id }` for a type with an ID and an object with the store key for a type without one. For an interface or a union it is `{ kind, value }`, where `kind` comes from the `__typename`.
- Every link waits, also a link below `Root` such as `bestFriend`. A link that changes later is not followed in v0. `readOptionalLink` resolves with `None` when the link is `null`, and a link to a list resolves with its records in the same way, once.
- An answer with `errors` is a failed request, and nothing of its `data` is written. After a failed request, `checkOrFetch` writes the error as the value of each field of its request that the store lacks and that it reaches through the links that exist. A cell that waits then holds a rejected `PromiseWrapper`, and a link that waits rejects, so nothing below it is constructed. The store keeps the error as it keeps a value, so a later check finds the field present and sends nothing.
- A `fn` in a selection set has a plan of its own, so it has a step of its own, which runs at each call with the variables that it captured and the arguments of the call. On `Root`, its request starts at `Root`.

```text
PageA selects currentUser { name }. PageB selects currentUser { name, email }.
One store: PageA sends its request. The check of PageB finds no `email` and sends its request. PageB shows `name` at once, and `email` suspends until the answer. If the name is new, both pages show it. PageB again: the check finds every field and sends nothing.
```

## Pull requests

1. Needs approval: the added steps of `plugin-steps.md`. A plugin returns `AddedStep`s, core keeps them in `added_steps`, the generator prints them after the steps of the plan, and `execute` returns the value that the reader of the `fn` reads.
2. The package `@isograph/graphql` has the store, `checkOrFetch` and the functions of the fields.
3. The crate `graphql_plugin` returns the declarations, the entities of the two globals and the step.
4. The pages of `demos/pets` run, with one store for all routes or with a store for each.

## Open

- The declared type of a scalar field. Its reader gets a cell of a `PromiseWrapper` of a `String`, and no declaration says that yet.
- A link that changes after its first value. A page keeps the record that it first got. Loading a record again is also open, also after an error that the store keeps.
- Request A fails while request B is in flight for the same link. A writes the error, the reader of B rejects, and the answer of B does not change that, because a link resolves once.
- A selection that selects itself without an end has no finite text.
- A record without an ID has one key for every answer. `latestPrice { ticker }` and `latestPrice { price }` from two requests put the ticker of one answer beside the price of another. An older answer that arrives late overwrites newer values.
- Mutations. Nothing in this doc sends one or writes its answer.
