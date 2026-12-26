# The GraphQL plugin

The plugin reads a GraphQL schema and provides entities and fields. Core holds them like the author's declarations. No type, function, config key or error text of core names GraphQL, a schema, a query, a server or a request. In step 1 the plugin provides declarations. In step 2 it can change what a `fn` selects. In step 3 it computes one argument for a field that it provides, and that argument holds the text of the request. Nothing in this doc was compiled. The code it refers to is at commit 5855811af. The example below shows the result of all three steps.

## What the author does and sees

```graphql
# schema.graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  viewer: User! }
type User implements Node { id: ID!  name: String  bio: String }
```

```tsx
// from src/ProfilePage.tsx
// isograph.config.json: { "source_files": ["src/**/*.tsx"], "plugin_files": ["schema.graphql"] }
export const ProfilePage = iso(`field Root.ProfilePage { query { viewer { Profile } } }`)(/* renders Profile */);
export const Profile = iso(`field User.Profile { name  loadBio: fn() => bio }`)(/* calls loadBio on a click */);
iso(`fn() => ProfilePage`);
```

- The plugin holds the parsed schema. It provides `entity Query`, `entity User`, `struct ID(String)`, `field Query.viewer to User`, `field User.id to ID`, `field User.name to Option<String>` and `field User.bio to Option<String>`. It leaves out `Query.node`, because interfaces are left out at first. It also provides two fields that the schema does not have: `field Root.query to Query @disposable` and `field User.node to User @disposable`.
- Core holds these declarations and the author's in one index. It resolves `viewer` on `Query` as it resolves any field. Hover, completion and the error for a misspelled field work on both.
- In step 2, the plugin changes `fn() => bio` to `fn() => node { bio }`, because the page has not requested `bio`.
- In step 3, core asks the plugin for an argument for the steps of `Root.query` and `User.node`. The plugin answers with `query { viewer { id name } }` and `query($id: ID!) { node(id: $id) { ... on User { id bio } } }`. It adds `id` to every record that has one.
- The generated plan holds each text as a literal argument. When the page loads, the function of `Root.query` sends the first text. When the user clicks, the function of `User.node` sends the second one with the `id` of its record.

## What crosses the line

`CompilationProfile` is the existing trait that selects the host language. Four functions on it cross from the plugin to core. Each has a default that provides nothing, so a project without a plugin does not change. There is no new trait.

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait CompilationProfile: Sized + 'static {
    type HostLanguage: HostLanguage;
    /// Step 1. The declarations, and the errors of the files that they come from. The default is empty.
    fn provided_declarations(db: &IsographDb<Self>, client: ClientId) -> (Vec<ProvidedDeclaration>, Vec<Diagnostic>);
    /// Step 1. The text of a file that a provided declaration names. The default is an error.
    fn provided_file(db: &IsographDb<Self>, client: ClientId, path: ArtifactPath) -> DiagnosticResult<String>;
    /// Step 2, as in #2043. The default returns `selection`.
    fn wrap(db: &IsographDb<Self>, client: ClientId, record: &IsoType, selection: ReaderSelectionItem<VariableName>) -> DiagnosticResult<ReaderSelectionItem<VariableName>>;
    /// Step 3. One more argument for the function of `field`, which depends on what is selected on its records. The default is `None`.
    fn argument(db: &IsographDb<Self>, client: ClientId, field: SelectableKey, records: &RecordPlanKey) -> DiagnosticResult<Option<ArgumentValue<PlanVariable>>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvidedDeclaration {
    pub iso_literal_text: String,
    /// The generated file whose default export is the function of a `field`, or has the type of an `entity`. `None` for a `struct` and an `enum`.
    pub function: Option<ArtifactPath>,
}
```

- `provided_declarations` is called by the memo that builds the index of names. Core parses each text and looks it up like a literal of a file. The text says that `User` has a field `name`, and nothing says where `User` comes from.
- `provided_file` is called when the compiler writes files, once for each file that the project uses. Core writes the text and does not read it. Core has to receive it, because the compiler deletes every file in `__isograph` that it did not generate. It is a separate function because the GitHub schema has about 1,500 types and 5,900 fields, and a project selects few of them.
- `wrap` is called when core resolves a `fn`. Core treats the result as if the author had written it. Entities and fields are not enough here: in `fn() => bio`, the function of `bio` runs on a record that has no `bio`, and no declaration can change what the author selected.
- `argument` is called when core writes the step of a field that is declared with `to`. Core appends the value to the arguments of the step. Entities and fields are not enough here: the function of `Root.query` receives `self` and `parameters`, and both are equal on two pages that select different fields.

From core to the plugin, no new type crosses. The plugin calls public memos: `plugin_file_paths` (new), `file_contents`, and in step 3 `nested_record_plan`. It looks up its own facts, such as the GraphQL type of `User.name`, in its own schema by `SelectableKey`. Core therefore stores no data for the plugin.

Two details go beyond what the owner described. `function` also names the file with the type of an opaque entity, because `types.ts` needs a type for `User`. Errors are returned next to the declarations, as `ExtractedIsoLiterals` does, so that one broken type in the schema leaves the other types available in the editor.

## Step 1: the plugin provides declarations

### Lookup

A provided declaration has no file, so it needs an identity next to `LiteralId`, which stays the identity of a literal in a file. `declarations` is the one function that lists declarations, and every lookup by name reads it.

```diff
 // from crates/isograph_compiler/src/declaration_index.rs
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
+pub enum DeclarationId { Provided(ProvidedDeclarationId), Literal(LiteralId) }
+/// `index` is the position in the result of `provided_declarations`.
+#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
+pub struct ProvidedDeclarationId { pub client: ClientId, pub index: usize }

 // in `declarations`
