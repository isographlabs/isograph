# GraphQL requests and the store

The first step of a `fn` that constructs GraphQL fields sends one request for them, and writes the response into a store. A field that is not from the plugin and that leads to an object, such as a linked client field, sends a request of its own for the fields that are selected on this object. Each GraphQL field reads from that store. If the store does not have the value yet, the field suspends until a response has it, or until the request of its plan fails. The app provides the store and the function that sends a request as the globals `graphqlStore` and `graphqlFetch`. The compiler knows only fields, steps and globals. The runtime has no code for GraphQL.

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

- The value of `vicePresident`, `name` and `nickname` is a promise wrapper. A component that reads it suspends until the response arrives, unless the store has the value.
- A field takes the value once and keeps it. If another response changes the store later, a component on the screen does not change. A component that is constructed after that response gets the new value.
- The value of `name` is a `string`, and the value of `nickname` is an `Option<string>`, because the schema has `String` without `!`.
- Two top-level `fn`s that receive the same store share its values. On login, the app starts its pages with a new store.

## The store

```ts
// crates/graphql_plugin/src/store.ts, which the compiler copies to __isograph/plugins/graphql/store.ts
export type DataId = string;
export type StoreLink = { readonly __link: DataId; readonly __typename: string };
type StoreRecord = { [parentRecordKey: string]: unknown };
export type GraphQLStore = {
  readonly data: { [typename: string]: { [id: DataId]: StoreRecord } };
  /** The fields that wait for a value of a record. */
  readonly subscriptions: Set<{ readonly link: StoreLink; readonly callback: () => void }>;
  /** The requests of the plans that run now. The last one is the innermost. A field that waits fails with it. */
  readonly requests: Array<Promise<void>>;
};
export const ROOT_ID = '__ROOT';
export const createGraphQLStore: () => GraphQLStore;
export function getOrInsertRecord(mutableStore: GraphQLStore, link: StoreLink): StoreRecord;
/** The IDs of the records that a response has, for each type. */
export type EncounteredIds = Map<string, Set<DataId>>;
function subscribeToAnyChangesToRecord(store: GraphQLStore, link: StoreLink, callback: () => void): () => void;
export function callSubscriptions(store: GraphQLStore, encounteredIds: EncounteredIds): void;
/** `construct` with the request that is the innermost one now. */
function withInnermostRequest<V, C>(store: GraphQLStore, construct: (value: V) => C): (value: V) => C;
export const getParentRecordKey: (field: string, args: ReadonlyArray<readonly [name: string, value: unknown]>) => string;
```

After the response to `vicePresident(id: "3") { id name nickname }`, `data` has these values:

```ts
{
  Query: { __ROOT: { 'vicePresident____id___"3"': { __link: '3', __typename: 'VicePresident' } } },
  VicePresident: { '3': { id: '3', name: 'the name in the response', nickname: null } },
}
```

- The store has one value for each field of each object, with the arguments of the field. It finds an object by its type and then by its ID. The query type has one object, with the ID `__ROOT`.
- The key of a value is the field, and then `____<argument>___<value>` for each argument in the order of the schema. The value of an argument is the one that the server receives, so `Option.Some` is its value. `Option.None` leaves the argument out of the request, and is `null` in the key.
- A value is what the server sent, also `null`. The value of a link is a `StoreLink` or `null`, and the value of a list of links is `null` or a list of `StoreLink`s and `null`s. Each `null` keeps its place in the list, as upstream, so the index in a generated ID is the one in the response. The `__typename` of a link is the type that the schema has for the field.
- `GraphQLStore` is an opaque type of the plugin. `Plugin::entity` returns the file `store.ts` and the type that it exports, so a field can have the global parameter `graphqlStore: GraphQLStore`.
- The store never removes a value.

The shape, the names and the keys are those of the store upstream, in [`IsographEnvironment.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/IsographEnvironment.ts) and [`cache.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts). These are the differences:

