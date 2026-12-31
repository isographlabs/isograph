# GraphQL requests and the store

The first step of a `fn` that constructs a field of the query type sends one request for the GraphQL fields that the `fn` constructs, and writes the response into a store. A nested `fn` on an object that constructs a field of this object sends a request with `node(id)` in the same way. Each GraphQL field reads from that store. The app provides the store and the function that sends a request as the globals `graphqlStore` and `graphqlFetch`. The compiler knows only fields, steps and globals. The runtime has no code for GraphQL.

## What the author and the app write

```graphql
type Query { vicePresident(id: ID!): VicePresident }
type VicePresident { id: ID!  name: String!  nickname: String }
```

```tsx
export const VicePresidentPage = iso(`
  field Root.VicePresidentPage(id: String) {
    vicePresident(id) { when Some { name, nickname } }
  }
`)(({ data }) => () => {
  const found = readPromise(useCell(data).vicePresident).Some;
  return found == null ? 'nobody' : readPromise(found.name);
});

// the app
const graphqlStore = createGraphQLStore();
const graphqlFetch: GraphQLFetch = (query, variables) =>
  fetch('/graphql', { method: 'POST', headers, body: JSON.stringify({ query, variables }) }).then((response) => response.json());
iso(`fn(id: String) => VicePresidentPage(id)`)({ graphqlStore, graphqlFetch }, '3');
```

- The value of `vicePresident`, `name` and `nickname` is a promise wrapper. A component that reads it suspends until the store has the value.
- A field takes the value that the store has when the field is constructed, and keeps it. If another response changes the store later, a component on the screen does not change. A component that is constructed after that response gets the new value.
- The value of `name` is a `string`, and the value of `nickname` is an `Option<string>`, because the schema has `String` without `!`.
- Two top-level `fn`s that receive the same store share its values. On login, the app starts its pages with a new store.

## The store

```ts
// crates/graphql_plugin/src/store.ts, which the compiler copies to __isograph/plugins/graphql/store.ts
type StoreEntry = {
  readonly read: () => PromiseWrapper<unknown>;
  /** A reader that has a value which is not pending keeps it. */
  readonly write: (value: unknown) => void;
  /**
   * Only for a pending value. Its readers get the error, and later ones wait
   * for the next write.
   */
  readonly writeError: (error: unknown) => void;
};
export type DataId = string;
export type StoreLink = { readonly __link: DataId; readonly __typename: string };
type StoreRecord = { [parentRecordKey: string]: StoreEntry };
export type GraphQLStore = { [typename: string]: { [id: DataId]: StoreRecord } };
export const ROOT_ID = '__ROOT';
export const createGraphQLStore = (): GraphQLStore => Object.create(null);
export function getOrCreateEntry(mutableStore: GraphQLStore, link: StoreLink, field: string, args: { readonly [argument: string]: unknown }): StoreEntry;
```

After the response to `vicePresident(id: "3") { id name nickname }`, the store has these entries. The comment has the value of each one:

```ts
store.Query.__ROOT['vicePresident____id___"3"']; // { __link: '3', __typename: 'VicePresident' }
store.VicePresident['3'].name;                   // the name in the response
store.VicePresident['3'].nickname;               // null
```

