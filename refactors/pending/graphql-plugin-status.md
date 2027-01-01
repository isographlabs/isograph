# Where the GraphQL plugin and its open PRs stand

The GraphQL plugin on [`i2` at `c373016711`](https://github.com/isographlabs/isograph/commit/c373016711a78069d90ba2235d159a7c71a55481) generates queries for built-in scalars and objects with an ID. The compiler and both demos now use unwraps. A reader can get [one object with `undefined` fields instead of an array](#what-gives-a-wrong-or-surprising-value).

The [remaining work](./graphql-plugin-plan.md) maps these findings to proposed PRs and separates the dependencies between them from the order of the existing branches.

The plugin still lacks GraphQL enums, custom scalars, input objects, unions, interfaces and objects without an ID. The [mutation work](./graphql-plugin/graphql-mutation-planning.md) uses those types to resolve a thread, mark a file viewed or publish a review. None of the ten open PRs generates a mutation or reports the outcome of a write to the app.

On January 2, 2027, GitHub reports conflicts with `i2` for [#2468](https://github.com/isographlabs/isograph/pull/2468) and [#2474](https://github.com/isographlabs/isograph/pull/2474). The other eight PRs target branches in the same stack as #2468. The recommendations below remain open for the owner.

- [#2468](https://github.com/isographlabs/isograph/pull/2468) supplies useful record and link types for the [independent store](./graphql-plugin-plan.md#shared-store). Its reader stops observing a field after the first value.
- [#2469](https://github.com/isographlabs/isograph/pull/2469) needs the new store and generated list depth for objects without an ID.
- [#2471](https://github.com/isographlabs/isograph/pull/2471), a query for an object that a field of the project leads to: write it again.
- [#2474](https://github.com/isographlabs/isograph/pull/2474), a plugin receives all entrypoints: the plugin does not need it today. It can land after a rebase, or wait (Q119).
- [#2481](https://github.com/isographlabs/isograph/pull/2481), enums: write it again, smaller. The proposed response check needs generated list depth.
- [#2482](https://github.com/isographlabs/isograph/pull/2482), custom scalars: write it again, smaller.
- [#2484](https://github.com/isographlabs/isograph/pull/2484), input objects: write it again after enums.
- [#2485](https://github.com/isographlabs/isograph/pull/2485), unions: write it again after object types without an ID and the list PRs.
- [#2486](https://github.com/isographlabs/isograph/pull/2486), interfaces: write it again after unions.
- [#2487](https://github.com/isographlabs/isograph/pull/2487), a request that starts at a union or an interface: write it again, last.

## What this doc rests on

The original review compared the descriptions and diffs of all ten PRs with the plugin, its tests and the design docs. Every conflict count below comes from applying one PR commit at a time with `git merge-tree` to [`48db201de3`](https://github.com/isographlabs/isograph/commit/48db201de3945736068aa002bc4a25863b161105). The update at `c373016711` checks the merged code, committed fixture outputs and PR status. I ran the [Pets fixture test](../../demos/pets/test/graphqlFixtures.test.ts#L17-L36) for `graphql-objects` against the committed generated code. It passed because [the expected output](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/run.expected#L61-L78) already contains the wrong result for both lists. I did not rebuild the compiler or repeat the conflict counts.

"Test case" means a folder in [crates/isograph_cli/tests/fixtures/compile](../../crates/isograph_cli/tests/fixtures/compile). Its `compile.expected` has the errors of the compiler, and its `run.expected` has the requests, the store and the data of the page.

"The list of known bugs" is `~/code/pico/plan-iso/i2/known-bugs.md`.

## What has changed since the PRs were written

The stack starts at commit f49983115a of January 1. Since then, these changes landed on `i2` and touch the same code:

- The value of a field is an `Async<Result<…>>` in a `Cell`, and the field declares this type ([#2508](https://github.com/isographlabs/isograph/pull/2508), [#2521](https://github.com/isographlabs/isograph/pull/2521)). Its function returns the cell, and TypeScript checks it ([#2524](https://github.com/isographlabs/isograph/pull/2524)). The stack has a `PromiseWrapper`, which no field of the plugin returns any more.
- Braces after a field are on its type without the layers removed by the enclosing unwraps ([#2525](https://github.com/isographlabs/isograph/pull/2525)). So each `match` on a field of the plugin needs a `Cell*` unwrap.
- Each field has a generated file of its own, and loads only the functions that it uses ([#2500](https://github.com/isographlabs/isograph/pull/2500), [#2506](https://github.com/isographlabs/isograph/pull/2506)). The stack has one file for each type.
- The compiler generates the conversion of each argument ([#2501](https://github.com/isographlabs/isograph/pull/2501), [#2512](https://github.com/isographlabs/isograph/pull/2512)).
- `Plugin::entity` returns an `Entity` with an `EntityBody` and descriptions, and no memo is around `entity` and `field` ([#2473](https://github.com/isographlabs/isograph/pull/2473), [#2475](https://github.com/isographlabs/isograph/pull/2475)).
- `schema.rs` is now `graphql_schema.rs` ([#2495](https://github.com/isographlabs/isograph/pull/2495)).

Six PRs of the old stack are closed already. Three of them landed in a new form: [#2472](https://github.com/isographlabs/isograph/pull/2472) as [#2502](https://github.com/isographlabs/isograph/pull/2502), [#2490](https://github.com/isographlabs/isograph/pull/2490) as [#2499](https://github.com/isographlabs/isograph/pull/2499), and [#2491](https://github.com/isographlabs/isograph/pull/2491) as [#2498](https://github.com/isographlabs/isograph/pull/2498). The [linked client field case](./graphql-plugin/pr-graphql-linked-requests.md) from #2472 still needs its own query. The other three, [#2470](https://github.com/isographlabs/isograph/pull/2470), [#2480](https://github.com/isographlabs/isograph/pull/2480) and [#2483](https://github.com/isographlabs/isograph/pull/2483), went into [#2468](https://github.com/isographlabs/isograph/pull/2468).

[#2538](https://github.com/isographlabs/isograph/pull/2538) moved the layers that a reader removes from individual fields around the selection set. [#2539](https://github.com/isographlabs/isograph/pull/2539) converted both demos. For example, [`PetCard`](../../demos/pets/src/PetCard.tsx) reads one cell with `useCell(data)`. After `Async.Ready` and `Result.Ok`, the card reads `name` as a string.

[#2540](https://github.com/isographlabs/isograph/pull/2540) lets an author or a plugin mark an enum as `@unwrappable`. The [enum](../../crates/isograph_compiler/src/plugin.rs#L428-L442) must have one type parameter and two variants, with the parameter as the payload of one and absent from the other. The GraphQL enums, unions and interfaces in the stack have no type parameters, so their iso enums take `EnumDirectiveSet::None`.

## The plugin on i2 today

### What an app can do

- It selects the fields of the query type on `Root`. The query type can have another name, and `extend type` and `extend schema` work: [graphql-query-type-with-another-name](../../crates/isograph_cli/tests/fixtures/compile/graphql-query-type-with-another-name/run.expected), [graphql-extended-types](../../crates/isograph_cli/tests/fixtures/compile/graphql-extended-types/run.expected).
- It selects built-in scalars and every form of a list of them, such as `[[Int]]`: [graphql-scalars](../../crates/isograph_cli/tests/fixtures/compile/graphql-scalars/run.expected), [graphql-scalar-lists](../../crates/isograph_cli/tests/fixtures/compile/graphql-scalar-lists/run.expected).
- It selects objects with `id: ID!` as `Pet!` or `Pet`. In [graphql-braces-after-removed-layers](../../crates/isograph_cli/tests/fixtures/compile/graphql-braces-after-removed-layers/run.expected), the reader gets `{ pet: { name: 'Makayla' } }` inside `Async.Ready`, `Result.Ok` and `Option.Some`. A list of type `[Pet!]!` compiles, with the [limitation below](#what-gives-a-wrong-or-surprising-value).
- It passes arguments of built-in scalars, also in an `Option` or a list: [graphql-argument-literals](../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-literals/run.expected).
- An entrypoint sends one request with everything that its components select: [graphql-field-in-two-components](../../crates/isograph_cli/tests/fixtures/compile/graphql-field-in-two-components/run.expected), [graphql-aliases](../../crates/isograph_cli/tests/fixtures/compile/graphql-aliases/run.expected).
- A nested `fn` on an object sends a request with `node(id: $id)`, if the type implements `Node`. It does not ask for a field that the page has and that the nested `fn` selects itself: [graphql-fn-on-an-object](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-on-an-object/run.expected).
- A field of the project can lead to `Root`. The fields below it are in the request of the page: [graphql-link-to-root](../../crates/isograph_cli/tests/fixtures/compile/graphql-link-to-root/run.expected).
- All pages share one store. A new response changes the pages on the screen, and a page keeps its values if a later request fails: [graphqlPages.test.ts](../../demos/pets/test/graphqlPages.test.ts).
- A query without an end is a compile error: [graphql-recursive-component](../../crates/isograph_cli/tests/fixtures/compile/graphql-recursive-component/compile.expected).

### What is a compile error

- Fields with an enum, a custom scalar, an interface, a union, or an object type without `id: ID!`: [graphql-unsupported-types](../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-types/compile.expected), [graphql-unsupported-ids](../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-ids/compile.expected).
- Lists of objects in any form other than `[Pet!]!`, in the first of these two test cases.
- Fields with an argument that is an enum, a custom scalar or an input object, also if it can be `null`: [graphql-unsupported-arguments](../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments/compile.expected).
- A type of the schema with the name of a built-in type, such as `Result`: [graphql-type-with-the-name-of-a-built-in](../../crates/isograph_cli/tests/fixtures/compile/graphql-type-with-the-name-of-a-built-in/compile.expected).
- Two fields of a type whose names differ only in case: [graphql-names-that-differ-only-in-case](../../crates/isograph_cli/tests/fixtures/compile/graphql-names-that-differ-only-in-case/compile.expected).

In the [schema of the demo](../../demos/pets/schema.graphql), 3 of the 8 fields of `Query` and 13 of the 19 fields of `Pet` can be selected. I counted them by hand with the rules in [lib.rs](../../crates/graphql_plugin/src/lib.rs). `Query.pets` is one of the others, so the [home page](../../demos/pets/src/HomePage.tsx) selects `pet("pet-1")` to `pet("pet-6")`.

### What waits forever without an error

- The project declares a field that leads to an object of the schema, such as `field Root.favoritePet to Pet`. No request has the fields below it: [graphql-link-from-the-project](../../crates/isograph_cli/tests/fixtures/compile/graphql-link-from-the-project/run.expected).
- A nested `fn` is on a type that does not implement `Node`: [graphql-type-without-node](../../crates/isograph_cli/tests/fixtures/compile/graphql-type-without-node/run.expected).
- A nested `fn` is around a `when`: [graphql-fn-around-when](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-around-when/run.expected).
- The response of another page puts an object into a list, without the fields that the first page reads. The test is "a page waits for the fields of an object that the response of another page adds to its list" in [graphqlPages.test.ts](../../demos/pets/test/graphqlPages.test.ts). No PR and no doc has a solution.
- An argument is called `graphqlStore`, or a type of the schema is called `GraphQLStore` or `GraphQLFetch`. The list of known bugs says that this was seen on `i2` at 799180f40e. Not verified at today's commit.

### What gives a wrong or surprising value

- `Option.None` is sent as `null`. If an argument is declared as `limit: Int = 10`, an app cannot get the default of 10. The owner has decided that `Option.None` leaves the argument out, and that a `None` inside a list stays `null`. This is not built on `i2`. The code is in [inputOption.ts](../../crates/graphql_plugin/src/inputOption.ts), and [graphql-argument-literals](../../crates/isograph_cli/tests/fixtures/compile/graphql-argument-literals/run.expected) shows the variables.
- If two requests for one field run at the same time, the response that arrives last decides the value, also if its request started first. If one of them fails, a field without a value has the error until the other response arrives. If a second call removes an error and is cleaned up before its response, the first page waits again. The section "time" of [graphqlPages.test.ts](../../demos/pets/test/graphqlPages.test.ts) has a test for each.
- The list bug occurs even with only `Cell*` in front of the selection set. In [graphql-objects](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/src/page.ts), the server returns Henry and Makayla for `pets` and an empty array for `noPets`. The [store has both lists](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/run.expected#L44-L77), but the reader gets `{ id: undefined, name: undefined }` for each list. [`signature`](../../crates/graphql_plugin/src/lib.rs#L374-L393) declares `pets: [Pet!]!` as `Pet`, so the [generated plan](../../crates/isograph_cli/tests/fixtures/compile/graphql-objects/__isograph/loadables/7dcb5122cc1a4012/loadable.ts.expected#L262-L282) reads one object where [`readLinks`](../../crates/graphql_plugin/src/readLinks.ts) returns a cell of an `Async<Result<ReadonlyArray<…>>>`.

I found no case in which a field shows the value of another object.

### Requests that could be avoided

The rule of the plugin is to create as few requests as possible ([AGENTS.md](../../crates/graphql_plugin/AGENTS.md)).

- A nested `fn` on each item of a list sends one request for each item: [graphql-fn-in-a-list](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-in-a-list/run.expected). The owner wants one request with `nodes(ids: $ids)`, later.
- A nested `fn` that selects fields of the object and of `Root` sends two requests for each call: [graphql-fn-with-two-requests](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-with-two-requests/run.expected).
- A nested `fn` on a link to `Root` sends the same request for each item of a list: [graphql-fn-on-a-link-to-root](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-on-a-link-to-root/run.expected).
- `loadCard: fn() => PetCard` asks for `name`, although the page has it: request 3 of [graphql-fn-on-an-object](../../crates/isograph_cli/tests/fixtures/compile/graphql-fn-on-an-object/run.expected).

### What is wrong in the code itself

- [fetch.ts](../../crates/graphql_plugin/src/fetch.ts) calls `Array.isArray(value)` and `[value].flat()` to find out whether a link is a list. The [AGENTS.md](../../crates/graphql_plugin/AGENTS.md) of the plugin forbids this. The generated selections have to say it.
- [constructLatest.ts](../../crates/graphql_plugin/src/constructLatest.ts) has the same code as a function in `@isograph/runtime`. It goes when `readLinks.ts` goes.
- If the function that writes a response throws, nothing catches the error: the fields stay pending, and the browser reports an unhandled rejection. I read this in `sendRequest` in [fetch.ts](../../crates/graphql_plugin/src/fetch.ts). I know of no valid response that causes it today. Unions need a solution, as below.

### What else is missing

- The plugin has no mutations, no subscriptions and no garbage collection of the store. One entry in `errors` makes the whole request fail ([graphql-error-of-one-field](../../crates/isograph_cli/tests/fixtures/compile/graphql-error-of-one-field/run.expected)). The owner accepts this for now.
- The owner wants these later: constant arguments in the text of the query, aliases of one letter, namespaces for types, a canonical field that fetches a type, a file of all queries, and objects of a type that the schema of the app does not have.
- The [mapping of GraphQL identifiers](./graphql-plugin.md#names) still leaves a decision for invalid enum values (Q124). Type namespaces are separate.
- The queries have no name. The API of Atlassian then adds an entry to `errors`, so the request fails. This is from the list of known bugs. Not verified.
- Editors do not send the unsaved text of a `.graphql` file. The [guide](../../docs-website/docs/plugins/graphql.md) does not say that an app needs `@isograph/disposable-types`.
- The list of known bugs says that a very deep list type overflows the stack. It was found in an older version of the code. Not verified for `i2`.

## The PRs

The examples show what each feature would let an app do. The conflict counts describe the [original comparison](#what-this-doc-rests-on).

### Plain values in the store, #2468

[#2468](https://github.com/isographlabs/isograph/pull/2468) combines two independent changes. Its [store](https://github.com/isographlabs/isograph/blob/8ecb73f50e/crates/graphql_plugin/src/store.ts) holds plain records. Its [reader](https://github.com/isographlabs/isograph/blob/8ecb73f50e/crates/graphql_plugin/src/read.ts#L53-L87) stops subscribing after the first value.

```tsx
// with the PR
const name = readPromise(pet.name);

// on i2, with the type Async<Result<string>>
const name = useCell(pet.name);
```

299 of its 521 files conflicted. 270 of these are expected files of test cases and 10 are generated files of the demo. The others include `fetch.ts`, `graphql_schema.rs`, `lib.rs`, `request.rs`, `store.ts`, the four components of the demo and its tests. The conflict is one of meaning.

The reader and request handling conflict with the current field contract.

- A field takes its value once, and a page on the screen keeps old values. In the new model, a field whose value changes has a `Cell`, and a later value reaches the reader.
- A field waits forever if its request fails. In the new model, it is a `Result.Err`.
- No type says that a field can be pending. The value is a `PromiseWrapper`.
- Its `readLinks` hides the list and the `Option` of a link behind the type of the item, for more forms than today.

These parts are obsolete, because `i2` has them in another form: the conversions of arguments, and the generated functions for each type. Long aliases such as `pet____id___v_v0` are obsolete because the owner wants short ones.

These parts are still right, and `i2` does not have them:

- The generated selections say how many lists are around an object (`listDepth`), so the code never looks at the response to find out.
- Every form of a list of objects works, such as `[Pet]` or `[[Pet!]!]`.
- `Option.None` leaves an argument out of the request, as the owner has decided.
- The value of a link has the type and the ID of its object. Unions and interfaces need this. On `i2`, the value is only the ID.

The [store port](./graphql-plugin-plan.md#shared-store) follows [upstream](https://github.com/isographlabs/isograph/blob/90af7d793e363b34d05613ae717c0d72cb8a1644/libs/isograph-react/src/core/IsographEnvironment.ts#L118-L173) for records and links. The plugin can expose a live `Cell<Async<Result<T>>>` over a plain record. It keeps observing changes after the first value and reports failed requests. Concrete and abstract links use the same representation from the start.

The compiler can generate list depth independently. Selecting fields inside nullable and nested lists also needs the list work.

### Object types without an ID, #2469

[#2469](https://github.com/isographlabs/isograph/pull/2469) lets an app select an object whose type has no `id: ID!`:

```graphql
type Pet implements Node { id: ID! stats: PetStats! }
type PetStats { cuteness: Int! }
```

```text
pet("pet-3") { stats { cuteness } }
```

104 of its 168 files conflicted, 83 of them expected files and 10 generated files of the demo. `read.ts` and `normalize.ts` do not exist on `i2`, because they come from [#2468](https://github.com/isographlabs/isograph/pull/2468). The idea does not depend on [#2468](https://github.com/isographlabs/isograph/pull/2468), only the code does.

- Still right: the store generates an ID from the path, such as `Pet:pet-3.stats`, with the arguments and the positions in lists. The type is an opaque type in iso, and its value is this ID. A link without a selection asks for `__typename`, because GraphQL does not allow empty braces. A link to the query type has one fixed ID.
- The [independent store](./graphql-plugin-plan.md#shared-store) accepts the generated ID just like an ID from the response. The adapter derives the ID.
- To change: `Pet.stats` declares `Cell<Async<Result<PetStats>>>`, and `entity` returns `EntityBody::Opaque`.

The [object identity PR](./graphql-plugin/pr-graphql-object-identity.md) uses the same record operations for both kinds of ID.

It waits for the generated list depth, because the ID contains the position in each list. For a list such as `PetConnection.edges`, it also waits for the three list PRs.

### A query for an object that a field of the project leads to, #2471

[#2471](https://github.com/isographlabs/isograph/pull/2471) sends a request for the fields below a linked client field, which is a field with a `to` that the project declares:

```ts
export const favoritePet = iso(`
  field Root.favoritePet to Pet
`)(() => applyDirectly({ id: 'pet-4' }));
```

A page that selects `favoritePet { PetCard }` sends `node(id: "pet-4")` after the function of `favoritePet` has run. Today the card waits forever.

213 of its 275 files conflicted, 193 of them expected files and 8 generated files of the demo. The others include `fetch.ts`, `lib.rs`, `read.ts` and `request.rs`. The conflict is partly one of meaning.

- Still right: the second request, because the ID is known only after the function has run. A nested `fn` sends one request for the fields of its object and of `Root`, as the rule about few requests demands. A nested `fn` around a `when` sends its request.
- Obsolete: the request for fields below a link to `Root`. `i2` has them in the request of the page.
- Contradicts the new model: it knows only `Option` around the object (`RecordType { options, entity }`). Now a field of the project can declare `Cell<Async<Result<Pet>>>`, and a nested `fn` can be on an `Async<Result<Option<Pet>>>`. The function that finds the ID has to go through every layer, and there is no ID for `Pending`, `Err` and `None`.
- To change: its error message is long and explains how the compiler works. [AGENTS.md](../../AGENTS.md) asks for a short sentence in an existing form (Q122).
- Known bug: if the function returns the object that the field is on, and the component below selects the field again, a call sends many requests and then throws a `RangeError`. The list of known bugs has an example.

Finding: write it again. I am sure that the layers have to change. I have not worked out how the layers and the single request fit together. One way is to add the step to the plan of the object inside all layers. It needs no code for layers, but then a nested `fn` with fields of `Root` still sends two requests.

The plan changes in [#2538](https://github.com/isographlabs/isograph/pull/2538) have landed. Q122 remains open. Fetching an object by ID does not depend on [#2468](https://github.com/isographlabs/isograph/pull/2468) or [#2469](https://github.com/isographlabs/isograph/pull/2469).

### A plugin receives all entrypoints, #2474

[#2474](https://github.com/isographlabs/isograph/pull/2474) changes the API for plugins. The compiler calls `Plugin::additions` once with the text of every entrypoint, and no longer once for each plan. A plugin can then write one file for the whole project, such as a list of all GraphQL queries:

```json
{ "<hash>": "query ($v0: ID!) { pet__v0: pet(id: $v0) { id name } }" }
```

It is not part of the stack. 9 of its 70 files conflicted. None of them were expected files. The source files are `lib.rs` of the plugin and of the test plugin, `execution_plan.rs`, three files with test plugins and `generate_artifacts.rs`, and two are docs. All conflicts are text: renames, deleted comments and changed types. The change does not touch the new model.

- Still right: a plugin has no good way to write a file for the whole project. [plugin-api.md](../../docs-website/docs/plugins/plugin-api.md#all-entrypoints-of-an-app) describes the gap, and five ideas in [plugin-ideas.md](./plugin-ideas.md) need it.
- Against the rules: the plugin `graphql` returns an empty list for the new field `Additions::files`, and only the test plugin fills it, so it has no production reader. `plugin_additions` receives the steps of all plans and picks those of one plan, which [pico.md](../../docs-website/docs/design-docs/pico.md#a-memo-returns-one-fact) forbids.
- It also deletes comments that have nothing to do with its subject.

Finding: the GraphQL plugin does not need it until it writes a file of all queries, which the owner postponed on December 31. The list of known bugs has a smaller design for that file, a function `project_files` beside `additions`. I am sure that no feature in this doc needs the PR. Which of the two designs is better is open (Q119).

It waits for no other PR.

### Enums, #2481

[#2481](https://github.com/isographlabs/isograph/pull/2481) lets an app select and pass a GraphQL enum:

```text
pets(Option.Some([Species.DOG])) { species }

species: { kind: 'Species.DOG', value: null }
```

23 of its 39 files conflicted, 3 of them expected files and 11 generated files of the demo. The others are `graphql_schema.rs`, `input.ts`, `lib.rs`, `read.ts`, `request.rs`, a component, a test and two docs. The conflicts come from the files and names of the stack below it, and its meaning fits `i2`.

- Still right: a GraphQL enum is an iso enum without payloads. A generated table converts in both directions. One memo says which kind of type a name has (`type_kind`).
- To change: the field declares `Cell<Async<Result<Species>>>`. `entity` returns `EntityBody::Enum` with the descriptions of the schema. The conversion of each enum is in a generated file of its own, because a page that selects `species` does not need the conversion for arguments.
- Missing: a value such as `created_asc` is not a valid name of a variant in iso. The PR passes it on as it is, and no test case covers it (Q124). It also does not check the value in a response: an unknown value gives a variant that the type does not have.

Finding: write it again, smaller. I am sure that it depends on none of the PRs below it in the stack, because it changes neither the store nor the selections.

The demo and fixtures can use the same selection syntax as [`PetCard`](../../demos/pets/src/PetCard.tsx). Q124 remains open for enum values such as `created_asc`.

### Custom scalars, #2482

[#2482](https://github.com/isographlabs/isograph/pull/2482) lets a project say what a custom scalar is in TypeScript, and then select it:

```ts
export const DateTime = iso(`entity DateTime`)<string>();
```

`VetVisit.time` is then a `DateTime`, and its value is the text that the server sent.

16 of its 40 files conflicted, 2 of them expected files and 6 generated files of the demo. The others are `input.ts`, `lib.rs`, `request.rs`, `entity_definition.rs`, a component, a test and two docs.

- Still right: the project declares the type, because the plugin cannot know it. The value goes through unchanged.
- To change: the type of the field gets its layers, as above.
- Larger than the feature needs: a scalar can also be a `struct`, and the plugin then generates a conversion for its members. This is about half of the change in `lib.rs`, and it needs one of the three new functions for plugins (Q121).
- Against the rules: the error for a scalar without a declaration is a long text with instructions. If the field simply declares its type, the compiler may already report "Entity `DateTime` is not defined." at the plugin in the config, as [plugin-api.md](../../docs-website/docs/plugins/plugin-api.md) says for other types. Not verified for a scalar.
- The PR requires declarations only for the scalars that the project uses. Q120 compares that policy with requiring all declarations.

Finding: write it again with entities only, if the owner agrees. I am fairly sure that it gets smaller, because the part for a `struct` has functions of its own in the diff.

It shares `type_kind` with [#2481](https://github.com/isographlabs/isograph/pull/2481), and can come before or after enums.

### Input objects, #2484

[#2484](https://github.com/isographlabs/isograph/pull/2484) lets an app pass an input object:

```text
pets(
  Option.Some(PetFilter {
    species: Option.Some([Species.DOG])
    minimumAge: 3
    hasBestFriend: Option.None
  })
  …
)
```

14 of its 50 files conflicted, 1 of them an expected file and 5 generated files of the demo. The others are `graphql_schema.rs`, `lib.rs`, the README and a component of the demo, a test and three docs. Its meaning fits `i2`, because arguments have no layers.

- Still right: an input object is an iso `struct` with all its members. A generated conversion lists the members, and it can contain itself.
- To change: the conversion of each input object is in a file of its own. `input_object_members` returns the whole list and its callers pick a part, which the rule about memos forbids. The text of the API for plugins changes so that `entity` can ask whether another type is defined, which depends on the answer to Q120.
- `Option.None` leaves a member out, as it leaves out an argument.

Finding: write it again. I am sure about the order, and fairly sure that little of the design changes.

It waits for enums, and for custom scalars if an input object contains one. `PetFilter` contains none. To select `Query.pets` in the demo, it also waits for object types without an ID, because the type of the field is `PetConnection!`.

### Unions, #2485

[#2485](https://github.com/isographlabs/isograph/pull/2485) lets an app select a union:

```text
search("ki", Option.None) {
  when Pet { name }
  when Clinic { address { city } }
}
```

24 of its 55 files conflicted, 4 of them expected files and 8 generated files of the demo. The others are all source files of the plugin in the stack, the README and a component of the demo, two tests and two docs.

- Still right: a union is an iso enum with one variant for each object type. The query asks for `__typename`. A generated table leads from the type to the variant. Each key inside a fragment starts with the type, as in `Pet__name`, because GraphQL does not allow one key for `String` and `String!`.
- To change: `Query.search` declares `Cell<Async<Result<Array<SearchResult>>>>`. The store keeps the type and the ID for such a link.
- To solve: an object of an unknown type makes the request fail, as the owner decided for now. The PR throws an error while it writes the response. On `i2`, the fields would then stay pending, and they have to become `Result.Err`. Parts of the response that come before the object are then in the store already.

Finding: write it again. I am sure about the changes. The handling of an unknown type is my reading of [fetch.ts](../../crates/graphql_plugin/src/fetch.ts), not a test.

It waits for object types without an ID, because a member of a union can be one. It waits for the three list PRs, because both unions of the demo schema are in lists.

### Interfaces, #2486

[#2486](https://github.com/isographlabs/isograph/pull/2486) lets an app select an interface:

```text
activities {
  time
  when VetVisit { reason }
}
```

152 of its 194 files conflicted, 127 of them expected files and 16 generated files of the demo. The others are `graphql_schema.rs`, `input.ts`, `lib.rs`, `read.ts`, `request.rs`, a component, a test and two docs. Many of the expected files change only because the test schemas contain the interface `Node`, which becomes a type.

- Still right: an interface is an iso enum with one variant for each object type that implements it. The fields of the interface are fields on the enum, and a project can declare more of them. A generated table leads from the variant to the object, so `time` and `when VetVisit { time }` read one value in the store.
- To change: the types of the fields get their layers, and each field of the interface gets its own file.
- Known bug: an object type that implements only an interface which implements a second interface gets no variant in the second one. Such a schema is not valid, but the test schema of Relay has one. The function `implementing_types` of the PR still behaves in this way.

Finding: write it again after unions. I am fairly sure, because it adds only one function to the runtime code of unions.

It waits for [#2485](https://github.com/isographlabs/isograph/pull/2485) in its new form. `Activity.time` in the demo also needs custom scalars.

### A request that starts at a union or an interface, #2487

[#2487](https://github.com/isographlabs/isograph/pull/2487) lets a nested `fn` be on a union or an interface, and a linked client field lead to one:

```text
activities {
  load: fn() => Cell* Async* Result* {
    time
    when VetVisit { reason }
  }
}
```

13 of its 56 files conflicted, 4 of them generated files of the demo. The others are `lib.rs`, `read.ts`, `request.rs`, the README and three components of the demo, a test and a doc. The conflicts come from the stack below it.

- Still right: one request has a fragment for each possible type, because the compiler does not know which object it is.
- To change: everything that [#2471](https://github.com/isographlabs/isograph/pull/2471) has to change, because it uses the same functions.
- Open: it is an error if one possible type does not implement `Node`, also if the nested `fn` selects nothing on it (Q123).
- Known gap: if the object is the query object itself, the fields of the interface wait forever.

Finding: write it again, last. I am sure about the order.

It waits for the new forms of [#2471](https://github.com/isographlabs/isograph/pull/2471) and [#2486](https://github.com/isographlabs/isograph/pull/2486).

## An order of work

The three list changes remain pending on `i2`. Each builds on the previous one.

1. [Braces select fields on each item](./async-enum/pr-braces-are-on-each-item-of-a-list.md), including the items in the payload of `Result.Ok`.
2. [Unwraps reach fields inside lists](./async-enum/pr-unwraps-go-through-lists.md), so each pet's `name` can become a string.
3. [The GraphQL plugin declares the list](./async-enum/pr-graphql-list-fields-declare-their-list.md) as `Cell<Async<Result<Array<Pet>>>>` for `[Pet!]!`. The reader can then get an array of objects. Nullable items and nested lists of objects still need changes to how the plugin stores a response.

Several changes can proceed independently of the list work.

- The generated selections can give the number of lists around each object. The plugin can then use that number instead of inspecting the response.
- The [enum proposal](./graphql-plugin/pr-graphql-enums.md) can proceed independently of list traversal in the reader. Its check for unknown values uses the generated list depth. Q124 concerns the variant identifiers.
- Omitting an argument for `Option.None` needs no new type. Input objects build on omission and enums, and on custom scalars when a member has one. Q120 and Q121 concern custom scalars.
- A query for an object that a linked client field returns needs the answer to Q122. The new plans for selection sets are on `i2`.

The rest depends on which types a query uses.

- Objects without an ID need the generated list depth for IDs that include a position. Reading pet names through `Query.pets` in the demo also needs the three list changes for `PetConnection.edges`, an input object for `PetFilter` and enums for `Species` and `PetOrder`.
- Other forms of lists of objects, such as `[Pet]!` and `[VetVisit!]`, need the three list changes and the generated list depth.
- Unions need objects without an ID and the three list changes for the demo. Interfaces build on unions. The demo also needs a custom scalar for `Activity.time`.
- A request that starts at a union or an interface needs interfaces and the query for a linked client field. Q123 depends on the answer to Q122.

[#2474](https://github.com/isographlabs/isograph/pull/2474) has no place in this order, because no step needs it.

The old branches are a source of tests. More test cases for the stack are in `refs/old-worktrees/graphql-stack-tests`, and a version of the docs is in `refs/old-worktrees/graphql-stack-docs`. Their expected files do not fit `i2`, and their schemas, pages and servers can be used again after a change of the syntax.

## Questions for the owner

### Q119: What happens to #2474?

- [#2474](https://github.com/isographlabs/isograph/pull/2474) lands after a rebase. Every plugin then receives all entrypoints, and the API for plugins changes now, without a plugin that uses the new ability.
- It is closed, and `additions` stays as it is. A function `project_files` comes together with the file of all queries.
- It stays open until that file is built. Each change of the API for plugins then causes more conflicts.

### Q120: Does a project have to declare a custom scalar that it does not use?

- Yes. The compiler needs no special case. A project with the GitHub schema declares about 12 scalars at the start.
- No, as [#2482](https://github.com/isographlabs/isograph/pull/2482) does. The plugin then checks each field, argument and input object for scalars without a declaration, and has an error of its own.

### Q121: Can a custom scalar be a `struct`?

- No, only an `entity`. The plugin needs no conversion, and the API for plugins gets one function less. An author cannot write such a value in a literal, so it always comes from a parameter.
- Yes. An author can write `Location { lat: 47, lng: 8 }` in a literal. The plugin generates a conversion for each such `struct`.

### Q122: What happens if no request can find the object?

An example is `field Root.favoritePet to Pet` with a selection of `name`, if `Pet` does not implement `Node`. The same holds for a nested `fn` on such a pet.

- It is a compile error with a new message, such as ``Expected a type that implements `Node`, found `Pet`.`` An app that gets the values of this object from another request then does not compile.
- The field waits, as today. The compiler stays silent, and such an app works.

### Q123: Is a nested `fn` on an interface an error if one possible type does not implement `Node`?

- Yes, always, as in [#2487](https://github.com/isographlabs/isograph/pull/2487). No page can wait forever for this reason. One type without `Node` forbids every such nested `fn`, and the author writes it inside the `when` of another type.
- Only if the nested `fn` selects something that this type has. Fields of the interface count, so this helps only for a nested `fn` with nothing but `when`.
- No. The fields wait for an object of this type, as they do today for an object without `Node`.

This question only matters if Q122 is answered with an error.

### Q124: What happens to an enum value that is not a valid name in iso, such as `created_asc`?

- The plugin maps it to `Created_asc`. An enum value can have its own mapping independently of the [mapping for types](./graphql-plugin.md#names).
- The compiler reports an error. A field with that enum cannot be selected until the plugin can represent its values.
