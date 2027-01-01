# GraphQL requests and the store

The first step of a `fn` that constructs a field of the query type sends one request for the GraphQL fields that the `fn` constructs, and writes the response into a store. A nested `fn` on an object that constructs a field of this object sends a request with `node(id)` in the same way. Each GraphQL field reads from that store. If the store does not have the value yet, the field suspends until a response has it. The app provides the store and the function that sends a request as the globals `graphqlStore` and `graphqlFetch`. The compiler knows only fields, steps and globals. The runtime has no code for GraphQL.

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
declare const typeNameBrand: unique symbol;
export type TypeName = string & { readonly [typeNameBrand]: true };
// `DataId`, `FieldName`, `ArgumentName` and `ParentRecordKey` are branded in the same way.
export type StoreLink = { readonly __link: DataId; readonly __typename: TypeName };
export type StoreRecord = { [key: ParentRecordKey]: unknown };
export type GraphQLStore = {
  readonly data: { [typename: TypeName]: { [id: DataId]: StoreRecord } };
  readonly subscriptions: Set<{ readonly link: StoreLink; readonly callback: () => void }>;
};
export const ROOT_ID = '__ROOT' as DataId;
export const createGraphQLStore: () => GraphQLStore;
export function getOrInsertRecord(mutableStore: GraphQLStore, link: StoreLink): StoreRecord;
export type EncounteredIds = Map<TypeName, Set<DataId>>;
export function subscribeToAnyChangesToRecord(store: GraphQLStore, link: StoreLink, callback: () => void): CleanupFn;
export function callSubscriptions(store: GraphQLStore, encounteredIds: EncounteredIds): void;
export type ArgumentValues = ReadonlyArray<readonly [name: ArgumentName, value: unknown]>;
export const getParentRecordKey: (field: FieldName, args: ArgumentValues) => ParentRecordKey;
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
- A value is what the server sent, also `null`. A field that leads to objects has a `StoreLink` in the place of each object, with the same lists and `null`s around it, as upstream. The `__typename` of a link is the type that the schema has for the field.
- `GraphQLStore` is an opaque type of the plugin. `Plugin::entity` returns the file `store.ts` and the type that it exports, so a field can have the global parameter `graphqlStore: GraphQLStore`.
- The store never removes a value.