- Each value of an argument is written with `JSON.stringify` in the key. Otherwise `null` and `"null"` have the same key.
- `stableCopy` does not exist. It sorts the keys of an object, and here the compiler decides the order of the arguments.
- A field finds its request in `store.requests`. Upstream passes the request from the reader of a component to its fields, but a step of a plan cannot give a value to the fields of the plan.
- `data`, the map of the records by ID and each record have no prototype. An ID comes from the server and can be `constructor` or `__proto__`. With a prototype, `normalize` would write into a built-in object.
- `callSubscriptions` receives each record that the response has. Upstream compares the old and the new values, and it receives only the records that changed. Here a field that waits looks into the store again itself.
- `callSubscriptions` calls only the callbacks of these records. Upstream also calls those of the other records of the same types, because it compares the result of `has` with `null`.
- A field has one subscription until it has its value or an error. Upstream ends the subscription at the first change of the record, and the component renders and subscribes again. The function of a field does not run again. Upstream keeps the subscription if the request fails.
- If a response has neither `data` nor `errors`, the request fails with the error `Network response had no data`. Upstream writes `null` for each field, which would replace good values in the store.
- If the server has no object with the ID of a `node` request, `node` is `null`, and the request fails. Upstream writes `null` for the link, and a component that needs a field without a value waits forever, although the request has ended.
- The store always has the name `Query` for the query type. Upstream has the name from the schema.
- If the cleanup runs before the response arrives, the request fails too. Upstream does not write the response, but its promise resolves.
- The `id` in a response is the ID of the object only if it is a string. Upstream takes each value that is not `null`. If the `id` of a type is an object, all objects of the type share one record there.
- There are no layers and no garbage collection. Only a field without a value has a subscription, so a component on the screen keeps its values.

### Objects without an ID

```graphql
type Query { pet(id: ID!): Pet }
type Pet { id: ID!  stats: PetStats!  walks(year: Int!): [Walk!]! }
type PetStats { weight: Int! }
type Walk { minutes: Int! }
```

`PetStats` and `Walk` have no field `id`. As upstream, `normalize` makes the ID of such an object from the link that leads to it: `<type of the parent>:<ID of the parent>.<field>`, then `.<index>` in a list, then the arguments as in the key of a value. The store has these values after a response:

```ts
{
  Pet: {
    '3': {
      id: '3',
      stats: { __link: 'Pet:3.stats', __typename: 'PetStats' },
      walks____year___2020: [{ __link: 'Pet:3.walks.0____year___2020', __typename: 'Walk' }],
    },
  },
  PetStats: { 'Pet:3.stats': { weight: 12 } },
  Walk: { 'Pet:3.walks.0____year___2020': { minutes: 30 } },
}
```

- In iso, a type without the field `id: ID!` is an opaque type and not a struct, because a struct needs an ID that each object has. Its value is the ID that the store has for the object. The type is the export `DataId` of `store.ts`.
- If the type has a field `id` of another type, such as `id: ID`, the author can select it like the other fields. If the value is a string, it is the ID of the object, as upstream. Otherwise, as with `null` or with `id: Int!`, the object has a generated ID.
- A link to an object with a generated ID does not change while the object is there, so a later response writes the new values into the same record. If the order of a list changes, the values move between the objects.
- The query type is always such an opaque type. Each link to the type `Query` has the ID `__ROOT`, as upstream, so `pet(id) { query { version } }` and `version` on `Root` have the same value. If the schema has another name for the query type, as in `schema { query: query_root }`, the generated files still have the name `Query` for it, so the store has it as `Query`.
- No request can find an object of an opaque type with `node(id)`. A nested `fn` on it, or a linked client field that leads to it, is therefore a compile error if it selects a GraphQL field there. The query type is an exception, because a request for its fields needs no ID.

### The function of a field

The plugin generates one file for each object type, with one function for each field:

