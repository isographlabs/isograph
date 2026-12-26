# The GraphQL plugin

A plugin provides entities and fields, and a project can use several plugins at once. Core holds these entities and fields like the author's declarations. This doc defines what core knows about a plugin, and the first plugin, which reads a GraphQL schema. No type, function, config key or error text of core names GraphQL, a schema, a query, a server or a request. In step 1 a plugin provides declarations. In step 2 it can change what a `fn` selects. In step 3 it computes one argument for a field that it provides, and for GraphQL that argument holds the text of the request. The example below shows the result of all three steps.

## What the author does and sees

```graphql
# schema.graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  viewer: User! }
type User implements Node { id: ID!  name: String  bio: String }
```

```tsx
// from src/ProfilePage.tsx
// isograph.config.json: { "source_files": ["src/**/*.tsx"], "plugins": { "graphql": { "files": ["schema.graphql"] } } }
export const ProfilePage = iso(`field Root.ProfilePage { query { viewer { Profile } } }`)(/* renders Profile */);
export const Profile = iso(`field User.Profile { name, loadBio: fn() => bio }`)(/* calls loadBio on a click */);
iso(`fn() => ProfilePage`);
```

- The GraphQL plugin holds the parsed schema. It provides `entity Query`, `struct User { id: ID @id }`, `struct ID(String)`, `field Query.viewer to User`, `field User.name to Option<String>` and `field User.bio to Option<String>`. It leaves out `Query.node`, because interfaces are left out at first. It also provides three fields that the schema does not have: `field Root.query to Query @disposable`, `field User.node to User @disposable` and `field User.graphqlNetwork`, which `node` uses to send its request.
- The function of `User.Profile` receives the ID of the user as `self`, as for every struct with an `@id` key ([store.md](runtime/store.md)). When two responses contain the same user, a store that keeps what it constructed uses one `Profile` for both.
- Core holds these declarations and the author's in one index. It resolves `viewer` on `Query` as it resolves any field. Hover, completion and the error for a misspelled field work on both.
- In step 2, the GraphQL plugin changes `fn() => bio` to `fn() => node { bio }`, because the page has not requested `bio`.
- In step 3, core asks the GraphQL plugin for an argument for the steps of `Root.query` and `User.node`. The plugin answers with `query { viewer { id name } }` and `query($id: ID!) { node(id: $id) { ... on User { id bio } } }`. It adds `id` to every record that has one. The generated plan holds each text as a literal argument. When the page loads, the function of `Root.query` sends the first text. When the user clicks, the function of `User.node` sends the second one with the ID that it receives as `self`.
- A second plugin, such as one named `sql` that reads tables, can provide `entity Order` and `field User.orders to Order @disposable` for the same project. `Profile` can then select `orders { total }` next to `name`. The function of `orders` receives the ID of the user as `self`, which the GraphQL plugin requests for every user. Neither plugin knows the other.

## What crosses the line

