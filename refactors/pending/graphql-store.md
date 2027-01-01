# GraphQL requests and the store

The first step of a `fn` that constructs a field of the query type sends one request for the GraphQL fields that the `fn` constructs, and writes the response into a store. A nested `fn` on an object that constructs a field of this object sends a request with `node(id)` in the same way. Each GraphQL field reads from that store. The app provides the store and the function that sends a request as the globals `graphqlStore` and `graphqlFetch`. The compiler knows only fields, steps and globals. The runtime has no code for GraphQL.

## What the author and the app write

```graphql
type Query { vicePresident(id: ID!): VicePresident }
type VicePresident { id: ID!  name: String!  nickname: String }
```

```tsx
export const VicePresidentPage = iso(`
  field Root.VicePresidentPage(id: String) => {
    match vicePresident(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => { name, nickname }
        }
      }
    }
  }
`)(({ data }) => () => {
  const found = useCell(useCell(data).vicePresident);
  if (found.kind === 'Async.Pending') {
    return 'Loading…';
  }
  if (found.value.kind === 'Result.Err') {
    return 'The request failed.';
  }
  return found.value.value.kind === 'Option.None' ? 'nobody' : <Name name={found.value.value.value.name} />;
});
const Name = ({ name }: { name: ReadonlyCell<Async<Result<string>>> }) => {
  const value = useCell(name);
  return value.kind === 'Async.Ready' && value.value.kind === 'Result.Ok' ? value.value.value : null;
};

// the app
const graphqlStore = createGraphQLStore();
const graphqlFetch: GraphQLFetch = (query, variables) =>
  fetch('/graphql', { method: 'POST', headers, body: JSON.stringify({ query, variables }) }).then((response) => response.json());
iso(`fn(id: String) => VicePresidentPage(id)`)({ graphqlStore, graphqlFetch }, '3');
```

- The value of `vicePresident`, `name` and `nickname` is a cell of an `Async<Result<…>>`. It is `Async.Pending` until the store has the value, and a component that reads it renders again when the store gets another value.
- The value in the `Ok` of `name` is a `string`, and the one of `nickname` is an `Option<string>`, because the schema has `String` without `!`.
- Two top-level `fn`s that receive the same store share its values. On login, the app starts its pages with a new store.

## The store

```ts
// crates/graphql_plugin/src/store.ts, which the compiler copies to __isograph/plugins/graphql/store.ts
type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly write: (value: unknown) => void;
  /** Makes a pending value an error until the next `write` or `clearError`. */
  readonly writeError: () => void;
  /** The value is pending again if the cell has an error. */
  readonly clearError: () => void;
};
export type GraphQLStore = {
  readonly cell: (type: string, id: string | null, field: string, args: { readonly [argument: string]: unknown }) => StoreCell;
};
export function createGraphQLStore(): GraphQLStore;
```

- The store has one cell for each field of each object, with the arguments of the field. The key of an object is its type and its ID. The query type has the ID `null`.
- `GraphQLStore` is an opaque type of the plugin, so a field can have the global parameter `graphqlStore: GraphQLStore`. `Plugin::entity` returns `store.ts` with this type, and also the files with the functions that the generated files use, such as `readField.ts`. The compiler always writes the files of a type.
- `cell` creates the cell if the store does not have it. A cell is pending until its first write.
- A value is what the server sent, also `null`. The value of a link is the ID of the object, `null`, or a list of IDs. The function of a field makes an `Option` from it.
- A link follows its value. If the ID changes, the selection set is constructed for the new object, and then the cleanup of the previous one runs.
- The store never removes a cell.

## The step

```ts
// crates/graphql_plugin/src/fetch.ts
export type GraphQLFetch = (text: string, variables: { readonly [name: string]: unknown }) => Promise<unknown>;
```

The plugin adds one step to each plan of a `fn` that constructs a field of the query type, in the plan itself or in a nested plan. The step is the first one of the plan. The compiler calls `Plugin::additions` with the key of the plan, and the plugin returns:

