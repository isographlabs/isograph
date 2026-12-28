# GraphQL requests and the store

The GraphQL fetch and the GraphQL store are globals that the app provides. The plugin adds one step to the plan of a `fn`, and the step fetches what the store lacks. Nothing of this doc is built.

## What the author and the app write

```graphql
type Query { currentUser: User! }
type User implements Node { id: ID!  name: String!  email: String!  bestFriend: User }
```

```tsx
export const Foo = iso(`
  field Root.Foo { currentUser { name, email } }
`)(({ data }) => () => {
  const { name, email } = readPromise(useCell(data).currentUser);
  return <p>{readPromise(useCell(name))} {readPromise(useCell(email))}</p>;
});
// the app
const graphqlFetch: GraphQLFetch = ({ text, variables }) =>
  fetch(url, { method: 'POST', headers, body: JSON.stringify({ query: text, variables }) }).then((response) => response.json());
iso(`fn() => Foo`)({ graphqlStore: createGraphQLStore(), graphqlFetch });
```

- The author writes no request. The fields of the query type are fields on `Root`.
- `fn`s that receive one store share it, which is the normalized cache. A `fn` with a store of its own shares nothing.
- `name` and `email` are each a cell, and a read suspends while the store has no value.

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
- A plugin names a function of the library and gives it constant data, here the iso name of the field. The generator prints the import and the call.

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

- The store is get or create. It never removes a cell, and it has no garbage collection.
- The key of a record whose type has `id: String @id` is the ID. `Root` has one fixed key. The key of any other record is made from the key of its parent, the field, its arguments and its position in a list.
- A write sets the cell of each field that it has a value for. The store keeps what it is given and judges nothing.

## The step that the plugin adds (needs approval)

For the plan of `fn() => Foo`, the plugin returns one step, and core puts it beside the steps of `currentUser`, after them. No field reads its value.

```ts
// generated in the record plan of the `fn`, with an existing kind of step
{ kind: 'ConstructDisposableOpaqueField', field: checkOrFetch(operation), selfKey: null, data: null,
  args: { graphqlStore: { kind: 'Global', name: 'graphqlStore' }, graphqlFetch: { kind: 'Global', name: 'graphqlFetch' } } },
// operation = { text: 'query { currentUser { id name email } }', normalizationAst: [{ kind: 'Linked', field: 'currentUser', selections: [/* id, name, email */] }] }
```

- `checkOrFetch` walks the normalization AST from `Root` through the store, as the `DataChecker` upstream does. If the store has a value for each field, it does nothing. Otherwise it calls `graphqlFetch` and writes `data` of the answer into the store, through the same AST, in one write. Its cleanup drops an answer that has not arrived.
- The plugin makes the text and the normalization AST. The text has `id` where the type has one and `__typename` where the type is an interface or a union.
- The variables of the request are the variables of the `fn`, which the step receives in `args` like the globals.

```rust
// from crates/iso_value_check/src/plugin.rs. `Plugin` gets `pub steps: fn(&serde_json::Value, &[PluginFile<'_>], &PlanRecords) -> Result<Vec<AddedStep>, Diagnostic<()>>`.
/// What the plan of one `fn` constructs on one record, as the author wrote it: the fields of the author and of every plugin, and no step that a plugin added. Selections that the plan merges are one.
pub struct PlanRecords { pub fields: Vec<PlanSelection>, pub variants: BTreeMap<(EntityName, VariantName), PlanRecords> }
pub struct PlanSelection { pub parent: EntityName, pub field: SelectableName, pub arguments: BTreeMap<VariableName, ArgumentValue<PlanVariable>>, pub records: PlanRecords }
/// The generator prints `function(constant)` as the function of the step.
pub struct AddedStep { pub function: LibraryFunction, pub globals: BTreeMap<VariableName, EntityName>, pub variables: BTreeMap<VariableName, PlanVariable>, pub constant: serde_json::Value }
```

- Each plugin receives the same `PlanRecords` and returns only steps to add. A plugin never receives the steps of another plugin, and core adds the steps in the order of the plugins in the config.
- The globals of an added step count as globals of the `fn`, so TypeScript requires `graphqlFetch` where the app starts it.

## What the functions of the fields do

- `readScalar('name')` gets or creates the cell of `name` of the user in the store and returns it. `self` is the ID, as today for a struct with `@id`. A later write sets the same cell, so an open page shows the new name.
- `readLink('currentUser')` gets or creates the cell of the link and waits for the value of that link only. When the link has its first value, the selection set under it is applied to the record `{ id }`, and the reader's `PromiseWrapper` resolves. A link that changes later is not followed in v0.
- `readOptionalLink` resolves with `None` when the link is `null`. A link to a list resolves with its records in the same way, once.
- A failed request: `checkOrFetch` writes the error as the value of each field of its request that the store lacks and that it reaches through the links that exist. A cell that waits then holds a rejected `PromiseWrapper`, and a link that waits rejects, so nothing below it is constructed. The store keeps the error as it keeps a value, so a later check finds the field present and sends nothing.
- A `fn` in a selection set has a plan of its own, so it has a step of its own, which runs at each call with the variables that it captured and the arguments of the call. On `Root`, its request starts at `Root`.

```text
PageA selects currentUser { name }. PageB selects currentUser { name, email }.
One store: PageA sends its request. The check of PageB finds no `email` and sends its request. PageB shows `name` at once, and `email` suspends until the answer. If the name is new, both pages show it.
PageB again: the check finds every field and sends nothing.
A store each: each page sends its request, and neither shows the other's values.
```

## Pull requests

1. Needs approval: `Plugin` has `steps`, core has a memo with the `PlanRecords` of the plan of a `fn`, the planner appends the added steps, and the generator prints their import and call.
2. The package `@isograph/graphql` has the store, `checkOrFetch` and the functions of the fields.
3. The crate `graphql_plugin` returns the declarations, the entities of the two globals and the step.
4. The pages of `demos/pets` run, with one store for all routes or with a store for each.

## Open

- The declared type of a scalar field. Its reader gets a cell of a `PromiseWrapper` of a `String`, and no declaration says that yet.
- A link that changes after its first value. A page keeps the record that it first got.
- A `fn` in a selection set on a record other than `Root`. The check works from any record. The text of the request needs a field of `Root` that returns the record, such as `node(id)`.
- Loading again, also after an error that the store keeps. `errors` beside `data` are not kept.
- A field of the plugin on a record that an author's field supplied, and a selection that selects itself without an end. The check does not reach the first, so its field waits forever. The second has no finite text.
- A record without an ID has one key for every answer. `latestPrice { ticker }` and `latestPrice { price }` from two requests put the ticker of one answer beside the price of another.
- An older answer that arrives late overwrites newer values.