`CompilationProfile` is the existing trait that selects the host language. It gets a list of plugins, and a plugin is a name and four functions. There is no new trait. Plugins are compiled into the `isograph` binary, and the config names the ones that a project uses.

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait CompilationProfile: Sized + 'static {
    type HostLanguage: HostLanguage;
    const PLUGINS: &'static [Plugin<Self>] = &[];
}
// from crates/isograph_compiler/src/plugin.rs
/// The name in the config, and of the plugin's folder in `__isograph/provided`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PluginName(pub &'static str);
pub struct Plugin<TProfile: CompilationProfile> {
    pub name: PluginName,
    /// Step 1. The declarations, and the errors of the files that they come from.
    pub provided_declarations: fn(&IsographDb<TProfile>, ClientId) -> (Vec<ProvidedDeclaration>, Vec<Diagnostic>),
    /// Step 1. The text of a file that a declaration of this plugin names.
    pub provided_file: fn(&IsographDb<TProfile>, ClientId, ArtifactPath) -> DiagnosticResult<String>,
    /// Step 2. The selection of a `fn` on a record whose entity this plugin provides.
    pub wrap: fn(&IsographDb<TProfile>, ClientId, &IsoType, ReaderSelectionItem<VariableName>) -> DiagnosticResult<ReaderSelectionItem<VariableName>>,
    /// Step 3. One more argument for a field of this plugin, which depends on what is selected on its records.
    pub argument: fn(&IsographDb<TProfile>, ClientId, SelectableKey, &RecordPlanKey) -> DiagnosticResult<Option<ArgumentValue<PlanVariable>>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedDeclaration {
    pub iso_literal_text: String,
    /// `None` for a `struct` and an `enum`.
    pub function: Option<ProvidedFunction>,
}
/// A generated file. `EntityType` has the type of an opaque `entity`. The default export of the others is the function of a `field`. `Attached` receives the same `self` as the function of an author's field. `ReadsRecord` receives the record, as the function of a member does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProvidedFunction { EntityType(ArtifactPath), Attached(ArtifactPath), ReadsRecord(ArtifactPath) }
```

- `provided_declarations` is called for each plugin that the config names, by the memo that builds the index of names. Core parses each text and looks it up like a literal of a file. The text says that `User` has a field `name`, and nothing says where `User` comes from.
- `provided_file` is called when the compiler writes files, once for each file that the project uses, on the plugin whose declaration names the file. Core writes the text and does not read it. Core has to receive it, because the compiler deletes every file in `__isograph` that it did not generate. It is a separate function because the GitHub schema has about 1,500 types and 5,900 fields, and a project selects few of them.
- `wrap` is called when core resolves a `fn`, on the plugin that provides the entity of the record. Core treats the result as if the author had written it. Entities and fields are not enough here: in `fn() => bio`, the function of `bio` runs on a record that has no `bio`, and no declaration can change what the author selected.
- `argument` is called when core writes the step of a field that is declared with `to`, on the plugin that provides the field. Core appends the value to the arguments of the step. Entities and fields are not enough here: the function of `Root.query` receives `self` and `parameters`, and both are equal on two pages that select different fields.

Core asks exactly one plugin about a file, a `fn` or a step, so plugins do not compete, and their order in `PLUGINS` has no meaning. When the entity or the field is the author's or built in, core calls no plugin. From core to a plugin, no new type crosses except `PluginName`. The plugin calls public memos: `plugin_file_paths` (new), `file_contents`, and in step 3 `nested_record_plan`. The GraphQL plugin looks up its own facts, such as the GraphQL type of `User.name`, in its own schema by `SelectableKey`. Core therefore stores no data for the plugin. Three details go beyond what the owner described. `EntityType` exists because `types.ts` needs a type for `Query`. `ReadsRecord` exists because the ID alone does not contain the name of a user (open question 1). Errors are returned next to the declarations, as `ExtractedIsoLiterals` does, so that one broken type in the schema leaves the other types available in the editor.

## Step 1: a plugin provides declarations

### Lookup

A provided declaration has no file, so it needs an identity next to `LiteralId`, which stays the identity of a literal in a file. `declarations` is the one function that lists declarations, and every lookup by name reads it.

```diff
 // from crates/isograph_compiler/src/declaration_index.rs
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
+pub enum DeclarationId { Provided(ProvidedDeclarationId), Literal(LiteralId) }
+/// `index` is the position in the result of `provided_declarations` of `plugin`.
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
+pub struct ProvidedDeclarationId { pub client: ClientId, pub plugin: PluginName, pub index: usize }
 // in `declarations`
-) -> impl Iterator<Item = (DeclaredName, LiteralId)> {
-    source_file_paths(db, client).iter().flat_map(/* unchanged */)
+) -> impl Iterator<Item = (DeclaredName, DeclarationId)> {
+    let literals = source_file_paths(db, client).iter().flat_map(/* unchanged */);
+    let provided = provided_names(db, client).iter().map(|(name, id)| (name.dereference(), DeclarationId::Provided(id.dereference())));
+    provided.chain(literals.map(|(name, id)| (name, DeclarationId::Literal(id))))
 }