-) -> impl Iterator<Item = (DeclaredName, LiteralId)> {
-    source_file_paths(db, client).iter().flat_map(/* unchanged */)
+) -> impl Iterator<Item = (DeclaredName, DeclarationId)> {
+    let literals = source_file_paths(db, client).iter().flat_map(/* unchanged */);
+    let provided = provided_names(db, client).iter().copied();
+    provided
+        .map(|(name, id)| (name, DeclarationId::Provided(id)))
+        .chain(literals.map(|(name, id)| (name, DeclarationId::Literal(id))))
 }
```

`literal_item`, `iso_literal`, `name_location`, `iso_literal_validation_errors` and `SourceIsoLiteralItem.id` take a `DeclarationId` instead of a `LiteralId`. For `Provided`, `iso_literal` returns the provided text and `name_location` returns `None`. The functions that resolve fields, targets, arguments and selections start from `literal_item` and do not change. These memos are new:

```rust
// from crates/isograph_compiler/src/provided_declarations.rs
/// The name that each provided declaration declares. One that does not parse is left out.
pub(crate) fn provided_names<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<(DeclaredName, ProvidedDeclarationId)>;
/// The errors of the plugin's files, then those of the provided declarations.
pub fn provided_declaration_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<Diagnostic>;
/// The provided declarations that the project's literals name or that `wrap` adds, and those that these name in their types and parents.
pub fn used_provided_declarations<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeSet<ProvidedDeclarationId>;
/// The files that the config lists in `plugin_files`.
pub fn plugin_file_paths<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeSet<RelativePathToSourceFile>;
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
+pub enum IsoLiteralContext<TLiteralContext> { Embedded(TLiteralContext), Standalone, Provided(Option<ArtifactPath>) }
+/// Where the function of a field or the type of an opaque entity is.
+pub enum HostValue<'db, TLiteralContext> { Literal((RelativePathToSourceFile, &'db TLiteralContext)), Artifact(ArtifactPath) }
```

`IsoLiteral::declaration` gives `Provided(None)` the errors of a `.iso` file: a `field` needs a function, and an `entity` needs a type. It also refuses a provided `fn`. `field_literal_context` and `entity_literal_context` return a `HostValue` instead of a path and a context.

The TypeScript generator imports the default export for `Artifact`. It writes no `param_type.ts`, no `parameters_type.ts` and no overload of `iso` for such a declaration, because no `iso` call contains it. It writes `output_type.ts` and the alias in `types.ts` only for `used_provided_declarations`, and `generated_files` adds `provided_file` for the same set.

```ts
// generated by crates/graphql_plugin/src/files.rs, in __isograph/provided/User/name.ts
import { readOption } from '@isograph/graphql';
import { applyDirectly } from '@isograph/runtime';
import type { User } from '../../types';
export default ({ self }: { readonly self: User }) => applyDirectly(readOption<string>(self, 'name'));
```

`@isograph/graphql` is a new library of the plugin. Its type `GraphQLRecord<'User'>` holds the values of one response object, and it is the type of `User`. `readOption` throws an error that names the field when the record has no value for it.

### Files that the plugin reads

`plugin_files` is a new config key with the glob syntax of `source_files`. It needs the owner's approval. Core watches and loads these files and does not search them for iso literals. `ProjectGlobs` gets the field `plugin_files: Globs`. `should_include_file`, `matches_source_files` and `directory_walk` accept a path that either list matches, and `should_include_source_file` still reads only `source_files`. While the config is invalid, `source_file_paths` returns every file on disk, so it must then leave out files that are neither `.iso` nor of the host language. When the schema changes, the watcher loads the file, and `provided_declarations` and the index run again. A declaration with the same text gives the same result, so the memos that read it do not run again.

### Errors and collisions

`project_errors` puts `provided_declaration_errors` after the errors of the config. An error of the schema has a location in the schema file. An error in a provided declaration has no location, so it is reported at the config file with the text of the declaration. Built-in entities come first, then provided declarations, then the author's. The first definition of a name is its definition, and each later one is an error, as today.

- The schema has `User` and the author writes `entity User`. The error "Entity `User` is defined more than once." is at the author's literal. `field User.Avatar` is not a collision, and the author can write it.
- The schema has a type `Option`, or `url` and `URL` on one type. The error is at the provided declaration.
- Two plugins provide `User`. A profile with two plugins concatenates their lists, and the error is at the second declaration.

### In the editor

Completion, hover and the errors in selections need no change. Hover shows the declaration and the description from the schema, which the plugin writes as `@description`. Rename refuses a provided name. For fields this needs a fix: `selectable_definition_locations` drops a definition without a location, and must return `None` for it as `entity_definition_locations` does. Go to definition returns nothing at first. A later PR adds `location: Option<EmbeddedLocation>` to `ProvidedDeclaration`, an existing type that holds a path and a span. Go to definition then opens the schema, and an error in a provided declaration has that location.

### From GraphQL to iso

- Null and scalars: `bio: String` is `field User.bio to Option<String>`, and `id: ID!` is `field User.id to ID`. `Int` and `Float` are `Number`. `ID` is `struct ID(String)`. A custom scalar such as `DateTime` is `entity DateTime` with the TypeScript type `unknown`, because the schema does not say how its values are encoded. The author can add `field DateTime.text`.
- Lists: `tags: [String!]!` is `field Repo.tags to Array<String>`. `friends: [User!]!` is `field User.friends to User`, and its function returns an array (open question 1).
- Objects: `type User` is `entity User` with one `field` for each GraphQL field. It is not a `struct`, because a `struct` says that every record has every key, and a response has only the requested ones.
- Arguments: `avatarUrl(size: Int): String!` is `field User.avatarUrl(size: Option<Number>) to String`. A selection passes every argument, as in `avatarUrl(Option.None)`.
- Enums: `enum Order { ASC desc }` is `enum Order { ASC Desc }`. A type or a variant in iso starts with an uppercase letter, so the plugin changes the first letter and its functions convert the values.
- Input objects: `input StarInput { repo: ID!  note: String }` is `struct StarInput { repo: ID  note: Option<String> }`.
- Unions: `union Owner = User | Team` is `enum Owner { User(User) Team(Team) }`, and a selection reads it with `when User { name }`.
- Left out at first: interfaces, mutations, subscriptions, names that start with `_`, and every field whose type or argument uses one of these. A selection of such a field gives the error that the field is not defined.

### The plugin and the built-in entities

The new crate `graphql_plugin` depends on core and on the existing crate `graphql_schema_parser`. The profile in `crates/ts_graphql_react_isograph_cli/src/main.rs` implements the functions of the trait by calling it. Until step 3, the author writes the request in a field such as `field Root.viewer to User` and returns `graphqlRecord('User', response.viewer)` from the library.

The planned `built_ins.iso` is a file on disk with `@builtin` on its declarations. Provided declarations exist only in memory. Both use the parser, the index and the lookups above. They cannot also share the file, because the schema must not produce a generated iso file.

## Step 2: the plugin changes what a `fn` selects

`wrap` receives the type of the record and the selection of each `fn`. If the schema has that type and the type has an `id`, the plugin puts the selection under `node`, unless the selection is `node` already. The author who writes `loadBio: fn() => bio` receives the value of `node`, a pending request for `{ bio }`, and the generated type says so. `wrap` cannot read what an author's field selects, because the memo that computes it can be the one that called `wrap`, and Pico panics on a cycle. `fn() => Card` therefore becomes `node { Card }` even if `Card` reads no GraphQL field.

## Step 3: the plugin computes the request

The plan of a record holds the merged selections of every field that reads the record, with all arguments substituted. `argument` receives the key of that plan. The plugin reads it with `nested_record_plan`, writes the text, and continues into the records of its own fields. It stops at a `fn` and at another field that sends a request.

```diff
 // generated by crates/typescript_artifacts/src/execution_plan.rs
   field: Root__query,