```ts
// __isograph/plugins/graphql/Query$fields.ts and VicePresident$fields.ts, shortened
export const Query$vicePresident = store.readLink('Query', 'vicePresident', [['id', input.value]], store.option(store.record<VicePresident>));
export const VicePresident$nickname = store.readScalar('VicePresident', 'nickname', [], store.option(store.value<string>));
```

The third argument is the list of the arguments, in the order of the schema. Each one has its name and the function that makes the value for the server from the value in iso. The last argument makes the value that a reader receives: an `Option`, a variant of an enum, a record with the ID of a link, or only this ID if the type is opaque. The function returns a promise wrapper:

- If the store has a value for the field, also `null`, the wrapper has this value at once.
- Otherwise the function subscribes to the record. After each response that has the record, it looks into the store again. The wrapper gets the value as soon as the store has it, whichever request brought it.
- If the request that is the last one in `store.requests` at the time of the call fails, the wrapper has the error of this request. If this request succeeds without the value, the wrapper keeps waiting.
- If the response of another page brings a link, its selection set is constructed after the plan has run. The function of the link takes the last request in `store.requests` at its call, and adds it to `store.requests` again while it constructs the selection set. So the fields below the link fail with the request of their own page.
- The subscription is removed when the wrapper has a value or an error.

The selection set under a link is constructed once, for the object or the objects that the wrapper gets. The cleanup of the `fn` disposes them.

## The step

```ts
// crates/graphql_plugin/src/fetch.ts
export type GraphQLFetch = (text: string, variables: { readonly [name: string]: unknown }) => Promise<unknown>;
```

