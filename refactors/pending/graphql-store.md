# GraphQL requests and the store

Each `fn` that reads fields of the GraphQL plugin sends at most one request, and the library keeps the answers in a store of records that the app provides. Nothing of this doc is built, and [graphql-plugin.md](graphql-plugin.md) has the declarations.

## What the author and the app write

```tsx
export const HomePage = iso(`
  field Root.HomePage(id: String) { viewer { name }, pet(id) { when Some { PetCard } } }
`)(({ data }) => () => { /* `viewer` and `pet` are each a `PromiseWrapper` */ });
```

```tsx
// from demos/pets/src/App.tsx
const graphqlNetwork: GraphQLNetwork = ({ text, variables }) =>
  fetch(url, { method: 'POST', headers, body: JSON.stringify({ query: text, variables }) }).then((response) => response.json());
const globals = { graphqlStore: createGraphQLStore(), graphqlNetwork };
iso(`fn(id: String) => HomePage(id)`)(globals, route.id);
```

- The author writes no request and passes no store. Each field of the plugin declares `graphql: GraphQLView @global` as its last parameter, and the plugin declares the entities `GraphQLStore`, `GraphQLNetwork` and `GraphQLView` with `@provided`.
- The app provides the globals `graphqlStore` and `graphqlNetwork`, and TypeScript reports a missing one where the app starts the `fn`. The network adds the token and resolves with the answer of the server as it is.
- `fn`s that receive one store share its records, which is the normalized cache. A `fn` with a store of its own shares nothing, which is GraphQL without a cache. The declarations, the types and the author's code are the same in both cases. The store never removes a record, and an app that wants to drop the records creates a new store.

## The step of the plugin (needs approval)

A `fn` has a step when its plan, or a plan below it that is not the plan of another `fn`, passes the global `graphql`. An author's field that declares `graphql: GraphQLView @global` counts too, and a `fn` with only such fields has a view without values and sends nothing. The step runs before the plan, at each call of a `fn` in a selection set. Its value is the global `graphql` for that `fn` alone, so a page with a `fn` that starts later has two views.

```rust
// from crates/iso_value_check/src/plugin.rs. `Plugin` gets `pub step: Option<PluginStep>`.
pub struct PluginStep {
    pub function: LibraryFunction,
    pub provides: &'static str, // the global that the value of the step is, which the app does not provide
    pub globals: &'static [(&'static str, &'static str)], // the globals of the app that the function receives, with the entity of each
    pub arguments: fn(&serde_json::Value, &[PluginFile<'_>], EntityName, &PlanRecords) -> Result<StepArguments, Diagnostic<()>>, // for one `fn` on a record of the entity
}
/// The fields of the plugin that the plan of a `fn` constructs on one record, from the record of the `fn` down through the records of fields of the plugin. Selections that the plan merges are one. `arguments` has no global, and a variable is a variable of the `fn`.
pub struct PlanRecords { pub fields: Vec<PlanSelection>, pub variants: BTreeMap<(EntityName, VariantName), PlanRecords> }
pub struct PlanSelection { pub parent: EntityName, pub field: SelectableName, pub arguments: BTreeMap<VariableName, ArgumentValue<PlanVariable>>, pub records: PlanRecords }
pub struct StepArguments { pub variables: BTreeMap<String, PlanVariable>, pub constant: serde_json::Value } // `variables` has the variables of the `fn` that the function receives, by the names that the plugin gives them, and core passes `constant` as it is
// from crates/isograph_compiler/src/plugin_step.rs. `None` if the `fn` of `key` has no step of `plugin`. The memo `plan_selections` has the same parameters and returns the `PlanRecords`.
#[memo] pub fn plugin_step<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, key: LoadablePlanKey, plugin: PluginName) -> DiagnosticResult<Option<StepArguments>>;
```

