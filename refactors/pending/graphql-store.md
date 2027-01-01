# GraphQL requests and the store

The first step of a `fn` that constructs GraphQL fields sends one request for them, and writes the response into a store. A field that is not from the plugin and that leads to an object, such as a linked client field, sends another request for the fields that are selected on this object, because its ID is known only after the function of the field has run. The fields of `Root` need no ID, so they are always in the first request. Each GraphQL field reads from that store. If the store does not have the value yet, the field suspends until a response has it. The app provides the store and the function that sends a request as the globals `graphqlStore` and `graphqlFetch`. The compiler knows only fields, steps and globals. The runtime has no code for GraphQL.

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
- A value is what the server sent, also `null`. A field that leads to objects has a `StoreLink` in the place of each object, with the same lists and `null`s around it, as upstream. The `__typename` of a link is the type that the schema has for the field. For a union or an interface, it is `__typename` in the response, as upstream.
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
- No request can find an object of an opaque type with `node(id)`. A nested `fn` on it, or a linked client field that leads to it, is therefore a compile error if it selects a GraphQL field there. The query type is an exception, because a request for its fields needs no ID.

### The function of a field

The plugin generates one file for each iso type with fields of the schema. It has one function for each field. The functions use those of `read.ts`, which read from the store:

```ts
// __isograph/plugins/graphql/Root$fields.ts and VicePresident$fields.ts, without the brands
export const Root$vicePresident = read.readLinks(read.root('Query'), 'vicePresident', [['id', input.value]], read.option(read.record<VicePresident>), read.item);
export const VicePresident$nickname = read.readScalar(read.object('VicePresident'), 'nickname', [], read.option(read.value<string>));
```

- The first argument returns the link to the record that has the field. `root` returns the one to `__ROOT`, for the fields of `Root`. `object` makes it from the ID that the field receives as `self`. A request receives a whole record, so it uses `idOf` for a struct and `some` for an `Option`. The value of an interface is a variant, and `oneOf` calls the function for this variant with its payload:

  ```ts
  export type ToLink<Self> = (self: Self) => StoreLink;
  export const root: (type: TypeName) => ToLink<null>;
  export const object: (type: TypeName) => ToLink<string>;
  export const idOf: <Id>(toLink: ToLink<Id>) => ToLink<{ readonly id: Id }>;
  export const oneOf: (variants: ReadonlyArray<readonly [kind: string, toLink: ToLink<never>]>) => ToLink<Variant<unknown>>;
  export const some: <Some>(toLink: (value: Some) => StoreLink | null) => (self: Option<Some>) => StoreLink | null;
  ```

- The third argument is the list of the arguments, in the order of the schema. Each one has its name and the function that makes the value for the server from the value in iso. These functions are made of those in `input.ts`:

  ```ts
  export type ConvertInput = (value: unknown) => unknown; // `undefined` is left out of the request
  export const value: ConvertInput;
  export const enumValue: (names: { readonly [kind: string]: string }) => ConvertInput; // such as `{ 'Species.CAT': 'CAT' }`
  export const list: (convert: ConvertInput) => ConvertInput;
  export const option: (convert: ConvertInput) => ConvertInput;
  ```

- The fourth argument makes the value that a reader receives from the one in the store: an `Option`, a variant of an enum, a union or an interface, a record with the ID of a link, or only this ID if the type is opaque.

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