- The names and the keys are those of the store upstream, in [`IsographEnvironment.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/IsographEnvironment.ts) and [`cache.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts).
- The store has one entry for each field of each object, with the arguments of the field. It finds an object by its type and then by its ID. The query type has one object, with the ID `__ROOT`.
- The key of an entry is the field, and then `____<argument>___<value>` for each argument in the order of the schema. The value is the one that the server receives, so an `Option` is its value or `null`. Unlike upstream, each value is written with `JSON.stringify`, so `null` and `"null"` have different keys.
- The objects of the store have no prototype, so `constructor` is an ID like any other.
- An object whose type has no field `id: ID!` has a generated ID. Upstream also takes an `id` of another type, if the response has one. See [Objects without an ID](#objects-without-an-id).
- `GraphQLStore` is an opaque type of the plugin. `Plugin::entity` returns the file `store.ts` and the type that it exports, so a field can have the global parameter `graphqlStore: GraphQLStore`.
- `getOrCreateEntry` creates the entry if the store does not have it. The function of a field and the step both call it. An entry is pending until its first write. `read` returns the pending value or the last one that was written. `writeError` gives the error to the readers of the pending value and makes the entry pending again, so later readers wait for the next response.
- A value is what the server sent, also `null`. The value of a link is a `StoreLink` or `null`, and the value of a list of links is a list of `StoreLink`s. Its `__typename` is the type that the schema has for the field. The function of a field makes an `Option` from the value.
- A link does not follow the store. The selection set is constructed once, for the object or the objects that the link has at that time. The cleanup of the `fn` disposes them. If the cleanup runs before the link has a value, they are disposed as soon as they are constructed.
- The store never removes an entry.

### Objects without an ID

```graphql
type Query { pet(id: ID!): Pet }
type Pet { id: ID!  stats: PetStats!  walks(year: Int!): [Walk!]! }
type PetStats { weight: Int! }
type Walk { minutes: Int! }
```

`PetStats` and `Walk` have no field `id: ID!`. The step makes the ID of such an object from the link that leads to it: `<type of the parent>:<ID of the parent>.<field>`, then `.<index>` in a list, then the arguments as in the key of an entry.

```ts
store.Pet['3'].stats;                                     // { __link: 'Pet:3.stats', __typename: 'PetStats' }
store.PetStats['Pet:3.stats'].weight;                     // 12
store.Walk['Pet:3.walks.0____year___2020'].minutes;       // 30, the first walk of 2020
```

- In iso, such a type is an opaque type and not a struct, because the author has no ID to select. Its value is the generated ID, a `string`. The type is the export `DataId` of `store.ts`. A selection of `id` is the error of a field that does not exist. If the type has a field `id` of another type, such as `id: ID`, that field is a field like the others.
- A link to such an object does not change while the object is there, so a later response writes the new values into the same entries. If the order of a list changes, the values move between the objects.
- The query type is always such an opaque type. Each link to it has the ID `__ROOT`, so `pet(id) { query { version } }` and `version` on `Root` read the same entry.
- A nested `fn` on such an object sends no request, because no request can find the object with `node(id)`.

```rust
// crates/graphql_plugin/src/schema.rs
/// Where the ID of an object in the store comes from.
enum ObjectId {
    /// From the field `id: ID!`.
    Field,
    /// The query type has one object, which always has the same ID.
    Root,
    /// From the link that leads to the object.
    Generated,
}
/// `None` if the schema has no object type `name`.
#[memo] fn object_id(db, client, config, name: EntityName) -> Option<ObjectId>;
```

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
    files: vec![file, /* `fetch.ts` */],
}
```

The step is not a field, so no selection can contain it. `GraphQLFetch` is an opaque type of the plugin, like `GraphQLStore`. The app has to pass both globals to each top-level `fn` if its plan, or the plan of a nested `fn` that it reaches, has the step. The plugin generates the file of the function. Its name is the type of the object that has the fields. The compiler adds a hash of the content:

```ts
// __isograph/plugins/graphql/requests/Query_<hash>.ts, shortened
export const request = sendRequest(
  'query ($v0: ID!) { vicePresident__v0: vicePresident(id: $v0) { id name nickname } }',
  'Query', // where the request starts: `Query` or `Node`
  'Query', // the type of the object that has the fields below
  [{ responseKey: 'vicePresident__v0', field: 'vicePresident', args: [['id', 0]], link: { type: 'VicePresident', id: 'Field', selections: [/* name, nickname */] } }],
);
```

```ts
// the first step of the generated plan of the top-level `fn`, shortened
{
  kind: 'ConstructDisposableOpaqueField',
  field: request,
  args: [
    ['variables', { kind: 'List', value: [{ kind: 'Variable', index: 0 }] }],
    ['graphqlFetch', { kind: 'Global', name: 'graphqlFetch' }],
    ['graphqlStore', { kind: 'Global', name: 'graphqlStore' }],
  ],
}
```

- A page shows the values of the store at once and always sends its query; the response goes into the store, and a page that already has its values keeps them until it is opened again. Two steps do not share a request.
- Each link in the text has `id` if the type has the field `id: ID!`, because the store needs it for the key. A link to any other type has only what the plan selects. If the plan selects nothing on it, the link has `__typename`, as upstream, because GraphQL does not allow an empty selection set. Nothing reads this value.
- Each argument in the text is a variable, also when the author wrote a constant. One value that the schema wants as `ID!` in one place and as `String!` in another is two variables.
- A field that is selected twice with the same arguments is in the text once. A field with arguments has an alias made of its variables, so the same field can be in the text with other arguments.
- An `Option` in the variables is sent as its value or as `null`.
- The step writes the fields of an object before the link to the object.
- Nothing reads the value of the step. If its cleanup runs before the response arrives, nothing is written.
- If the promise of `graphqlFetch` rejects, its reason is the error of the request. If the response has `errors`, the error is `new Error('The GraphQL request failed.', { cause: errors })`, and `data` is not written. The step writes the error into each field of the request that is pending and that it reaches from the query type, or from the object of the nested `fn`, through the links in the store. A field that has a value keeps it.
- A page that is opened again after a failed request suspends until the new response arrives, because the fields without a value are pending again after the error.
- If two requests for the same pending field are running and the first one fails, the field throws the error, also if the other response has the value. A component that is constructed later gets the value.
- The last response that arrives decides the value of a field. If the response of an older call arrives after the one of a newer call, the store keeps the older value.
- A nested `fn` has a plan of its own. If this plan constructs a field of the query type, it has a step of its own, which sends a request at each call.
- A nested `fn` captures the value of a field that the enclosing selection set selects with equal arguments and an equal selection set, so its plan does not construct that field. In `field Root.Page { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, the plan of `refresh` has no step. A call of `refresh` returns the captured value, sends no request and does not fetch again.

### A nested `fn` on an object

```graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  vicePresident(id: ID!): VicePresident }
type VicePresident implements Node { id: ID!  name: String!  homeState: String! }
```

```tsx
export const RevealHomeState = iso(`
  field VicePresident.RevealHomeState {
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
- The query type needs the field `node(id: ID!): Node`, and the type of the object has to implement `Node` and to have the field `id: ID!`. Otherwise there is no such step, and the fields suspend until another request writes them.
- If `node` is `null`, the error is `new Error('The server has no VicePresident with the ID 3.')`. Each field of the request without a value gets it, as for a response with `errors`.
- If the plan also reaches a field of the query type, it has two steps, and each one sends a request.

## What is not built

A page waits forever for a field of the schema that no request contains. The compiler reports no error. This happens in these cases:

- A field that is not from the plugin leads to an object of the schema. No query contains the fields of that object, also if the field is selected inside a query. Only a nested `fn` on that object requests the fields that it constructs.
- A nested `fn` is on an object whose type does not implement `Node` or has no field `id: ID!`, or the query type does not have the field `node(id: ID!): Node`. The nested `fn` sends no request for the object. This includes an object of the query type that a link leads to.
- A nested `fn` is around the `when` of a link that can be `null`, as in `vicePresident(id) { load: fn() => when Some { homeState } }`. This nested `fn` is on the `Option` and not on the object, and sends no request. In `vicePresident(id) { when Some { load: fn() => homeState } }`, the nested `fn` is on the object and sends one.
- A component contains itself through a link, such as `field Person.Tree { name, friend { Tree } }`. The query covers one level: it has the fields of the person, and only the ID of the friend.
- A page is constructed for an object that the store has in a link or a list, and the response of the page has another object there. The fields of the first object that had no value stay pending.
- A page waits for a field of an object, and the response of another page changes the link that led to this object. If the request of the first page then fails, its error goes to the fields of the new object. The field of the first object stays pending.

These parts do not exist either:

- An end for objects that lead back to themselves. If the store has a person whose `friend` is the same person, the runtime constructs `Tree` again and again, and the page throws a `RangeError`.
- Fields whose type is a union, an interface, an enum, a custom scalar, or a list of objects that can be `null` or contain `null`.
- Garbage collection of the store.
- Mutations and subscriptions.