The plugin adds two steps to the plan of a `fn`, and to the plan of the records of each field or member that is not from the plugin, if this plan constructs GraphQL fields. [Where a request starts](#where-a-request-starts) has the rule. The first step of the plan sends the request and adds its promise to `store.requests`. The last step removes the promise. A plan runs synchronously, so the last promise in `store.requests` belongs to the innermost plan with a request that runs. The compiler calls `Plugin::additions` with the key of the plan of the `fn`, and the plugin returns:

```rust
// shortened
let file = PluginFile::hashed("requests/Query", TypeScriptArtifact(/* the text of the file below */));
WithFiles {
    value: vec![
        Addition {
            plan: PlanIndex(0), // the plan that sends the request
            index: StepIndex(0),
            step: PluginStep {
                function: file.export("request"),
                directive_set: SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default()),
                arguments: ("variables", ArgumentValue::List(/* the value of each variable of the request */)),
                globals: [("graphqlStore", "GraphQLStore"), ("graphqlFetch", "GraphQLFetch")],
            },
        },
        Addition {
            plan: PlanIndex(0),
            index: StepIndex(plans[0].nested.len()), // after the last step
            step: PluginStep { function: fetch_file().export("endRequest"), globals: [("graphqlStore", "GraphQLStore")], .. },
        },
    ],
    files: vec![file, /* `fetch.ts` */],
}
```

The steps are not fields, so no selection can contain them. `GraphQLFetch` is an opaque type of the plugin, like `GraphQLStore`. The app has to pass both globals to each top-level `fn` if its plan, or the plan of a nested `fn` that it reaches, has the steps. The plugin generates the file of `request`. Its name is the type of the object that has the fields. The compiler adds a hash of the content:

```ts
// __isograph/plugins/graphql/requests/Query_<hash>.ts, shortened
export const request = sendRequest(
  'query ($v0: ID!) { vicePresident____id___v_v0: vicePresident(id: $v0) { id name nickname } }',
  [
    {
      kind: 'Linked',
      fieldName: 'vicePresident',
      arguments: [['id', 'v0']], // the variable `$v0`
      concreteType: 'VicePresident',
      selections: [
        { kind: 'Scalar', fieldName: 'id', arguments: [] },
        { kind: 'Scalar', fieldName: 'name', arguments: [] },
        { kind: 'Scalar', fieldName: 'nickname', arguments: [] },
      ],
    },
  ],
  [input.value], // for each variable, the function that makes the value for the server
);
```

The second argument is the normalization AST. Its nodes are those of upstream, and it starts at the query type. The function `normalize` of `fetch.ts` walks through it, writes the response into the store and collects the records that it writes. Then `callSubscriptions` calls the callback of each subscription to one of these records. A key that the response lacks is written as `null`.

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

- A page shows the values of the store at once and always sends its request. Two steps do not share a request.
- The compiler adds `id` to the selections of each link and of a `node` request, because the store needs it for the key. As upstream, this `id` is a field like the others, so the normalization AST and the store have it too. The compiler does so if the type has a field `id` without arguments whose type is made of scalars or enums, such as `ID!`, `ID` or `Int!`.
- If a link would have no selections, it has `__typename`, as upstream, because GraphQL does not allow an empty selection set. Nothing reads this value.
- Each argument in the text is a variable, also when the author wrote a constant. One value that the schema wants as `ID!` in one place and as `String!` in another is two variables.
- A field that is selected twice with the same arguments is in the text once. A field with arguments has an alias made of its arguments and their variables, as upstream, so the same field can be in the text with other arguments.
- The value of a variable is converted according to its type in the schema, with functions of `input.ts`. The function for `[Species!]`, where `Species` is an enum, is `input.option(input.list(input.enumValue))`. An enum value is sent as its name in the schema, such as `DOG` for `Species.DOG`. The value of a custom scalar is sent as it is, and a field with a custom scalar has the value that the server sent. If the type of the scalar is a `struct` of the project, its members are sent sorted by name, so the key does not depend on the order in which the author writes them. The functions of the fields use the same ones for the key in the store.
- `Option.Some` is sent as its value. For `Option.None`, the variable is missing, so a default value of the schema applies. A variable can be missing only if its type can be `null`, and this is so for each `Option`. In a list, `Option.None` is `null`, because the other items keep their places.
- Nothing reads the value of the step. If its cleanup runs before the response arrives, the request fails with `new Error('The cleanup ran before the GraphQL response arrived.')`. Nothing is written, and the fields of this plan stop waiting. If the response of another page has the value of such a field first, the field constructs its selection set and cleans it up at once.
- If the promise of `graphqlFetch` rejects, its reason is the error of the request. If the response has `errors`, the error is `new Error('Network response had errors', { cause: response })`, as upstream. A request that fails writes nothing. Each field of its plan that still waits has its error, and a field with a value from the store keeps the value.
- The last response that arrives decides the value of a field. If the response of an older call arrives after the one of a newer call, the store keeps the older value.
- A nested `fn` has a plan of its own. If this plan constructs GraphQL fields, it has the two steps, and each call sends a request.
- A nested `fn` captures the value of a field that the enclosing selection set selects with equal arguments and an equal selection set, so its plan does not construct that field. In `field Root.Page { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, the plan of `refresh` sends no request. A call of `refresh` returns the captured value, sends no request and does not fetch again.

### Where a request starts

A request starts at the plan of a `fn`, and at the plan of the records of each step that is a field or a member and is not from the plugin. It contains the GraphQL fields of this plan, and the fields below them, up to the next plan at which a request starts. A plan without GraphQL fields has no request, and no plan has more than one. Equal steps have one plan, so they have one request.

```graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  pet(id: ID!): Pet! }
type Pet implements Node { id: ID!  name: String!  age: Int! }
```

```ts
export const favoritePet = iso(`field Root.favoritePet to Pet`)(() =>
  applyDirectly(brand<Pet>({ id: '3' })),
);
iso(`fn() => { pet("1") { name }, favoritePet { age } }`);
```

The plan of this `fn` sends the first query, and the plan of the records of `favoritePet` sends the second one:

```graphql
query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { id name } }
query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { age id } } }
```

The steps run in this order, and `store.requests` has these promises after each of them:

```text
request of the page     [page]
favoritePet
  request of its plan   [page, favoritePet]
  age                   [page, favoritePet]    fails with favoritePet
  endRequest            [page]