```

`literal_item`, `iso_literal`, `name_location`, `iso_literal_validation_errors` and `SourceIsoLiteralItem.id` take a `DeclarationId` instead of a `LiteralId`. For `Provided`, `iso_literal` returns the provided text and `name_location` returns `None`. The functions that resolve fields, targets, arguments and selections start from `literal_item` and do not change. These memos are new:

```rust
// from crates/isograph_compiler/src/provided_declarations.rs
pub(crate) fn provided<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, plugin: PluginName) -> (Vec<ProvidedDeclaration>, Vec<Diagnostic>);
/// The names that each declaration of each plugin declares, by the name of the plugin. A `struct` also declares its members. One that does not parse is left out.
pub(crate) fn provided_names<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<(DeclaredName, ProvidedDeclarationId)>;
/// For each plugin, the errors of its files, then those of its declarations.
pub fn provided_declaration_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<Diagnostic>;
/// The provided declarations that the project's literals name or that `wrap` adds, and those that these name in their types, parents and selections.
pub fn used_provided_declarations<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeSet<ProvidedDeclarationId>;
/// The files that the config lists for `plugin`.
pub fn plugin_file_paths<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, plugin: PluginName) -> BTreeSet<RelativePathToSourceFile>;
```

### The function of a field

`IsoLiteral.context` is `Some` for a literal in TypeScript and `None` for one in a `.iso` file. A provided declaration is a third case.

```diff
 // from crates/isograph_compiler/src/host_language.rs
 pub struct IsoLiteral<TLiteralContext> {
     pub iso_literal_text: String,
-    pub context: Option<TLiteralContext>,
+    pub context: IsoLiteralContext<TLiteralContext>,
 }
+pub enum IsoLiteralContext<TLiteralContext> { Embedded(TLiteralContext), Standalone, Provided(Option<ProvidedFunction>) }
+/// Where the function of a field or the type of an opaque entity is.
+pub enum HostValue<'db, TLiteralContext> { Literal((RelativePathToSourceFile, &'db TLiteralContext)), Artifact(ArtifactPath) }
```

`IsoLiteral::declaration` gives `Provided(None)` the errors of a `.iso` file: a `field` needs a function, and an `entity` needs a type. It also refuses a provided `fn`, and a `ReadsRecord` on an entity that another plugin or the author declares, because only the plugin that provides an entity knows what its records contain. `field_self` of #1995 decides what a function receives as `self`. For `ReadsRecord` it returns `FieldSelf::Record`, as it does for a member. The step then has `selfKey: null`, which #1993 defines, so the plan and the runtime do not change. `field_literal_context` and `entity_literal_context` return a `HostValue` instead of a path and a context. The TypeScript generator imports the default export for `Artifact`. It writes no `param_type.ts`, no `parameters_type.ts` and no overload of `iso` for such a declaration, because no `iso` call contains it. It writes `output_type.ts` and the alias in `types.ts` only for `used_provided_declarations`, and `generated_files` adds `provided_file` for the same set.

```ts
// generated by crates/graphql_plugin/src/files.rs, in __isograph/provided/graphql/entities/User/fields/name.ts
import { readOption } from '@isograph/graphql';
import { applyDirectly } from '@isograph/runtime';
import type { User } from '../../../../../types';
export default ({ self }: { readonly self: User }) => applyDirectly(readOption<string>(self, 'name'));
```

`__isograph/provided` has one folder for each plugin, with the name of the plugin and nothing else in it. Inside its folder, the GraphQL plugin writes `entities/Query/type.ts` and `entities/User/fields/name.ts`, so a folder never mixes fixed names with names from the schema. A `function` outside the folder of its plugin is an error of that declaration. `@isograph/graphql` is a new library of the GraphQL plugin. The functions of the plugin return records that hold the values of one response object and the function that sends requests. The type of `User` in `types.ts` has only `id`, because that is the only key that every user has. The type of `Query`, which has no ID, is `GraphQLRecord<'Query'>`. `readOption` accepts any record and throws an error that names the field when the record has no value for it.

### The config and the files of a plugin

```diff
 // from crates/isograph_config/src/compilation_options.rs
 pub struct IsographProjectConfig {
+    /// The plugins that the project uses, by name.
+    #[serde(default)] pub plugins: BTreeMap<String, PluginConfig>,
 }