The shape, the names and the keys are those of the store upstream, in [`IsographEnvironment.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/IsographEnvironment.ts) and [`cache.ts`](https://github.com/isographlabs/isograph/blob/main/libs/isograph-react/src/core/cache.ts). These are the differences:

- `stableCopy` does not exist. It sorts the keys of an object, and here the compiler decides the order of the arguments.
- `callSubscriptions` receives each record that the response has. Upstream compares the old and the new values, and it receives only the records that changed. Here a field that waits looks into the store again itself.
- `callSubscriptions` calls only the callbacks of these records. Upstream also calls those of the other records of the same types, because it compares the result of `has` with `null`.
- A field has one subscription until it has its value. Upstream ends the subscription at the first change of the record, and the component renders and subscribes again. The function of a field does not run again.
- A field waits if its request fails. Upstream throws the error in the component by default, because a component there has its request in its fragment reference.
- `listDepth` in the normalization AST is the number of lists around the objects of a link. Upstream finds the list in the response, and supports one.
- The object with the ID `__ROOT` is the one of the query type, whatever the schema calls this type. Upstream compares the name with `Query`.
- There are no layers and no garbage collection. Only a field without a value has a subscription, so a component on the screen keeps its values.

### Objects without an ID

```graphql
type Query { pet(id: ID!): Pet }
type Pet { id: ID!  stats: PetStats!  walks(year: Int!): [Walk!]! }
type PetStats { weight: Int! }
type Walk { minutes: Int! }
```

`PetStats` and `Walk` have no field `id`. As upstream, `getDataIdOfNetworkResponse` makes the ID of such an object from the link that leads to it: `<type of the parent>:<ID of the parent>.<field>`, then `.<index>` for each list around the object, then the arguments as in the key of a value. The store has these values after a response:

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
- If the type has a field `id` of another type, such as `id: ID`, the author can select it like the other fields. The value is the ID of the object, as upstream. If it is `null`, the object has a generated ID.
- A link to an object with a generated ID does not change while the object is there, so a later response writes the new values into the same record. If the order of a list changes, the values move between the objects.
- The query type is always such an opaque type. Each link to it has the ID `__ROOT`, as upstream, so `pet(id) { query { version } }` and `version` on `Root` have the same value. If the schema has another name for the query type, as in `schema { query: query_root }`, the store has this name.
- A nested `fn` on an opaque type sends no request, because no request can find the object with `node(id)`.

### The function of a field

The plugin generates one file for each iso type with fields of the schema. It has one function for each field. The functions use those of `read.ts`, which read from the store:

```ts
// __isograph/plugins/graphql/Root$fields.ts and VicePresident$fields.ts, without the brands
export const Root$vicePresident = read.readLinks(read.root('Query'), 'vicePresident', [['id', input.value]], read.option(read.record<VicePresident>), read.item);
export const VicePresident$nickname = read.readScalar(read.object('VicePresident'), 'nickname', [], read.option(read.value<string>));
```

- The first argument returns the link to the record that has the field. `root` returns the one to `__ROOT`, for the fields of `Root`. `object` makes it from the ID that the field receives as `self`:

  ```ts
  export type ToLink<Self> = (self: Self) => StoreLink;
  export const root: (type: TypeName) => ToLink<null>;
  export const object: (type: TypeName) => ToLink<string>;
  export const idOf: <Id>(toLink: ToLink<Id>) => ToLink<{ readonly id: Id }>;
  ```

- The third argument is the list of the arguments, in the order of the schema. Each one has its name and the function that makes the value for the server from the value in iso. These functions are made of those in `input.ts`:

  ```ts
  export type ConvertInput = (value: unknown) => unknown; // `undefined` is left out of the request
  export const value: ConvertInput;
  export const list: (convert: ConvertInput) => ConvertInput;
  export const option: (convert: ConvertInput) => ConvertInput;
  ```

- The fourth argument makes the value that a reader receives from the one in the store: an `Option`, a record with the ID of a link, or only this ID if the type is opaque.

A field that leads to objects has one function, `readLinks`, for each form of its type. The innermost named type, with its own `!` or without it, is the record of the field. The last argument is the structure around it, which is made of three values:

```ts
type Item = { readonly item: never };
type Nested<S, T>;
type Output<S, T>;
type Structure<S> = {
  readonly construct: <L, C>(links: Nested<S, L>, construct: (link: L) => ItemCleanupPair<C>) => ItemCleanupPair<Nested<S, C>>;
  readonly read: <C, T>(constructed: Nested<S, C>, readRecord: (record: C) => T) => Output<S, T>;
};
export const item: Structure<Item>;
export const listOf: <S>(inner: Structure<S>) => Structure<ReadonlyArray<S>>;
export const optionOf: <S>(inner: Structure<S>) => Structure<Option<S>>;
```

- `Pet!` and `Pet` have the structure `item`. The record is `Pet` or `Option<Pet>`.
- `[Pet!]!` has `listOf(item)`, and `[Pet]` has `optionOf(listOf(item))` with the record `Option<Pet>`.
- `[[Pet!]]!` has `listOf(optionOf(listOf(item)))`, and a reader receives `ReadonlyArray<Option<ReadonlyArray<T>>>`.

The function of a field returns a promise wrapper:

- If the store has a value for the field, also `null`, the wrapper has this value at once.
- Otherwise the function subscribes to the record. After each response that has the record, it looks into the store again. The wrapper gets the value as soon as the store has it, whichever request brought it.
- A field waits forever if no response brings its value, for example because the request failed, because the server no longer has the object, or because the page was closed before the response arrived.
- The subscription is removed when the wrapper has a value.

The selection set under a link is constructed once, for the object or the objects that the wrapper gets. The cleanup of the `fn` disposes them.

## The step

```ts
// crates/graphql_plugin/src/fetch.ts
export type GraphQLFetch = (text: string, variables: { readonly [name: VariableName]: unknown }) => Promise<unknown>;
```

The plugin adds one step to each plan of a `fn` that constructs a field of the query type, in the plan itself or in a nested plan. It is the first step of the plan, and it sends the request. The compiler calls `Plugin::additions` with the key of the plan, and the plugin returns:

```rust
// shortened
let file = PluginFile::hashed("requests/Query", TypeScriptArtifact(/* the text of the file below */));
WithFiles {
    value: vec![
        Addition {
            plan: PlanIndex(0),
            index: StepIndex(0),
            step: PluginStep {
                function: file.export("request"),
                directive_set: SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default()),
                arguments: ("variables", ArgumentValue::List(/* the value of each variable of the request */)),
                globals: [("graphqlStore", "GraphQLStore"), ("graphqlFetch", "GraphQLFetch")],
            },
        },
    ],
    files: vec![/* `fetch.ts`, `normalize.ts`, `read.ts` and `input.ts` */, file],
}
```

The step is not a field, so no selection can contain it. `GraphQLFetch` is an opaque type of the plugin, like `GraphQLStore`. The app has to pass both globals to each top-level `fn` if its plan, or the plan of a nested `fn` that it reaches, has the step. The plugin generates the file of `request`. Its name is the type of the object that has the fields. The compiler adds a hash of the content:

```ts
// __isograph/plugins/graphql/requests/Query_<hash>.ts, without the brands
export const request = sendRequest(
  'query ($v0: ID!) { vicePresident____id___v_v0: vicePresident(id: $v0) { id name nickname } }',
  'Query', // the name of the query type in the schema
  [
    {
      kind: 'Linked',
      fieldName: 'vicePresident',
      arguments: [['id', 'v0']], // the variable `$v0`
      listDepth: 0,
      concreteType: 'VicePresident',
      selections: [
        { kind: 'Scalar', fieldName: 'id', arguments: [] },
        { kind: 'Scalar', fieldName: 'name', arguments: [] },
        { kind: 'Scalar', fieldName: 'nickname', arguments: [] },
      ],
    },
  ],
  [input.value], // for each variable, the function that makes the value for the server
  null, // the request starts at the query type and not at an object
);
```

The third argument is the normalization AST. Its nodes are those of upstream, and it starts at the query type. `listDepth` is the number of lists around the objects of a link, so `[[Pet!]]!` has `2`. The function `normalizeDataIntoRecord` of `normalize.ts` walks through the AST, writes the response into the store and collects the records that it writes. Then `callSubscriptions` calls the callback of each subscription to one of these records. A key that the response lacks is written as `null`, also if the response has no `data`.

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
- The compiler adds `id` to the selections of each link and of a `node` request, because the store needs it for the key. As upstream, this `id` is a field like the others, so the normalization AST and the store have it too. The compiler does so if the type has a field `id` without arguments whose type is made of built-in scalars, such as `ID!`, `ID` or `Int!`.
- If a link would have no selections, it has `__typename`, as upstream, because GraphQL does not allow an empty selection set. Nothing reads this value.
- Each argument in the text is a variable, also when the author wrote a constant. One value that the schema wants as `ID!` in one place and as `String!` in another is two variables.
- A field that is selected twice with the same arguments is in the text once. A field with arguments has an alias made of its arguments and their variables, as upstream, so the same field can be in the text with other arguments.
- The value of a variable is converted according to its type in the schema, with the functions of `input.ts`. The function for `[String]` is `input.option(input.list(input.option(input.value)))`. The functions of the fields use the same ones for the key in the store.
- `Option.Some` is sent as its value. For `Option.None`, the variable is missing, so a default value of the schema applies. A variable can be missing only if its type can be `null`, and this is so for each `Option`. In a list, `Option.None` is `null`, because the other items keep their places.
- Nothing reads the value of the step. If its cleanup runs before the response arrives, the response is not written, as upstream. If a later response of another page has the value of a field that still waits, the field constructs its selection set and cleans it up at once.
- If the response has `errors`, the request fails with `new Error('Network response had errors', { cause: response })`, as upstream. A request that fails writes nothing, and its fields wait. The plugin does not handle the error, so the browser reports it as an unhandled rejection. The same holds if the promise of `graphqlFetch` rejects.
- The last response that arrives decides the value of a field. If the response of an older call arrives after the one of a newer call, the store keeps the older value.
- A nested `fn` has a plan of its own. If this plan constructs a field of the query type, it has the step, and each call sends a request.
- A nested `fn` captures the value of a field that the enclosing selection set selects with equal arguments and an equal selection set, so its plan does not construct that field. In `field Root.Page { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, the plan of `refresh` sends no request. A call of `refresh` returns the captured value, sends no request and does not fetch again.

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
// __isograph/plugins/graphql/requests/VicePresident_<hash>.ts, without the brands
export const request = sendRequest(
  'query ($id: ID!) { node____id___v_id: node(id: $id) { ... on VicePresident { homeState id } } }',
  'Query',
  [
    {
      kind: 'Linked',
      fieldName: 'node',
      arguments: [['id', 'id']], // the variable `$id`
      listDepth: 0,
      concreteType: 'VicePresident',
      selections: [
        { kind: 'Scalar', fieldName: 'homeState', arguments: [] },
        { kind: 'Scalar', fieldName: 'id', arguments: [] },
      ],
    },
  ],
  [], // no variable except `$id`
  read.idOf(read.object('VicePresident')), // the link to the object that has the nested `fn`
);
```

```rust
// crates/graphql_plugin/src/request.rs
enum RequestRoot {
    Query,
    Node, // the record of the nested `fn`, with `node(id: $id)`
}
fn request(db, client, config, root: &LoadablePlanKey, request_root: RequestRoot) -> DiagnosticResult<Option<Request>>;
```

- The function of the step receives the record of the nested `fn` as `self`. The variable `$id` is the ID in the link that the last argument makes from `self`. As upstream, the response is written from the query type, so the store also has the link `node____id___"3"` in `__ROOT` of `Query`.
- `name` is not in the text, because `loadHomeState` captures it, so the plan has no step for it.
- The type of the object is the entity of the first field in the plan that is not on every type. All these fields are on one record, so they have the same entity.
- The query type needs the field `node(id: ID!): Node`, and the type of the object has to implement `Node` and to have the field `id: ID!`. Otherwise there is no such request, and each of these fields stays suspended until another response has its value.
- If the server no longer has the object, `node` is `null`, and the link `node____id___"3"` in the store is `null`, as upstream.
- If the plan also reaches a field of the query type, it sends two requests. A field without a value gets it from either response.

## What is not built

If no request contains a field of the schema and the store does not have its value, the field stays suspended until the response of another page has the value. The compiler reports no error. This happens in these cases:

- A field that is not from the plugin leads to an object of the schema. No query contains the fields of that object, also if the field is selected inside a query. Only a nested `fn` on that object requests the fields that it constructs.
- A nested `fn` is on an object whose type does not implement `Node` or has no field `id: ID!`, or the query type does not have the field `node(id: ID!): Node`. The nested `fn` sends no request for the object. This includes an object of the query type that a link leads to.
- A nested `fn` is around the `when` of a link that can be `null`, as in `vicePresident(id) { load: fn() => when Some { homeState } }`. This nested `fn` is on the `Option` and not on the object, and sends no request. In `vicePresident(id) { when Some { load: fn() => homeState } }`, the nested `fn` is on the object and sends one.
- A component contains itself through a link, such as `field Person.Tree { name, friend { Tree } }`. The query covers one level: it has the fields of the person, and only the ID of the friend.

These parts do not exist either:

- An end for objects that lead back to themselves. If the store has a person whose `friend` is the same person, the runtime constructs `Tree` again and again, and the page throws a `RangeError`.
- Fields whose type is a union, an interface, an enum or a custom scalar, or a list of them.
- Garbage collection of the store.
- Mutations and subscriptions.