pet                     [page]                 fails with page
endRequest              []
```

- If a field leads to a list, each object of the list sends a request.
- The type of the record is the type that has the GraphQL fields of the plan. An `Option<Pet>` counts as `Pet`. If the record is `None`, the first step sends nothing and adds a resolved promise, which the last step removes.
- If the type is `Root` or the query type, the request is a query for its fields. Otherwise the request finds the object with `node(id)`. For this, the query type needs the field `node(id: ID!): Node`, and the type has to implement `Node` and to have the field `id: ID!`.
- If the request can do neither, `additions` returns an error at the name of the field in its declaration, or without a place for a nested `fn`. In the example, if `Pet` does not implement `Node`:

```text
`Root.favoritePet` leads to `Pet`, but no query can ask for `age` there, because `node(id: ID!): Node` cannot find a `Pet`.
```

- An enum other than `Option` around a GraphQL object, such as `enum Found { Pet(Pet), Nothing }`, has this error too, if a GraphQL field is selected inside it. The built-in `Result<Pet, String>` has the same error.
- If a link leads back to a plan that contains it in the same request, the query has no end, and `additions` returns an error. For `field Pet.PetCard { name, potentialBestFriends { PetCard } }`, the error is at the name `potentialBestFriends` in the schema:

```text
A query has no end, because the selection set of `Pet.potentialBestFriends` contains itself.
```

- The error does not contain the component that selects itself, because a plan has the fields of all components together.
- A cycle through a nested `fn` or through a field that is not from the plugin is no error, because a new request starts there and each request has an end.

```rust
// crates/graphql_plugin/src/request.rs
/// The object whose fields a request has.
enum RequestRoot {
    /// The query type.
    Query,
    /// The record of the plan. The request finds it with `node(id: $id)`.
    Node,
}
/// Each request that one of `plans` sends, with the plan that sends it.
fn requests(db, client, config, plans: &[ReachedPlan]) -> DiagnosticResult<Vec<(PlanIndex, Request)>>;
```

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
  'query ($id: ID!) { node____id___v_id: node(id: $id) { ... on VicePresident { homeState id } } }',
  [
    {
      kind: 'Linked',
      fieldName: 'node',
      arguments: [['id', 'id']], // the variable `$id`
      concreteType: 'VicePresident',
      selections: [
        { kind: 'Scalar', fieldName: 'homeState', arguments: [] },
        { kind: 'Scalar', fieldName: 'id', arguments: [] },
      ],
    },
  ],
  [], // no variable except `$id`
);
```

- The function of the step receives the record of the plan as `self`. The variable `$id` is `self.id`. As upstream, the response is written from the query type, so the store also has the link `node____id___"3"` in `__ROOT` of `Query`.
- `name` is not in the text, because `loadHomeState` captures it, so the plan has no step for it.
- If the server no longer has the object, `node` is `null`, and the request fails with `new Error('The server has no VicePresident with the ID 3.', { cause: response })`. Nothing is written. Only the fields without a value have this error.

## What is not built

If a page is constructed for an object that the store has in a link, the store does not have all of its fields, and the response has another object in this link, each field without a value stays suspended until another response has it. The page keeps the first object, and the response has only the fields of the second one.

These parts do not exist either:

- An end for objects that lead back to themselves through a field that is not from the plugin. In `field Pet.Tree { name, neighbor { Tree } }`, if the function of `neighbor` returns the same pet, the runtime constructs `Tree` again and again during the call of the `fn`. Each time it sends a request, until the call throws a `RangeError`.
- Fields whose type is a union or an interface.
- Garbage collection of the store.
- Mutations and subscriptions.
