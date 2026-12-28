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

The plugin makes these from the schema and returns them as Rust values, not as iso text. The comment names the function of the library and its constant.

```iso
struct User { id: String @id }
field Root.currentUser(graphqlStore: GraphQLStore @global) to User          // readLink({ field: 'currentUser', kinds: null })
field User.name(graphqlStore: GraphQLStore @global)                         // readScalar('name')
field User.email(graphqlStore: GraphQLStore @global)                        // readScalar('email')
field User.bestFriend(graphqlStore: GraphQLStore @global) to Option<User>   // readOptionalLink({ field: 'bestFriend', kinds: null })
```

- The plugin also declares the entities `GraphQLStore`, `GraphQLFetch` and `GraphQLVariables` and names the type that the library exports for each. The generator prints the import, so the plugin writes no TypeScript and the author declares nothing.
- For a field, the plugin names a function of the library and gives it a constant, which is `ProvidedField.constant` in `graphql-plugin.md`, and the generator prints the import and the call. The constant of a scalar is the name of the field in the schema and not its iso name, because the two can differ (`a_`, `true_`).
- The constant of a link is `{ field, kinds }`, where `field` is that name. For a link to an interface or a union, `kinds` maps the `__typename` of each object type to the `kind` of its variant, such as `{ Pet: 'SearchResult.Pet', Person: 'SearchResult.Person' }`. `selectVariant` compares `kind` with `<iso enum>.<iso variant>`, and the store holds only the names of the schema. For a link to an object type, `kinds` is `null`.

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

The step is a field that the plugin declares without a constant, with ordinary `@global` parameters and one parameter for the variables of the `fn`.

```iso
field Root.checkOrFetch(graphqlStore: GraphQLStore @global, graphqlFetch: GraphQLFetch @global, variables: GraphQLVariables) @provided @disposable
```

For the plan of `fn() => Foo`, the plugin returns `AddedStep { field, constant, arguments }` with this field, the operation as the constant, and one argument, which is the list of the variables of the `fn` that the request uses. Core prints the step after the steps of the plan, so no value index of the plan changes, and the step runs after the functions of the fields. The value of the `fn` is the value that its reader reads, not the value of the last step. No field reads the value of the step.

```ts
// generated in the record plan of the `fn`, with an existing kind of step
{ kind: 'ConstructDisposableOpaqueField', field: checkOrFetch(operation), selfKey: null, data: null,
  args: [['graphqlStore', { kind: 'Global', name: 'graphqlStore' }], ['graphqlFetch', { kind: 'Global', name: 'graphqlFetch' }], ['variables', { kind: 'List', value: [] }]] },
// operation = { text: 'query { currentUser { __typename id name email } }', typesWithId: ['User'], normalizationAst: [{ kind: 'Linked', field: 'currentUser', selections: [/* id, name, email */] }] }
// for `fn(id: String) => pet(id) { … }`, the argument is { kind: 'List', value: [{ kind: 'Variable', index: 0 as VariableIndex }] }
```

- `checkOrFetch` walks the normalization AST from `Root` through the store, as the `DataChecker` upstream does. It looks below a link only if the store holds a record for that link, and at nothing below a link whose value is `None` or an error. If the store has a value for each field that this walk reaches, it does nothing. A link without a value counts as a missing field. Otherwise it calls `graphqlFetch` and writes `data` of the answer into the store, through the same AST, in one write. Its cleanup drops an answer that has not arrived.
- The plugin makes the text and the normalization AST. The text has `__typename` in the selection set of every link, and `id` where the type has `@id`.
- A node of the AST is `Scalar`, `Linked` or `InlineFragment`. `{ kind: 'InlineFragment', type: 'Pet', selections }` holds what `when Pet { … }` selects under a link to an interface or a union. The check and the write apply it only to a record whose `__typename` is `Pet`. A flat list would make the check find the fields of the other variants missing, and send a request, on every run.
- The operation has `typesWithId`, the names of the object types with `@id` that it reaches. The write uses the `id` of a record in the answer as its key only if its `__typename` is in that list. A type without `@id` can have a field `id`, and that `id` is not a key.
- The variables of the request are made from the variables of the `fn`, and they are not the same values. An enum value becomes its name in the schema, the keys of an input object become their names in the schema, and `None` becomes `null`. A variable of the `fn` that is passed where the schema wants an `ID!` and where it wants a `String!` becomes two variables of the request. The step receives the variables of the `fn` that the request uses in its argument `variables`, a list. `checkOrFetch` has one declaration and each `fn` has its own number of variables, so one parameter holds them all. Two texts with other names for their variables share one plan, so the operation names a variable of the `fn` by its position in that list, and says for each variable of the request which position it is made from and how. `PlanSelection` has the arguments of each selection, in which a variable is also a position.
- Each plugin receives the plan of the `fn` as the author wrote it, with the fields of the author and of every plugin, and with no step that a plugin added. A plugin returns only steps to add, and core adds them in the order of the names of the plugins. Core keeps them in the memo `added_steps`, with the key `LoadablePlanKey`. The types of this interface are in `plugin-steps.md`.
- The globals of the added field count as globals of the `fn`, and of each `fn` whose plan reaches that `fn`, so TypeScript requires `graphqlFetch` where the app starts a page, also if only a `fn` below the page has a step.
- The plugin reports an error for two selections whose fields would wait forever: a `fn` in a selection set on a record other than `Root`, whose request would need a field of `Root` that returns the record, such as `node(id)`, and a field of the plugin on a record that an author's field supplied, which the check does not reach.