+/// `files` holds glob patterns with the syntax of `source_files`.
+#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq)]
+#[serde(deny_unknown_fields)] pub struct PluginConfig { pub files: Vec<String> }
```

The new config key needs the owner's approval. A name that is not in `PLUGINS` is an error of the config: "This compiler has no plugin `rest`. It has `graphql`." Core calls only the plugins that the config names. A project cannot use one plugin with two schemas in the first version, because both schemas would provide `entity Query` and `field Root.query`. Core watches and loads the files and does not search them for iso literals. `ProjectGlobs` gets the field `plugins: BTreeMap<PluginName, Globs>`. `should_include_file`, `matches_source_files` and `directory_walk` accept a path that any list matches, and `should_include_source_file` still reads only `source_files`. While the config is invalid, the plugins and their files are those of the last valid config, as `source_file_paths` keeps the files on disk. For this, `apply_project` stores `plugins` in a Pico singleton when the config is valid. `source_file_paths` must then leave out files that are neither `.iso` nor of the host language. When a file of a plugin changes, `provided_declarations` of the plugins that read it and the index run again. A declaration with the same text gives the same result, so the memos that read it do not run again.

### Errors and collisions

`project_errors` puts `provided_declaration_errors` after the errors of the config. An error in a file of a plugin has a location in that file. An error in a provided declaration has no location, so it is reported at the config file with the name of the plugin and the text of the declaration. Built-in entities come first, then provided declarations, then the author's. The first definition of a name is its definition, and each later one is an error, as today.

- The schema has `User` and the author writes `entity User`. The error "Entity `User` is defined more than once." is at the author's literal. `field User.Avatar` is not a collision, and the author can write it.
- The schema has a type `Option`, `url` and `URL` on one type, or its own field `User.node`. The error is at the provided declaration.

### In the editor

Completion, hover and the errors in selections need no change. Hover shows the declaration and the description, which the plugin writes as `@description`. Rename refuses a provided name. For fields this needs a fix: `selectable_definition_locations` drops a definition without a location, and must return `None` for it as `entity_definition_locations` does. Go to definition returns nothing at first. A later PR adds `location: Option<EmbeddedLocation>` to `ProvidedDeclaration`, an existing type that holds a path and a span. Go to definition then opens the file of the plugin, and an error in a provided declaration has that location.

### From GraphQL to iso

- Null and scalars: `bio: String` is `field User.bio to Option<String>`, and `login: String!` is `field User.login to String`. `Int` and `Float` are `Number`. `ID` is `struct ID(String)`. A custom scalar such as `DateTime` is `entity DateTime` with the TypeScript type `unknown`, because the schema does not say how its values are encoded. The author can add `field DateTime.text`.
- Lists: `tags: [String!]!` is `field Repo.tags to Array<String>`. `friends: [User!]!` is `field User.friends to User`, and its function returns an array (open question 2).
- Objects: a type with `id: ID!` is a `struct` with the one member `id: ID @id`, because the plugin requests `id` for every record of the type. GraphQL promises a unique ID only for types that implement `Node`. If a server gives two users the same `id`, a store takes them for one user. A type without `id: ID!`, such as `Query`, is an opaque `entity`. Its records have no ID, so a store takes the objects of two responses for two records. Every other GraphQL field of a type is a `field` with `ReadsRecord`. Such a field is not a member, because every record of a struct has every member, and a response has only the requested values.
- Arguments: `avatarUrl(size: Int): String!` is `field User.avatarUrl(size: Option<Number>) to String`. A selection passes every argument, as in `avatarUrl(Option.None)`.
- Enums, input objects and unions: `enum Order { ASC desc }` is `enum Order { ASC, Desc }`. A type or a variant in iso starts with an uppercase letter, so the plugin changes the first letter and its functions convert the values. `input StarInput { repo: ID!  note: String }` is `struct StarInput { repo: ID, note: Option<String> }`. `union Owner = User | Team` is `enum Owner { User(User), Team(Team) }`, and a selection reads it with `when User { name }`.
- Left out at first: interfaces, mutations, subscriptions, names that start with `_`, and every field whose type or argument uses one of these. A selection of such a field gives the error that the field is not defined.

### The GraphQL plugin and the built-in entities

The new crate `graphql_plugin` depends on core and on the existing crate `graphql_schema_parser`. It exports `pub const fn plugin<TProfile: CompilationProfile>() -> Plugin<TProfile>`, and the profile in `crates/ts_graphql_react_isograph_cli/src/main.rs` has `const PLUGINS: &'static [Plugin<Self>] = &[graphql_plugin::plugin()];`. Until step 3, the author writes the request in a field such as `field Root.viewer to User` and returns `graphqlRecord('User', response.viewer)` from the library, which throws when `response.viewer` has no `id`. `built_ins.iso` is a generated file on disk, and the plan is to read it as an ordinary source with `@builtin` on its declarations. Provided declarations exist only in memory. Both use the parser, the index and the lookups above. They cannot also share the file, because the schema must not produce a generated iso file.