```rust
// shortened
let file = PluginFile::hashed("requests/Query", TypeScriptArtifact(/* the text of the file below */));
WithFiles {
    value: vec![Addition {
        plan: PlanIndex(0),
        index: StepIndex(0),
        step: PluginStep {
            function: file.export("request"),
            directive_set: SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default()),
            arguments: ("variables", ArgumentValue::List(/* the value of each variable of the request */)),
            globals: [("graphqlStore", "GraphQLStore"), ("graphqlFetch", "GraphQLFetch")],
        },
    }],
    files: vec![file],
}
```

The step is not a field, so no selection can contain it. `GraphQLFetch` is an opaque type of the plugin, like `GraphQLStore`. The app has to pass both globals to each top-level `fn` if its plan, or the plan of a nested `fn` that it reaches, has the step. The plugin generates the file of the function. Its name is the type of the object that has the fields. The compiler adds a hash of the content:

```ts
// __isograph/plugins/graphql/requests/Query_<hash>.ts, shortened
export const request = sendRequest(
  'query ($v0: ID!) { vicePresident__v0: vicePresident(id: $v0) { id name nickname } }',
  'Query', // where the request starts: `Query` or `Node`
  'Query', // the type of the object that has the fields below
  [{ responseKey: 'vicePresident__v0', field: 'vicePresident', args: [['id', 0]], link: { type: 'VicePresident', selections: [/* name, nickname */] } }],
  [(value) => value], // makes the value of each variable for the server, here of `$v0`
);
```

```ts
// the first step of the generated plan of the top-level `fn`, shortened
{
  kind: 'ConstructDisposableOpaqueField',
  field: request,
  args: [
    { name: 'variables', value: { kind: 'List', value: [{ kind: 'Variable', index: 0 }] } },
    { name: 'graphqlFetch', value: { kind: 'Global', name: 'graphqlFetch' } },
    { name: 'graphqlStore', value: { kind: 'Global', name: 'graphqlStore' } },
  ],
}
```