## What the functions of the fields do

- `readScalar('name')` gets or creates the cell of `name` of the record in the store and returns it. For a type with `@id`, `self` is the ID, as today. For a type without `@id`, `self` is the record, and the record holds its store key.
- `readLink('currentUser')` gets or creates the cell of the link and waits for the value of that link only. When the link has its first value, the selection set under it is applied to the record, and the reader's `PromiseWrapper` resolves. The record is `{ id }` for a type with an ID and an object with the store key for a type without one. For an interface or a union it is `{ kind, value }`, where `kind` is the entry of `kinds` for the `__typename` in the value of the link.
- Every link waits, also a link below `Root` such as `bestFriend`. A link that changes later is not followed in v0. `readOptionalLink` resolves with `None` when the link is `null`, and a link to a list resolves with its records in the same way, once.
- An answer with `errors` is a failed request, and nothing of its `data` is written. Its error is `new Error('The GraphQL request failed.', { cause })`, where `cause` is the `errors` of the answer. If the promise of `graphqlFetch` rejects, the error is the reason. After a failed request, `checkOrFetch` writes the error as the value of each field of its request that the store lacks and that it reaches through the links that exist. A cell that waits then holds a rejected `PromiseWrapper`, and a link that waits rejects, so nothing below it is constructed. The store keeps the error as it keeps a value, so a later check finds the field present and sends nothing.
- A `fn` in a selection set has a plan of its own, so it has a step of its own, which runs at each call with the variables that it captured and the arguments of the call. On `Root`, its request starts at `Root`.

```text
PageA selects currentUser { name }. PageB selects currentUser { name, email }.
One store: PageA sends its request. The check of PageB finds no `email` and sends its request. PageB shows `name` at once, and `email` suspends until the answer. If the name is new, both pages show it. PageB again: the check finds every field and sends nothing.
```

## Pull requests

1. Needs approval: the added steps of `plugin-steps.md`. A plugin returns `AddedStep`s, core keeps them in `added_steps`, the generator prints them after the steps of the plan, and `execute` returns the value that the reader of the `fn` reads.
2. `ProvidedField` has `constant`, `provided_function` returns it, the generator prints the call, and core reports a selection of a field without a constant.
3. The package `@isograph/graphql` has the store, `checkOrFetch` and the functions of the fields (#2332).
4. The crate `graphql_plugin` returns the declarations with their constants, the entities of the two globals and of the variables, and the step.
5. The pages of `demos/pets` run, with one store for all routes or with a store for each.

## Open

- The declared type of a scalar field. Its reader gets a cell of a `PromiseWrapper` of a `String`, and no declaration says that yet. `graphql-plugin.md` declares it as `to String`, and the step of a field with `to` needs a function that returns `mergedSelectionSet`, which `readScalar` does not.
- How the write knows the type of a record and whether that type has `@id`. Answer: the text asks for `__typename` in the selection set of every link, and the operation has `typesWithId`. Cost: a longer text and longer answers, and one list in each operation.
- What the error of an answer with `errors` is. Answer: an `Error` with the `errors` as its `cause`. Cost: a reader that shows the messages reads `cause`, which has the type `unknown`.
- The type of the parameter `variables`, whose values have different types. Answer: the entity `GraphQLVariables`, for which the library exports `ReadonlyArray<unknown>`. Cost: one more entity, and nothing checks the types of the values.
- A `ProvidedParameter` cannot say `@global`, which every field here needs. Answer: it gets `source: ParameterSource`, the enum of `iso_value_check` with `Caller` and `Global`. Cost: one member.
- How the plugin reports its errors, since `steps` returns only steps. Answer: `steps` returns `Result<Vec<AddedStep>, Diagnostic<()>>`, and core reports the error at each `fn` that has the plan. Cost: the error has no location inside the `fn`, and core needs the texts of a plan.
- A list of records that can be `null`, such as `[Pet!]`, and a list whose records can be `null`, such as `[Pet]!`, have no function. Answer: `readNullableLinks`, `readOptionalLinks` and `readNullableOptionalLinks`, because the type of the value differs for each. Cost: six functions for links.
- A link that changes after its first value. A page keeps the record that it first got. Loading a record again is also open, also after an error that the store keeps.
- Request A fails while request B is in flight for the same link. A writes the error, the reader of B rejects, and the answer of B does not change that, because a link resolves once.
- A selection that selects itself without an end has no finite text.
- A record without an ID has one key for every answer. `latestPrice { ticker }` and `latestPrice { price }` from two requests put the ticker of one answer beside the price of another. An older answer that arrives late overwrites newer values.
- Mutations. Nothing in this doc sends one or writes its answer.