-  args: [],
+  args: [{ kind: 'List', value: [{ kind: 'Literal', value: 'query { viewer { id name } }' }, { kind: 'List', value: [] }] }],
```

The inner list holds the values of the variables in the text. The plugin's function receives the outer list as its last parameter. This changes the plan and needs the owner's approval. `ExecutionPlanStep.arguments` is documented as "One value for each parameter of `field`", and a printed step can now have one more. There is no new kind of step, no new field of a step and no change in the runtime.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// The written arguments of `step`, then the one that the profile adds.
pub fn step_arguments<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, step: &ExecutionPlanStep) -> DiagnosticResult<Vec<ArgumentValue<PlanVariable>>>;
```

The TypeScript generator calls `step_arguments` where it reads `step.arguments` today. `project_errors` calls it for every step when the project has no other error, because the plans exist only then. `nested_record_plan` does not call it, so the plugin can read plans without a cycle. The function that sends HTTP requests comes from the author, and a field is enough for it. The plugin provides `field Root.query to Query @disposable { graphqlNetwork }`, and the author declares `field Root.graphqlNetwork`. The records keep that function for `User.node`.

## Pull requests

Users notice nothing from PRs 1 to 5 and 9.

1. The index and the lookups use `DeclarationId`, and `provided_declarations` exists. The section "Sources" of `mental-model.md` describes it instead of a trait.
2. `IsoLiteralContext` and `HostValue` exist, and the generator imports a default export for `Artifact`.
3. `used_provided_declarations` and `provided_file` exist, and `generated_files` reads them.
4. `project_errors` reports `provided_declaration_errors`, and rename refuses a provided field.
5. The config accepts `plugin_files`, and the compiler watches these files.
6. `graphql_plugin` provides objects, scalars, nulls and lists. Authors can select the fields of a schema on records that they request themselves. The demo uses this in the PR above.
7. Enums, input objects and unions follow in one PR each. Each adds the fields that use them.
8. Provided declarations have a location, and go to definition opens the schema.
9. `argument` and `step_arguments` exist.
10. The plugin provides `Root.query`. Authors no longer write the request of a page.
11. The plugin provides `User.node`. Authors can write `fn() => node { bio }`.
12. The plugin implements `wrap`, which #2043 adds. Authors can write `fn() => bio`.