- The step always sends its request. It does not read the store first, and two steps do not share a request.
- Each link in the text has `id`, because the store needs it for the key.
- If a component contains itself through a link, such as `field Person.Tree => { name, friend { Tree } }`, the query would be infinitely large, and `additions` returns the error ``A query is infinitely large, because the selection set of `Person.friend` contains itself.`` at the name `friend` in the schema. The error does not say which component has to change. It is also an error if the data ends, such as a person whose `friend` is `null`. A nested `fn` in the cycle starts another request, so `friend { load: fn() => Tree }` is no error.
- Each argument in the text is a variable, also when the author wrote a constant. One value that the schema wants as `ID!` in one place and as `String!` in another is two variables.
- A field that is selected twice with the same arguments is in the text once. A field with arguments has an alias made of its variables, so the same field can be in the text with other arguments.
- An `Option` in the variables is sent as its value or as `null`. The compiler generates the conversion of each variable from its type in the schema. For `[Int]`, it is `inputOption(inputList(inputOption((value) => value)))`.
- The step writes the fields of an object before the link to the object.
- Nothing reads the value of the step. If its cleanup runs before the response arrives, nothing is written.
- The request has failed if the promise of `graphqlFetch` rejects, or if the response has `errors` or no `data`. Nothing of the response is written. The step calls `writeError` for each field of the request that has no value and that it reaches from the query type, or from the object of the nested `fn`, through the links in the store. A field that has a value keeps it. Nothing keeps the error of the request.
- If a function of an author throws while the response is written, the request has not failed. The exception is an unhandled rejection.
- Before the step sends its request, each field of the request that has an error is pending again. A page that is opened again after a failed request is therefore pending until the new response arrives.
- If a call made the error of a field pending again and is cleaned up before its response arrives, the field stays pending. A page that showed the error then waits until another request writes the field.
- If a request fails while another one for the same field is running, and the field has no value, the field is `Result.Err` until the response of the other one arrives.
- The last response that arrives decides the value of a field. If the response of an older call arrives after the one of a newer call, the store keeps the older value.
- A nested `fn` has a plan of its own. If this plan constructs a field of the query type, it has a step of its own, which sends a request at each call.
- A nested `fn` captures the value of a field that the enclosing selection set selects with equal arguments and an equal selection set, so its plan does not construct that field. In `field Root.Page => { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, the plan of `refresh` has no step. A call of `refresh` returns the captured value, sends no request and does not fetch again.

### A nested `fn` on an object

```graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  vicePresident(id: ID!): VicePresident }
type VicePresident implements Node { id: ID!  name: String!  homeState: String! }
```

```tsx
export const RevealHomeState = iso(`
  field VicePresident.RevealHomeState => {
    name
    loadHomeState: fn() => { name, homeState }
  }
`)(({ data }) => () => { /* a button that calls loadHomeState */ });
```

```ts
// __isograph/plugins/graphql/requests/VicePresident_<hash>.ts, shortened
export const request = sendRequest(
  'query ($id: ID!) { node(id: $id) { ... on VicePresident { id homeState } } }',
  'Node',
  'VicePresident',
  [{ responseKey: 'homeState', field: 'homeState', args: [], link: null }],
  [],
);
```

```rust
// crates/graphql_plugin/src/request.rs
/// The object whose fields a request has.
enum RequestRoot {
    /// The query type.
    Query,
    /// The record of the nested `fn`. The request finds it with
    /// `node(id: $id)`.
    Node,
}
fn request(db, client, config, root: &LoadablePlanKey, request_root: RequestRoot) -> DiagnosticResult<Option<Request>>;
```

- The function of the step receives the record of the nested `fn` as `self`. The variable `$id` is `self.id`, and the response is written to the object with this type and ID.
- `name` is not in the text, because `loadHomeState` captures it, so the plan has no step for it.
- The type of the object is the entity of the first field in the plan that is not on every type. All these fields are on one record, so they have the same entity.
- The query type needs a field `node` for which the query `node(id: $id)` is valid, such as `node(id: ID!): Node`. Its type is `Node` or `Node!`, the type of `id` is `ID!` or `ID`, and each other argument can be `null` or has a default value. The type of the object has to implement `Node`. Otherwise there is no such step, and the fields are pending until another request writes them.
- If `node` is `null`, the request has failed, as for a response with `errors`.
- If the plan also reaches a field of the query type, it has two steps, and each one sends a request.

## What is not built

A page waits forever for a field of the schema that no request contains. The compiler reports no error. This happens in these cases:

- A field that is not from the plugin leads to an object of the schema. No query contains the fields of that object, also if the field is selected inside a query. Only a nested `fn` on that object requests the fields that it constructs.
- A nested `fn` is on an object whose type does not implement `Node`, or the query type has no field `node` for which the query `node(id: $id)` is valid. The nested `fn` sends no request for the object.
- A nested `fn` is around the `when` of a link, as in `vicePresident(id) { load: fn() => when Ready { … } }`. This nested `fn` is on the `Async` and not on the object, and sends no request. In the arm `Some => { load: fn() => homeState }` of a `match`, the nested `fn` is on the object and sends one.
- Another request changes a link to an object, or adds an object to a list, without the fields that a mounted page reads from that object.

These parts do not exist either:

- An end for objects that lead back to themselves through a field that is not from the plugin. In `field Person.Tree => { name, neighbor { Tree } }`, if the function of `neighbor` returns the same person, the runtime constructs `Tree` again and again, until the call of the `fn` throws a `RangeError`.
- Fields whose type is an object without an ID, a union, an interface, an enum, a custom scalar, or a list of objects that can be `null` or contain `null`.
- Garbage collection of the store.
- Mutations and subscriptions.