The plugin adds one step to the plan of a `fn`, and to the plan of the records of each field that is not from the plugin, if this plan constructs GraphQL fields. [Where a request starts](#where-a-request-starts) has the rule. It is the first step of the plan, and it sends the request. The compiler calls `Plugin::additions` with the key of the plan of the `fn`, and the plugin returns:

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
    ],
    files: vec![/* `fetch.ts`, `normalize.ts`, `read.ts` and `input.ts` */, file],
}
```

The step is not a field, so no selection can contain it. `GraphQLFetch` is an opaque type of the plugin, like `GraphQLStore`. The app has to pass both globals to each top-level `fn` if its plan, or the plan of a nested `fn` that it reaches, has the step. The plugin generates the file of `request`. Its name is the type of the object that has the fields. The compiler adds a hash of the content:

```ts
// __isograph/plugins/graphql/requests/Query_<hash>.ts, without the brands
export const request = sendRequest(
  {
    text: 'query ($v0: ID!) { vicePresident____id___v_v0: vicePresident(id: $v0) { id name nickname } }',
    normalizationAst: [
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
    conversions: [input.value], // for each variable, the function that makes the value for the server
  },
  'Query', // the name of the query type in the schema
  null, // the query needs no ID
);
```

The nodes of the normalization AST are those of upstream, and it starts at the query type. `listDepth` is the number of lists around the objects of a link, so `[[Pet!]]!` has `2`. The function `normalizeDataIntoRecord` of `normalize.ts` walks through the AST, writes the response into the store and collects the records that it writes. Then `callSubscriptions` calls the callback of each subscription to one of these records. A key that the response lacks is written as `null`, also if the response has no `data`.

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
- For a union, the text has `__typename` and a fragment for each object type that has such a field `id` or on which the plan selects a field: `search { __typename ... on Clinic { Clinic__id: id } ... on Pet { Pet__id: id Pet__name: name } }`. GraphQL does not allow one key for `name: String` and `name: String!` in two fragments, so each key in a fragment starts with the type. As upstream, this `__typename` is a field like the others, so the normalization AST and the store have it too.
- In the normalization AST, the link to a union or an interface has `concreteType: null`, and its selections are `__typename` and nodes of the kind `InlineFragment`, such as `{ kind: 'InlineFragment', type: 'Pet', selections: [/* id, name */] }`, as upstream. `normalizeInlineFragment` uses these selections only if `__typename` in the response is this type. The link also has `abstractType: { name: 'SearchResult', possibleTypes: ['Clinic', 'Pet'] }`. If the server returns an object of another type, the request fails with `` new Error('The schema has no type `Fish` for `SearchResult`.') `` before anything of this object is written.
- An interface is like a union, and its fields are in the text once, before the fragments: `activities { __typename id time ... on CheckIn { CheckIn__location: location } }`. If the interface has such a field `id`, no fragment has it.
- If a link to an object type would have no selections, it has `__typename`, as upstream, because GraphQL does not allow an empty selection set. Nothing reads this value.
- Each argument in the text is a variable, also when the author wrote a constant. One value that the schema wants as `ID!` in one place and as `String!` in another is two variables.
- A field that is selected twice with the same arguments is in the text once. A field with arguments has an alias made of its arguments and their variables, as upstream, so the same field can be in the text with other arguments.
- The value of a variable is converted according to its type in the schema, with the functions of `input.ts`. The function for `[Species!]`, where `Species` is an enum, is `input.option(input.list(Species$convert))`. `Species$convert` is `input.enumValue({ 'Species.CAT': 'CAT', 'Species.DOG': 'DOG' })` in the same file, so `Species.DOG` is sent as `DOG`. An input object is a struct in iso, and a file has a function for each one that it converts, such as `const PetFilter$convert: input.ConvertInput = input.inputObject(() => [['minimumAge', input.value], ['species', input.option(input.list(Species$convert))]]);`. The members are in the order of the schema, so the key in the store does not depend on the order in which the author wrote them. The value of a custom scalar is sent as it is, and a field with a custom scalar has the value that the server sent. If the type of the scalar is a `struct` of the project, its members are sent sorted by name, so the key does not depend on the order in which the author writes them. The functions of the fields use the same ones for the key in the store.
- `Option.Some` is sent as its value. For `Option.None`, the variable or the member of the input object is missing, so a default value of the schema applies. A variable can be missing only if its type can be `null`, and this is so for each `Option`. In a list, `Option.None` is `null`, because the other items keep their places.
- Nothing reads the value of the step. If its cleanup runs before the response arrives, the response is not written, as upstream. If a later response of another page has the value of a field that still waits, the field constructs its selection set and cleans it up at once.
- If the response has `errors`, the request fails with `new Error('Network response had errors', { cause: response })`, as upstream. A request that fails writes nothing, except if a union or an interface has an object of a type that the schema does not have. The parts of that response before this object are then in the store. The fields without a value wait. The plugin does not handle the error, so the browser reports it as an unhandled rejection. The same holds if the promise of `graphqlFetch` rejects.
- The last response that arrives decides the value of a field. If the response of an older call arrives after the one of a newer call, the store keeps the older value.
- A nested `fn` has a plan of its own. If this plan constructs GraphQL fields, it has the step, and each call sends a request.
- A nested `fn` captures the value of a field that the enclosing selection set selects with equal arguments and an equal selection set, so its plan does not construct that field. In `field Root.Page { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, the plan of `refresh` sends no request. A call of `refresh` returns the captured value, sends no request and does not fetch again.

### Where a request starts

A call of a `fn` starts with at most one request. It has these GraphQL fields, and the fields below them:

- All fields of `Root` and of the query type that the `fn` selects, also below a linked client field, a member of a struct of the project or a `when`. If a GraphQL field leads to an object of the query type, the fields of this object stay below that field.
- If a nested `fn` is on an object of the schema, the fields that it selects on this object.

If a field that is not from the plugin leads to an object of the schema, its ID is known only after the function of the field has run. The fields that are selected on this object are in another request, which starts when the function has returned the object. A member of a struct of the project is such a field too.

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

If the project has `field Pet.root to Root`, a page can select the fields of `Root` below a pet. They are in the query of the page, once for all pets:

```ts
iso(`fn() => { pets { name, root { count } } }`);
```

```graphql
query { count pets { id name } }
```

- If a linked client field leads to a list, each object of the list sends a request.
- The type of the record is the type that has the GraphQL fields of the plan. An `Option<Pet>` counts as `Pet`.
- Every query starts at the query type. The fields of an object are below the field `node(id: $id)`. For this, the query type needs a field `node` for which the query `node(id: $id)` is valid, such as `node(id: ID!): Node`. Its type is `Node` or `Node!`, the type of `id` is `ID!` or `ID`, and each other argument can be `null` or has a default value. The type of the record has to implement `Node` and to have the field `id: ID!`.
- If the type is a union or an interface, `node(id)` has to find each of its object types except the query type. The request has the same text as for a link: `node____id___v_id: node(id: $id) { ... on Actor { __typename login ... on Bot { Bot__id: id } ... on User { User__id: id User__name: name } } }`. The step takes the ID of the object from the variant. The query object has no ID, so `toLink` returns `null` for it, and the step sends the query without `node`. It has the fields inside `when Query`. The fields of the interface wait.
- If the record is `None` or the query object, there is no ID. The step then sends the query without `node`, or nothing if the query has only `node`.
- If a GraphQL field of an object is selected, and the query type does not have this field `node` or the type of the object does not implement `Node` or has no field `id: ID!`, `additions` returns an error at the name of the field in its declaration, or without a place for a nested `fn`. In the example, if `Pet` does not implement `Node`:

```text
`Root.favoritePet` leads to `Pet`, but no query can ask for `age` there, because `node(id: ID!): Node` cannot find a `Pet`.
```

- An enum other than `Option` around a GraphQL object, such as `enum Found { Pet(Pet), Nothing }`, has this error too, if a GraphQL field is selected inside it. `Root` and the query type can be inside such an enum, because their fields need no ID. The built-in `Result<Pet, String>` has the same error.
- If a link leads back to a plan that contains it in the same request, the query has no end, and `additions` returns an error. For `field Pet.PetCard { name, potentialBestFriends { PetCard } }`, the error is at the name `potentialBestFriends` in the schema:

```text
A query has no end, because the selection set of `Pet.potentialBestFriends` contains itself.
```

- The error does not contain the component that selects itself, because a plan has the fields of all components together.
- A cycle through a nested `fn` or through a field that is not from the plugin is no error. For another object, a new request starts there, and each request has an end. The fields of a plan on `Root` are in the query once.

```rust
// crates/graphql_plugin/src/request.rs
pub(crate) struct Request {
    query_type: EntityName,
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections, // the fields of the query type, and `node`
    node: Option<Node>, // only if the query has `node(id: $id)`
}
struct Node {
    record: RecordType, // the type that has the fields below `node`
    query_without_node: Option<QueryWithoutNode>, // only if the record can be `None` or the query object
}
struct RecordType {
    options: usize, // the number of `Option`s around the object
    entity: EntityName,
}
struct QueryWithoutNode {
    variable_count: usize, // it uses the first variables of the request
    selections: Selections, // the same fields without `node`
}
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
// __isograph/plugins/graphql/requests/VicePresident_<hash>.ts, without the brands
export const request = sendRequest(
  {
    text: 'query ($id: ID!) { node____id___v_id: node(id: $id) { ... on VicePresident { homeState id } } }',
    normalizationAst: [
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
    conversions: [], // no variable except `$id`
  },
  'Query',
  read.idOf(read.object('VicePresident')), // `$id` is the ID in the link that this function makes
);
```

- The function of the step receives the record of the plan as `self`. The variable `$id` is the ID in the link that the function `toLink` makes from `self`. As upstream, the response is written from the query type, so the store also has the link `node____id___"3"` in `__ROOT` of `Query`.
- If the record is an `Option` and the query also has fields of `Root`, `sendRequest` has one more argument, the query without `node`. For `load: fn() => { root { count }, when Some { age } }` on an `Option<Pet>`:

  ```ts
  export const request = sendRequest(
    {
      text: 'query ($id: ID!) { count node____id___v_id: node(id: $id) { ... on Pet { age id } } }',
      normalizationAst: [/* `count` and `node` */],
      conversions: [],
    },
    'Query',
    read.some(read.idOf(read.object('Pet'))),
    { text: 'query { count }', normalizationAst: [/* `count` */], conversions: [] },
  );
  ```

- `name` is not in the text, because `loadHomeState` captures it, so the plan has no step for it.
- If the server no longer has the object, `node` is `null`, and the link `node____id___"3"` in the store is `null`, as upstream.

## What is not built

These parts do not exist:

- An end for objects that lead back to themselves through a field that is not from the plugin. In `field Pet.Tree { name, neighbor { Tree } }`, if the function of `neighbor` returns the same pet, the runtime constructs `Tree` again and again during the call of the `fn`. Each time it sends a request, until the call throws a `RangeError`.
- Garbage collection of the store.
- Mutations and subscriptions.