```ts
type LoadableStep = { /* in libs/isograph-runtime/src/executionPlan.ts, with its members of today */
  /** Runs at each call, before the plan, with the variables of the `fn`. The plan runs with the globals that it returns, and its cleanup runs after the cleanup of the plan. `null` for a `fn` without a step. */
  readonly globals: ((variables: Variables, globals: Globals) => ItemCleanupPair<Globals>) | null;
};
// generated in src/__isograph/loadables/<hash>/loadable.ts, for `fn(id: String) => HomePage(id)`
const constant = { text: 'query($id: ID!) { viewer { id name } pet(id: $id) { id name nicknames species stats { cuteness } } }', /* … */ };
export default (globals: { readonly graphqlStore: GraphQLStore; readonly graphqlNetwork: GraphQLNetwork }, ...parameters: readonly [id: string]) => {
  const [graphql, cleanupView] = request(globals.graphqlStore, globals.graphqlNetwork, { id: parameters[0] }, constant);
  const [value, cleanup] = execute(record_plan__9c41f0b2a7d3e581().steps, parameters, { ...globals, graphql }, null);
  return [value, () => { cleanup(); cleanupView(); }] as ItemCleanupPair<Root__HomePage__output_type>;
};
```

- The generated module of a top-level `fn` calls the function of the step itself, here `request` of the library, which returns the view and its cleanup. `execute` and the steps of a plan therefore do not change, and only `LoadableStep` gets a member.
- The globals of the step are constant data of `Plugin` and not of `StepArguments`. `loadable_globals` of [global-variables.md](runtime/global-variables.md) walks declarations, also in a project with errors, where no plan exists. Where its walk finds `provides`, its result has `globals` of the step instead. The fields of the plugin declare only `graphql`.
- `constant` is private between the plugin and its library. The text has `id` where the type has one and `__typename` where the type is an interface or a union, also where no reader selects them.

## What a view shows

- The value of the step is the view of its `fn`. A view holds its own copy of the values of its last complete read of the store. The functions of the fields read the view and never the store.
- When the `fn` starts, the view reads the store. If the store has a value for each field of the request, the view is complete, and no request is sent. Otherwise the view sends its request, which is the only one that it ever sends, and the library writes `data` of the answer into the store in one write.
- After each write, a view of which a record was written takes all new values at once if the store has a value for each field of its request, and otherwise keeps what it has. A shared store therefore makes a view newer than it would be alone, or leaves it as it would be alone, and never makes it incomplete.
- The function of a field on `Root` supplies its value when the view is complete, so its reader gets a `PromiseWrapper`. Every value below is plain. A function finds its value by the key of the record, the iso name of its field and the values of its arguments. The generator passes the name, as in `readRecord('name')`. A record whose type has `id: String @id` is `{ id }`, and the ID is its key. Any other record is `{ key }`, and the library makes `key` from the key of the parent, the iso name of the field, its arguments and the position in a list.
- If the network rejects or the answer has no `data`, the view has the error, each `PromiseWrapper` of the `fn` has it, and the store does not change. `errors` beside `data` are not kept.

```text
PageA selects pet("1") { when Some { name } }, and PageB also selects species. The server has the name "Rex" when PageA asks and "Rex2" when PageB asks.
With one store, PageA shows "Rex". After the answer of PageB, a PageA that starts shows "Rex2" and sends no request.
With a store each, PageA shows "Rex", and PageB shows "Rex2".
PageD selects viewer { name }. PageC selects viewer and gets another person, without a name. The view of PageD keeps what it has.
```

## Values that change

With the runtime as it is, the function of a field is called once, when its `fn` starts. A page therefore shows its view as it was when it became complete, and a shared store is a cache for the `fn`s that start later. The PRs of this doc reach this state. The first entry of "Open" has what an open page needs to show the new values of its view.

## What no request asks for