## Open questions

1. What is the iso type of `friends: [User!]!`? With `to User`, `friends { name }` works today, as `field<T> Connection<T>.edges to Edge<T>` does in the demo, but hover shows `User` for a list. With `to Array<User>`, hover is exact, but `{ name }` would select on the array, so core needs a new rule that applies a selection to each item. The recommendation is `to User`, with the GraphQL type in the description, because core does not change.
2. What does `fn() => { name bio }` load when the page already has `name`? With `node { name bio }`, one request returns both, and `name` is requested again. With `{ name node { bio } }`, only `bio` is requested, but `bio` is one level below where the author wrote it. With an error and a quick fix, the author chooses. The recommendation is `node { name bio }`, because both values come from one response and stay next to each other.
3. The author's `field Root.me to User` returns a record, and a page selects `me { bio }`. No request of the plugin contains `bio`. With an error at compile time, the author writes `me { node { bio } }`, and the records that authors request themselves since PR 6 stop working in PR 10. With an error at run time, those records keep working, and a missing `bio` is found only when the page runs. The recommendation is the error at compile time, because the plan already shows that no request contains `bio`.
4. Can a step have one more argument? The alternative computes the text in the browser from the nested plan. Then `argument` does not exist, but the runtime must pass the nested plan, its variables and the name of each variant to the function of a field. These are three additions to the runtime, and the texts are not known before the page runs. The recommendation is the argument.

## Not verified

- The time to build and check about 7,400 declarations, which the GitHub schema gives, has not been measured.
- An error of `argument` can name the field. Finding the literal that leads to its step needs a walk that this doc does not define.
- A schema type with an `id` and its own field `node` collides with the field that the plugin adds. The collision is an error, and the plugin needs another name if such schemas are common.