## Step 2: a plugin changes what a `fn` selects

`reader_loadable` has the type of the record. It looks up the first definition of the record's entity and calls `wrap` of the plugin that provides it. It calls no plugin when the entity is the author's, when it is built in, as `Root` is, or when the type of the record is a type parameter. The lookup reads no selection, so it cannot be part of a cycle. If the entity has the field `node`, the GraphQL plugin puts the selection under `node`, unless the selection is `node` already. The author who writes `loadBio: fn() => bio` receives the value of `node`, a pending request for `{ bio }`, and the generated type says so. `wrap` cannot read what a field selects, because the memo that computes it can be the one that called `wrap`, and Pico panics on a cycle. `fn() => Card` therefore becomes `node { Card }` even if `Card` reads no GraphQL field, and so does `fn() => orders`, where `orders` belongs to another plugin. The request then asks for `id` and for what these fields select. A plugin that adds a field to the entity of another plugin cannot change a `fn` there. The plugin provides `node` for a type that implements `Node`, if the schema has `Query.node(id: ID!)`, because `Query.node` accepts no other ID.

## Step 3: a plugin computes an argument

The plan of a record holds the merged selections of every field that reads the record, with all arguments substituted. `argument` receives the key of that plan. The GraphQL plugin reads it with `nested_record_plan`, writes the text, and continues into the records of the fields in its schema. It leaves out every other field, because the plan already contains what that field selects. It stops at a `fn` and at another field that sends a request. In the generated plan, the step of `Root.query` then has `args: [{ kind: 'List', value: [{ kind: 'Literal', value: 'query { viewer { id name } }' }, { kind: 'List', value: [] }] }]` instead of `args: []`. The inner list holds the values of the variables in the text. The plugin's function receives the outer list as its last parameter. This changes the plan and needs the owner's approval. `ExecutionPlanStep.arguments` is documented as "One value for each parameter of `field`", and a printed step can now have one more. There is no new kind of step, no new field of a step and no change in the runtime. The new function `pub fn step_arguments<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, step: &ExecutionPlanStep) -> DiagnosticResult<Vec<ArgumentValue<PlanVariable>>>` in `execution_plan.rs` returns the written arguments, then the one from the plugin that provides `step.field`. The TypeScript generator calls it where it reads `step.arguments` today. `project_errors` calls it for every step when the project has no other error, because the plans exist only then. `nested_record_plan` does not call it, so the plugin can read plans without a cycle. The function that sends HTTP requests comes from the author, and a field is enough for it. The plugin provides `field Root.query to Query @disposable { graphqlNetwork }`, and the author declares `field Root.graphqlNetwork`. `User.node` receives only the ID as `self`, so it selects the function too: `field User.node to User @disposable { graphqlNetwork }`. The plugin provides `field User.graphqlNetwork to GraphQLNetwork` with `ReadsRecord`, which returns the function that the record keeps. `Root.query` and `User.node` are `Attached`, so a store keeps each request by the ID, the text and the variables.

## Pull requests

1. `Plugin` with `name` and `provided_declarations`, `PLUGINS` and `DeclarationId` exist. Each later PR adds the function that it calls. The section "Sources" of `mental-model.md` describes this list instead of a trait.
2. `IsoLiteralContext`, `ProvidedFunction` and `HostValue` exist, the generator imports a default export for `Artifact`, and `field_self` returns the record for `ReadsRecord`. This PR lands after #1998.
3. `used_provided_declarations` and `provided_file` exist, and `generated_files` reads them.
4. `project_errors` reports `provided_declaration_errors`, and rename refuses a provided field.
5. The config accepts `plugins`, and the compiler watches the files of each plugin. Users notice nothing from PRs 1 to 5 and 9.
6. The GraphQL plugin provides objects, scalars, nulls and lists. Authors can select the fields of a schema on records that they request themselves. The demo uses this in the PR above.
7. Enums, input objects and unions follow in one PR each. Each adds the fields that use them.
8. Provided declarations have a location, and go to definition opens the file of the plugin.
9. `argument` and `step_arguments` exist.
10. The GraphQL plugin provides `Root.query`. Authors no longer write the request of a page.
11. The GraphQL plugin provides `User.node`. Authors can write `fn() => node { bio }`.
12. The GraphQL plugin implements `wrap`. Authors can write `fn() => bio`. The open PR #2043 has `wrap` as a function of `CompilationProfile` that is called for every `fn`. It has to move to `Plugin` and be called for the plugin of the record's entity, so it lands after PR 1, and its test needs a plugin that provides the entity.