- A field of the plugin on a record that an author's field supplied, as in `favorite { name }` with the author's `field Root.favorite to Pet`: "`Pet.name` is read on a record of `Root.favorite`, which no request asks for."
- A selection without an end, as in `field Pet.Chain { owners { pets { Chain } } }`: "A request has no end, because `Pet.Chain` selects itself below `Person.pets`."
- A `fn` with a step in a selection set on a record other than `Root`: "A request starts at `Root`, and a `fn` that this `fn` reaches is on a `Pet`." The first two are errors of `plan_selections`, and this one is an error of `arguments`.
- Needs approval: today only the generator reads plans, a plan exists only in a project without errors, and the key of the plan of a `fn` has no location. Core therefore adds a memo with the errors of `plugin_step` for the top-level `fn`s of a file. `compiler_errors_in_file` reads it, and it reports nothing while another check reports an error in any file. It reports each error at the literal of the top-level `fn` whose plan reaches the `fn` of the error.
- The author loads a record again with `invalidate(graphqlStore, id)`, in a function that declares `graphqlStore: GraphQLStore @global`, followed by a `fn` that starts. `invalidate` removes the values of the record from the store. That `fn` finds the store incomplete and sends its request, and its answer completes the open views.

## Pull requests

- The PRs of global variables come first, because the `ArgumentValue` of the compiler has no `Global` yet and the type of the globals of a `fn` is `{}`.
- `@provided` on an `entity` (#2222) comes before PR 5, because `crates/isograph_compiler/src/validation.rs:496` rejects the three entities today.

1. `PlanVariable` and `plugin.rs` move to `iso_value_check`, because `PlanSelection` names `ArgumentValue`.
2. Needs approval: `LoadableStep` has `globals`, and the generator prints `null`.
3. Needs approval: `Plugin` has `step`, core has `plan_selections` and `plugin_step`, `loadable_globals` replaces the global that a step provides, and the generator prints the call of the step.
4. Needs approval: the memo with the errors of `plugin_step` for a file.
5. The crate `graphql_plugin` declares the three entities and the parameter `graphql`, and returns the step. Its tests use the pets schema and the eight public schemas.
6. The package has the store, the view, `request`, `invalidate` and the six functions of the fields, which take the iso name of their field. The same PR has the generator that prints the name.
7. The pages of `demos/pets` run against the local server, with one store for all routes or with a store for each.

## Decisions for the owner (the doc builds the first option of each)

1. The view reaches the functions of the fields as a global that the step provides. The other option is a new input of the function of a provided field, which the runtime passes to every nested plan beside `globals`.
2. No type says "missing", so an open page can show older values than the store has until a later answer completes its view. The other option makes each field an `Option`, and each component checks each read.
3. Each field of the plugin on `Root` gives its own `PromiseWrapper`. One wrapper for all of them needs a field above them that the author selects, which is the `query` field.
4. An author's field on `Root` with the name of a field of the query type is an error. The other option renames the field of the schema, as in `viewer_`, which needs the names of the author's fields in the plugin.
5. A record without an ID is `{ key }`, and its struct stays empty. The other option declares `key: String @id` on these structs, so `self` is the key for every record, and a field `key` of the schema becomes `key_`.
6. A `fn` with a step on a record other than `Root` is an error, so no field of the plugin below a record loads later, and no list below a record has pages. The other option asks for `node(id: $id)` when the type implements `Node` and the query type has `node`.
7. A field of the plugin on a record that an author's field supplied is an error. The other option reads what the view has for that record, which needs a type that says "missing".
8. A request without an end is an error. The other option ends the text where a field selects itself a second time, and the values below that place need a type that says "missing".
9. An answer without `data` is an error of the view and is not in the store, so the next `fn` with the same request sends it again. The owner's rule "if it fetches an error, then it caches the error" was stated for a cache of responses. A store of records finds no requests, so the error has a place in it only if the store also keeps requests, which is the other option.
10. The author loads a record again with `invalidate` and a `fn` that starts. The other option is a parameter of the `fn` that says "send the request also if the store has the values", which needs a parameter that the plugin adds to a `fn`.

## Open

- An open page does not show the new values of its view. For that, the object of every selection set, at every depth, has to be a cell that is built from its selections. A record that is replaced has to be constructed before the old one is cleaned up, and the subscribers have to be called after both. One write has to be one delivery across every view and every `fn` of a page.
- An older answer that arrives late overwrites newer values.
- A record without an ID has its position in a list in its key, so an item that moves takes the stored fields of its new position.