## Open questions

1. How does a store recognize a user, while the plugin's fields read the response? For example, one page selects `viewer { Profile, bestFriend { name } }`, and a later page selects `viewer { Profile, bestFriend { bio } }` for the same user.
   - `struct User { id: ID @id }`, and the plugin's fields receive the record. `Profile` receives the ID and is constructed once. `bestFriend` is read from each response, so both pages work. Core gets the variant `ReadsRecord`, which needs the owner's approval. The syntax, the plan and the runtime do not change. This doc describes this option.
   - `entity User` without an ID. Nothing is added, and the author's functions receive the whole record as `self`. The get-or-create store constructs `Profile` again for the second response, and React mounts the component again.
   - A struct with a member for each field of the schema. Nothing is added to core. A member has no parameters, so `avatarUrl(size: Int)` cannot be one. A member that was not requested is `undefined`, although its type is `String`.
   - `struct User { id: ID @id, values: UserValues }`, and the plugin provides `field User.bestFriend to User { values }`. Nothing is added to core. The store keeps `bestFriend` of the first response for the ID, so the second page reads `bio` from a record without it, and `readOption` throws. With the fields on `UserValues` instead, both pages work, but the author writes `viewer { values { bestFriend { values { bio } } } }`.
   - An ID on an opaque entity, such as `entity User @id`. This is new syntax. The entity has no key that `selfKey` can name, so the plan changes too, and the plugin's fields still need `ReadsRecord`.
   - The recommendation is the first option. Both pages work, `Profile` is constructed once, fields can have parameters, and the author writes `viewer { bestFriend { bio } }`. The only cost is one variant in core, which says that a function receives the record and names nothing of GraphQL.
2. What is the iso type of `friends: [User!]!`? With `to User`, `friends { name }` works today, as `field<T> Connection<T>.edges to Edge<T>` does in the demo, but hover shows `User` for a list. With `to Array<User>`, hover is exact, but `{ name }` would select on the array, so core needs a rule that applies a selection to each item, which #1964 adds for the members of a struct only. The recommendation is `to User`, with the GraphQL type in the description, because core does not change.
3. What does `fn() => { name, bio }` load when the page already has `name`? With `node { name, bio }`, one request returns both, and `name` is requested again. With `{ name, node { bio } }`, only `bio` is requested, but `bio` is one level below where the author wrote it. With an error and a quick fix, the author chooses. The recommendation is `node { name, bio }`, because both values come from one response and stay next to each other.
4. The author's `field Root.me to User` returns a record, and a page selects `me { bio }`. Core asks no plugin about `me`, because the author declares it, so nothing in this design reports at compile time that no request contains `bio`. `readOption` throws when the page runs. An error at compile time needs a fifth function, which core calls for such a step on the plugin of the record's entity, and it would also refuse the records that authors request themselves since PR 6. The recommendation is the error at run time, because the compiler cannot know whether the author's function returns `bio`.
5. Can a step have one more argument? The alternative computes the text in the browser from the nested plan. Then `argument` does not exist, but the runtime must pass the nested plan, its variables and the name of each variant to the function of a field. These are three additions to the runtime, and the texts are not known before the page runs. The recommendation is the argument.

## Not verified

- A prototype on commit d21c35b49 compiled `PLUGINS` over `IsographDb<Self>` and ran two plugins in one project, with memos in each function and with a `fn` that leads to itself. It covered the index, `wrap` and `argument`. The rest of this doc was not compiled. For open question 1, a scratch copy of the runtime with the get-or-create store (#2112) and `selfKey` (#1993) ran the first, second and fourth option with the results above. No branch contains both PRs. The time to build and check about 7,400 declarations, which the GitHub schema gives, has not been measured.
- The Pico store (step 6 of [store.md](runtime/store.md)) replaces data. That step has to define how it combines a response that has `name` with an earlier one that has `bio`, and that it calls a `ReadsRecord` function again for the new record.
- An error of `argument` can name the field. Finding the literal that leads to its step needs a walk that this doc does not define.
