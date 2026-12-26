# The GraphQL plugin

A plugin provides entities and fields, and a project can use several plugins at once. The first plugin reads a GraphQL schema. In step 1, each request asks for all fields of a type, so a record always has every member. In step 3, each request asks only for what the page selects. The author's code is the same in both.

## 1. The architecture

- Core is the crates `isograph_compiler`, `isograph_lsp` and `isograph_cli`. It knows entities, fields, selections and the plan. It knows a plugin as a name and a function that returns declarations. It does not know GraphQL, a schema, a query, a request or TypeScript.
- The plugin is the crate `graphql_plugin`. It knows the GraphQL schema and iso syntax, and the names of the functions in its library. It does not know TypeScript, SWC, the plan or the project's files. It depends on `common_lang_types` and `graphql_schema_parser` and not on core, so it cannot call core.
- The generator of the host language is `typescript_artifacts`. It knows the plan and TypeScript. For a plugin it knows one value, the npm package of the library. It does not know which plugin that is.
- A binary passes its plugins to `isograph_cli::run`. Core has no list of plugins and no default. The binary `isograph` passes none. The binary `isograph-graphql`, from the crate `isograph_graphql_cli`, passes the plugin `graphql`. Its `main.rs` is the only file that names the plugin, the generator and the package together. A user who wants other plugins compiles a binary with a `main` of a few lines. No plugin is loaded at run time.
- Only plain data goes in and out of a plugin: the config, the contents of files, text with locations, and errors. A plugin never receives the database or a callback. A plugin can therefore call a WebAssembly module that is compiled into the binary: a small wrapper in Rust implements the functions of the interface. The interface does not support a module that is loaded at run time.
- The runtime is `@isograph/runtime`. It runs the steps of a plan and their cleanups. It does not know plugins.
- The library of the plugin is `@isograph/graphql`. It knows GraphQL responses and the types of the runtime. It does not know the schema or the project. A second host language needs its own library with functions of the same names.
- The author's code has selections, components and one function that sends a request. It does not call the plugin.

```text
compile time
  schema.graphql ──files──> graphql_plugin ──declarations, function names, constants──> core
  src/*.tsx ──iso literals──────────────────────────────────────────────────────────────> core
  core ──plan, types, constants──> typescript_artifacts ──> src/__isograph/*.ts

browser
  the author calls a page
    -> runtime runs the plan in src/__isograph
         -> request(...) of @isograph/graphql, with the constants from the plan
              -> the author's network function -> server
         -> the record arrives, and the runtime runs the nested plan on it
         -> the author's component
  the author calls the cleanup of the page -> the runtime cleans up each step -> the request is aborted
```

## 2. An example from end to end

This is the new demo `demos/blog`.

```graphql
# schema.graphql
interface Node { id: ID! }
type Query { node(id: ID!): Node  viewer: User!  latestPost: Post }
type User implements Node { id: ID!  name: String  bio: String  posts: [Post!]! }
type Post implements Node { id: ID!  title: String!  media: Media  author: User! }
union Media = Photo | Video
type Photo { url: String!  width: Int! }
type Video { url: String!  seconds: Int! }
```

The author writes a page and calls it. `ProfilePage` is the second entry point.

```tsx
// from demos/blog/src/pages.tsx
export const HomePage = iso(`
  field Root.HomePage {
    viewer { name }
    latestPost { when Some { PostCard } }
  }
`)(({ data }) => () => {
  const { viewer, latestPost } = useCell(data);
  const { name } = readPromise(viewer);
  const { Some: post } = readPromise(latestPost);
  return <main><h1>{name.value}</h1>{post != null && <post.PostCard />}</main>;
});
// from demos/blog/src/entrypoints.ts
export const loadHomePage = iso(`fn() => HomePage`);
```

The plugin returns these declarations. Core holds them in the same index as the author's.

```iso
struct User { id: String @id, name: Option<String>, bio: Option<String> }
struct Post { id: String @id, title: String, media: Option<Media> }
enum Media { Photo(Photo), Video(Video) }
struct Photo { url: String, width: Number }
struct Video { url: String, seconds: Number }
field Root.viewer to User @disposable
field Root.latestPost to Option<Post> @disposable
field User.posts to Post @disposable
field Post.author to User @disposable
```

`name` and `title` are members of a struct, which are fields without a function (#1964). Each `field` has a function of the library and its constants. For `User.posts`, the plugin builds this value:

```rust
// from crates/graphql_plugin/src/fields.rs
let mut posts = ProvidedDeclaration::new(
    posts_in_schema, // the place of `posts` in schema.graphql
    LibraryFunction {
        name: "requestList",
        constants: vec![
            "query($id: ID!) { node(id: $id) { ... on User { posts { id title media { __typename ... on Photo { url width } ... on Video { url seconds } } } } } }".to_owned(),
            r#"["List",{"media":["Option",["Union","Media",{"Photo":null,"Video":null}]]}]"#.to_owned(),
        ],
    }.wrap_some(),
);
posts.push("field User.");
posts.push_at("posts", posts_in_schema);
posts.push(" to Post @disposable");
```

The first constant is the text of the request. The second one says how the library turns the response into records: `null` becomes `Option.None`, and `__typename` becomes the `kind` of an enum value. The generator writes both into the step:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, in demos/blog/src/__isograph/record_plans
import { requestList } from '@isograph/graphql';
// one step of the plan of a `User`
{
  kind: 'ConstructDisposableField',
  field: requestList,
  args: [
    { kind: 'Literal', value: 'query($id: ID!) { node(id: $id) { ... on User { posts { id title … } } } }' },
    { kind: 'Literal', value: '["List",{"media":["Option",["Union","Media",{"Photo":null,"Video":null}]]}]' },
  ],
  selfKey: 'id', // #1993: the function receives the ID as `self`
  data: null,
  nested: record_plan__74e3879172c0d254,
},
```

In the browser, `HomePage` runs as follows:

- The runtime runs the steps of `Root`. `request` sends `query { viewer { id name bio } }`, and a second call sends the query for `latestPost`. Both are sent before the first response arrives. `data.viewer` and `data.latestPost` are promise wrappers.
- `latestPost` arrives. The library makes `{ kind: 'Option.Some', value: { id: 'p1', title: 'Compilers', media: { kind: 'Option.Some', … } } }`, and the runtime runs the nested plan on it. The step of `author` calls `request` with `self: 'p1'`, which sends `query($id: ID!) { node(id: $id) { ... on Post { author { id name bio } } } }`.
- `PostCard` reads `title` and `media` from the record, and waits for `author`.

`Post.author` is a link. The query of `latestPost` does not contain the author, because a query with all fields of each author and all fields of each of the author's posts would not end. The function receives only the ID of its own record, so the link asks for the author through the post. It needs no ID of the author, and it works the same for a list, for `null` and for a union. The cost is one more request in sequence, and one request for each post of a list.

### From GraphQL to iso

- A type that implements `Node` has an ID, if the schema has `Query.node(id: ID!)`. Its struct has `id: String @id`. For other types, `id` is an ordinary member, because GraphQL does not promise that it is unique.
- Each field of `Query` is a `field` on `Root`.
- On a type with an ID, a field without arguments is a member when no type with an ID is inside its value. This holds for scalars, for enums and for `media`. Every other field is a link with its own request.
- On a type without an ID, such as `PostConnection`, there is no ID to send another request with. Its fields are all members, and the query contains them. A record with an ID inside it, such as `edges { node }`, contains its own members and none of its links, so the text ends. A field that leads from such a type back to the same type is left out. The GitHub schema has 2 of these.
- A field with arguments is a `field` with parameters and its own request, also when all arguments are optional: `followers(first: Int): UserConnection!` is `field User.followers(first: Option<Number>) to UserConnection @disposable`, and the author writes `followers(Option.None)`. On a type without an ID it is left out, because there is no ID for its request. The GitHub schema has 63 of these.
- `String` can be null, so it is `Option<String>`, and `String!` is `String`. `Int` and `Float` are `Number`, and `ID` is `String`. A custom scalar is `entity DateTime`. The generator writes the type `unknown` for an entity that a plugin provides, because the schema does not say how the value is encoded.
- `[Post!]!` is the member `Array<Post>`. For a link it is `to Post` with `requestList`, as `field Root.terms to Term` in the Presidents demo returns a list. A list that can be null is open question 1.
- A union is an enum with one variant for each type. In `enum Order { ASC }` the variant is `Asc`, because a variant in iso starts with an uppercase letter and the second constant can say `["Enum","Order",{"ASC":"Asc"}]`.
- Interfaces, mutations, subscriptions and names that start with `_` are left out at first. A selection of such a field gives the error that the field is not defined.

For the GitHub schema this gives 4,524 members and 861 requests. The median request selects 668 characters of fields. The longest one, `Organization.auditLog`, selects 40,095. A server that limits the size of a query can reject it, and step 3 makes it smaller.

If the token may not read a field that can be null, the server returns `null` and an entry in `errors`. The library uses the response and reads `Option.None`. If the field cannot be null, the server removes the record around it, and the request fails when no record is left. In step 1 this can happen for a field that no page selects. The author can delete that field from `schema.graphql`.

## 3. The interfaces

### Between core and a plugin

```rust
// from crates/common_lang_types/src/plugin.rs
pub struct Plugin<TLibrary> {
    /// The key of the plugin in the section `plugins` of the config.
    pub name: PluginName,
    /// What the generator of the host language needs to import the library.
    pub library: TLibrary,
    /// Reads the value under the key of the plugin, and returns the files that
    /// the compiler loads and watches for the plugin.
    pub files: fn(&serde_json::Value) -> Result<Vec<PluginPath>, PluginConfigError>,
    /// Returns what the plugin declares when it reads these files.
    pub declarations: fn(&serde_json::Value, &[PluginFile<'_>]) -> ProvidedDeclarations,
}
pub struct PluginName(pub &'static str);
/// The path of a file, relative to the folder of the config file.
pub struct PluginPath(pub String);
pub struct PluginConfigError(pub String);
pub struct PluginFile<'a> { pub path: RelativePathToSourceFile, pub contents: &'a str }
/// The declarations, and the errors of the files.
pub type ProvidedDeclarations = (Vec<ProvidedDeclaration>, Vec<Diagnostic<DefinitionLocation>>);
/// A function that the library exports.
pub struct LibraryFunction {
    pub name: &'static str,
    /// The first values that the function receives in `parameters`.
    pub constants: Vec<String>,
}
/// An iso declaration, and the place in a file of the plugin of each part of its text.
pub struct ProvidedDeclaration { iso_literal_text: String, location: DefinitionLocation, located: Vec<(LiteralSpan, DefinitionLocation)>, function: Option<LibraryFunction> }
impl ProvidedDeclaration {
    /// `function` is `Some` for a `field` only.
    pub fn new(location: DefinitionLocation, function: Option<LibraryFunction>) -> Self;
    pub fn push(&mut self, text: &str);
    pub fn push_at(&mut self, text: &str, location: DefinitionLocation);
    /// The place of the text that contains the start of `span`, or else of the declaration.
    pub fn location_of(&self, span: LiteralSpan) -> DefinitionLocation;
}
// moved from crates/isograph_compiler/src/schema.rs
pub struct DefinitionLocation { pub path: RelativePathToSourceFile, pub span: FileSpan }

// from crates/common_lang_types/src/iso_literal_location.rs
pub enum DeclarationId { Provided(ProvidedDeclarationId), Literal(LiteralId) }
/// `index` is the position in the result of `declarations`.
pub struct ProvidedDeclarationId { pub client: ClientId, pub plugin: PluginName, pub index: usize }

// from crates/isograph_graphql_cli/src/main.rs
const GRAPHQL: Plugin<NpmPackage> = graphql_plugin::plugin(NpmPackage("@isograph/graphql"));
fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[GRAPHQL])
}
// from crates/isograph_cli/src/lib.rs
/// Runs the command line of a compiler with these plugins. Panics if two of
/// them have one name.
pub fn run<TProfile: CompilationProfile>(plugins: &'static [PluginOf<TProfile>]) -> ExitCode;
```

`files` and `declarations` are the whole interface in step 1. Core calls `files` when the config changes. It calls `declarations` in a memo, for each plugin that the config names, when the config or a file of that plugin changes. `declarations` receives the files in the order in which `files` returned them, with the unsaved text of the editor if there is one. It returns data. It cannot write a file, print code, read a selection, read a file that `files` did not return, or change a declaration of the author or of another plugin, because it receives none of these and its crate does not depend on core.

Everything about a selected field is in this data: its type, its function and its constants. Core asks for it once for all fields and not at each selection, because in step 1 the text of a request depends only on the field. For the GitHub schema, all 861 requests together select 759,000 characters of fields.

### Inside core

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait HostLanguage: Send + Sync + Sized + 'static {
    /// What the generator needs to import the library of a plugin.
    type PluginLibrary: Copy + Debug + Sync + 'static;
    // the other items do not change
}
pub type PluginOf<TProfile> = Plugin<<<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::PluginLibrary>;
// from crates/isograph_compiler/src/database.rs
impl<TProfile: CompilationProfile> IsographDb<TProfile> {
    pub fn new(plugins: &'static [PluginOf<TProfile>]) -> Self;
    pub fn plugins(&self) -> &'static [PluginOf<TProfile>];
}
// from crates/isograph_compiler/src/selectable_definition.rs, which #1964 adds
pub enum SelectableFunction { Attached, SelectMember, SelectListMember, Library(ProvidedDeclarationId) }
// from crates/isograph_compiler/src/provided_declarations.rs
/// What this plugin declares. `None` when the config does not name the plugin,
/// or when the config or one of the files has an error that prevents the call.
#[memo]
fn declarations_of_plugin<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, plugin: PluginName) -> Option<ProvidedDeclarations>;
/// The function of a provided field, and the library that exports it.
pub fn library_function<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, id: ProvidedDeclarationId) -> DiagnosticResult<(<TProfile::HostLanguage as HostLanguage>::PluginLibrary, &LibraryFunction)>;
/// The provided declarations that the author's literals name, and those that these name.
pub fn used_provided_declarations<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeSet<ProvidedDeclarationId>;
/// The errors of the files of each plugin, then those of its declarations.
pub fn provided_declaration_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<Diagnostic<DefinitionLocation>>;
```

- `run` passes the plugins to the daemon through `App::Context` of `freddie_cli`, and the daemon creates the database with them. Pico does not track the field `plugins` of the database. A memo can read it, because it never changes after the database is created.
- The index of declarations holds a `DeclarationId` where it holds a `LiteralId` today. The derived order puts provided declarations before the author's. The first definition of a name counts, and each later one is an error, as today.
- `literal_item` reads the text of a provided declaration from the memo `provided_text`, and `name_location` calls `location_of`. `iso_literal` returns only literals of the author. When a line is added to the schema, all places move and no text changes, so only the readers of places run again.
- A provided `fn`, a provided `field` without a function, and a `struct` with one are errors at the place of the declaration.

### What the generator needs

```rust
// from crates/typescript_artifacts/src/lib.rs
#[derive(Clone, Copy, Debug)]
pub struct NpmPackage(pub &'static str); // `HostLanguage::PluginLibrary` of TypeScript
```

For `SelectableFunction::Library`, the TypeScript generator calls `library_function`. It does four things that differ from an author's field:

- In a plan, it imports the function by its name from the package, and prints the constants in `args` before the arguments of the selection.
- In `output_type.ts`, it writes `import type { requestList as resolver } from '@isograph/graphql';`. The rest of that file is the same, so the type of `data.posts` comes from the return type of `requestList`.
- It writes no `param_type.ts` and no overload of `iso` for the field, because no `iso` call contains it.
- It writes files only for `used_provided_declarations`.

The constants are in `args`, and not in a call such as `field: requestList('query …')`, because the get-or-create store (#2112) takes two steps for equal when the record, the name of the field and `args` are equal. In step 3, two pages can have different texts for `Root.viewer`, and with the call they would share the first result. `args` is documented as one value for each parameter of the field. The new comment is "The constants of the field's function, then one value for each parameter."

### Between the runtime and the library

The library uses types that the runtime has today. The runtime does not change.

```ts
// from libs/isograph-graphql/src/index.ts
type StepInput = {
  /** The constants, then the arguments of the selection. */
  readonly parameters: readonly [text: string, conversion: string, ...values: ReadonlyArray<unknown>];
  /** The ID of the record. `null` on `Root`. */
  readonly self: string | null;
};
/** For a field whose value is one record. */
export declare function request(input: StepInput): readonly [
  {
    readonly mergedSelectionSet: <C>(construct: (record: never) => ItemCleanupPair<C>) => ItemCleanupPair<PromiseWrapper<C>>;
    readonly readerSelectionSet: <C, T>(constructed: PromiseWrapper<C>, read: (record: C) => T) => PromiseWrapper<T>;
  },
  CleanupFn,
];
/** `requestList` has the same type with `ReadonlyArray<C>` and `ReadonlyArray<T>` in the wrappers. */
export declare function requestList(input: StepInput): /* … */;
export type Network = (text: string, variables: { readonly [name: string]: unknown }, signal: AbortSignal) => Promise<GraphQLResponse>;
export declare function setNetwork(network: Network): void;
```

The runtime calls `request` when it runs the step. The library cannot read what the page selects. It receives `construct`, which constructs the selected fields on one record, and it decides when to call it. With functions that only throw and have these types, the demo passes the type check.

### The config and the files

```json
{
  "source_files": ["src/**/*.tsx"],
  "plugins": { "graphql": { "schema": "schema.graphql" } }
}
```

```rust
// from crates/isograph_config/src/compilation_options.rs, in `IsographProjectConfig`
/// The plugins that the project uses. Each key is the name of a plugin that
/// is compiled into the compiler. The plugin decides what the value can be.
#[serde(default)]
pub plugins: BTreeMap<String, serde_json::Value>,

// from crates/graphql_plugin/src/lib.rs
/// The value under the key `graphql` in the section `plugins` of the config.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphQLConfig {
    /// The path of the schema, relative to the folder of the config file.
    schema: String,
}

// from crates/isograph_compiler/src/configured_plugins.rs
/// A plugin that the config names.
pub struct ConfiguredPlugin {
    pub plugin: PluginName,
    /// The value under the key of the plugin.
    pub config: serde_json::Value,
    pub files: Vec<RelativePathToSourceFile>,
}
/// The plugins that the config names, and the errors of the section `plugins`.
/// A plugin with an error in its own section is not in the list.
pub type ConfiguredPlugins = (Vec<ConfiguredPlugin>, Vec<Diagnostic<Option<FileSpan>>>);
#[memo]
pub fn configured_plugins<TProfile: CompilationProfile>(db: &IsographDb<TProfile>) -> ConfiguredPlugins;
/// An error for each file that a plugin needs and that `client` cannot read.
#[memo]
pub fn unreadable_plugin_files<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<Diagnostic<Option<FileSpan>>>;

// from crates/isograph_cli/src/discover.rs
/// The files that the compiler loads. A mistake in the patterns of
/// `source_files` does not affect the files of the plugins.
pub(crate) struct ProjectFiles {
    pub globs: ConfigResult<ProjectGlobs>,
    pub plugin_files: ConfigResult<BTreeSet<RelativePathToSourceFile>>,
}
```

- Core reads the keys of `plugins` and passes the value under a key to the plugin of that name. A plugin without a key is not called.
- A mistake in the section is an error of the config file. The messages are:
  - "The config of the plugin `graphql` is not valid: unknown field `schem`, expected `schema`"
  - "This compiler has no plugin `rest`. It has `graphql`."
  - "The plugin `graphql` cannot read `../schema.graphql`, because it is not in the folder of the config file."
  - "The plugin `graphql` cannot read `__isograph/schema.graphql`, because it is in the folder of the generated files."
  - "The plugin `graphql` needs the file `schema.graphql`, which does not exist."
- Each of these errors is at the whole value under the key. `serde_json::Value` has no positions, so core finds the value in the text of the config, and the plugin cannot say which part of the value is wrong. A later improvement is that a plugin receives the JSON text of its value and that `PluginConfigError` has a position in it. The output of a `.js` or `.ts` config has no positions, so its errors have none either.
- A mistake in the value of one plugin does not affect the source files, the other plugins or `isograph format`. The compiler writes no files while the config has an error.
- The JSON schema of the config describes `plugins` as an object with any value for each name, because it is generated without the plugins.
- The compiler loads and watches the files and does not search them for iso literals. It watches only the folder of the config, so a file outside of it is an error. The path can be a link. The compiler notices a change of the file that the link leads to only when that file is in the folder of the config.
- The Babel plugin and the SWC plugin accept the key and do not use it.

### Places in the schema

- Go to definition on `User`, `name` or `posts` in a literal opens `schema.graphql` at `type User`, at `name` or at `posts`. `Root.viewer` opens the field `viewer` of `type Query`.
- Find references lists the place in the schema first, as the declaration.
- An error in a provided declaration is reported at the place of the part that is wrong. For example, `type Option` in the schema gives "Entity `Option` is defined more than once." at that type.
- When the author writes `entity User`, the error is at the author's literal, and its line "The earlier declaration." points to `type User`. For this, `RelatedInformation.literal` becomes a `DeclarationId`.
- Hover shows the declaration and its description and no place, as today. The graph shows a place only for a `fn`, and a plugin provides none.
- Rename of a provided name is refused, because the place is not in an iso literal. Rename of the author's `field User.Avatar` still works. `check_parent_entity` and `check_step` in `rename.rs` must skip a provided definition, or they would refuse it too.
- `definition_lsp_location` in `adapter.rs` computes lines only up to the last iso literal of a file. For a file of a plugin it must use the whole text.
- The server reads the text of the editor before the file on disk, and the plugin receives the same text, so the places fit what the editor shows. The VS Code extension does not send `.graphql` files today. Its `documentSelector` gets `{ scheme: 'file', pattern: '**/*.{graphql,graphqls,gql}' }`. The server answers other requests for such a file with nothing.

## 4. The step of a request

A request is the existing step `ConstructDisposableField`. The plan needs no new kind of step and no new property.

- Construct: the runtime calls `request`. It sends the request and returns the constructed field with a cleanup. The runtime calls `mergedSelectionSet`, which returns a pending value.
- The response arrives: the library calls `construct(record)`, and the runtime constructs the nested fields. Their cleanup belongs to the pending value (`transpose` in `PromiseWrapper.ts`).
- Cleanup before the response: the library aborts the `AbortSignal`. The nested fields are never constructed.
- Cleanup after the response: the nested fields are cleaned up first, and they abort their own requests. Then the request itself is aborted, which has no effect.
- An error of the request: the promise wrapper holds the error, and `readPromise` throws it in the component that reads it. The rest of the page works. If a component reads it outside of an error boundary, React shows nothing for the page.
- The get-or-create store: two pages with the same field, the same ID and the same constants share one request. The store never runs a cleanup, so it aborts nothing, and it also keeps an error.

### A step that nobody selected

No case needs one.

- A fetch that several fields share: a provided `field` can have a selection set, like the author's. If `field Root.viewer to User @disposable { session }` and `field Root.latestPost … { session }` select the provided field `Root.session`, core writes one step for `session`, runs it before both, gives them its value in `data` and cleans it up after them. This is the way for a plugin to insert a step.
- Two requests in one HTTP call: the library can collect the calls of `request` in one microtask. The plan does not change.
- Something for each loaded record, such as a subscription or an entry in a cache: the library calls `construct(record)` for each record, so it can run its own code and cleanup there. [onNormalize](runtime/on-normalize.md) is for the author's code on each record and has its own design.

## 5. What a request must know about the selections

- Step 1: nothing. The plugin computes the text and the conversion from the schema at compile time, and both are strings in the plan. The constants are strings, so a second host language prints them in the same way.
- Step 3: the members that the page selects, and only those of the plugin's own records. Core computes them at compile time from the plan and gives them to a second function of the plugin.
- A store that writes the records of a response, such as the Pico store: it needs the type and the ID of each record in the response. The second constant already follows the shape of the response. The plugin can add the name of each type and its ID key there. Nothing is normalized now, and constructed fields keep their data. That store is a separate design.

The runtime never passes the nested plan to a function. It would then have to pass its variables and the types of the variants as well, and the text would be unknown until the page runs.

### Step 3: only what is selected

```rust
// from crates/common_lang_types/src/plugin.rs, in `Plugin`
/// The constants of each of `fields`, in the same order. They replace the ones in the declarations.
/// `None` for a plugin whose constants do not depend on the selections.
pub constants: Option<fn(&[PluginFile<'_>], &[SelectedField]) -> Vec<DiagnosticResult<Vec<String>>>>,
/// A step of a field of this plugin.
pub struct SelectedField { pub parent: EntityName, pub name: SelectableName, pub record: SelectedRecord }
pub enum SelectedRecord {
    /// A function receives the record itself, so it can read every member.
    Whole,
    Parts(SelectedParts),
}
pub struct SelectedParts { pub members: BTreeMap<SelectableName, SelectedRecord>, pub variants: BTreeMap<VariantName, SelectedRecord> }
```

For `viewer { name, loadBio: fn() => bio, posts { title } }`, the plugin receives `Root.viewer` with the members `name` and `bio`, and `User.posts` with the member `title`. It answers with `query { viewer { id name bio } }` and with the text for `posts`.

Core computes a `SelectedRecord` from the plan of the record:

- A member adds itself, with the `SelectedRecord` of its value. A variant does the same.
- An author's field adds what it selects, because the plan contains those selections.
- A `fn` adds what it selects. It reads them from the same record later, so the request must ask for them now.
- A link and a field of another plugin add nothing. They send their own request with the ID, which the plugin always adds.
- `Whole` is the result when a selection has no selection set, and when the author declares a field on a type without an ID or on every type (`field<T> T.describe`). The function receives the record as `self` there. A field on the union `Media` therefore asks for all members of its types.

So a function can never read a member that was not requested, and `types.ts` stays correct. The author's code does not change from step 1: a member stays a plain value, and a link stays a promise wrapper. The library, the step and the place of the constants do not change either. The only new part is this function, and core calls it once for all steps, so the schema is parsed once (10 ms for the GitHub schema in a release build).

A later step can put a link into the request of its parent when the page selects it. `data.author` is then a promise wrapper that already has its value, and the author's code stays the same. For this the function of the link needs the record and not only the ID.

### Step 2: a plugin changes a `fn`

In step 1 the record already has `bio`, so `fn() => bio` needs no request and no function of the plugin. Open question 2 asks whether step 2 is still wanted.

## 6. Who sends the request

A configured URL. The library sends the request itself:

```ts
// from src/main.tsx
configure({ url: '/graphql', headers: () => ({ authorization: `Bearer ${readToken()}` }) });
```

A generated file. The config has the URL, and the generator writes a file for it:

```ts
// generated by crates/typescript_artifacts/src/network.ts, in __isograph
export const network = (text, variables, signal) => fetch('/graphql', { method: 'POST', body: JSON.stringify({ query: text, variables }), signal });
```

A function of the author:

```ts
// from demos/blog/src/network.ts
setNetwork(async (text, variables, signal) => {
  const response = await fetch('/graphql', {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${readToken()}` },
    body: JSON.stringify({ query: text, variables }),
    signal,
  });
  return response.json();
});
```

This doc uses the function of the author. A token, a retry, a persisted query or a test with constant responses is then ordinary code. The configured URL covers only the first of these, and each further need adds an option. The generated file needs a rule in the TypeScript generator for one plugin, and it cannot read a token. None of the three needs TypeScript in the plugin.

`setNetwork` sets one function for the whole page. On a server that renders for several users at once, the function has to find the token of the current user itself, for example with `AsyncLocalStorage`. The alternative is a function in the `Environment`, next to `store`. Then the runtime has to pass the environment to the function of each field, which is a change of the runtime for one plugin.

## 7. Several plugins

This section is speculation. Nothing in it is built or tested, except that two plugins can provide declarations in one project.

- One selection: a plugin `sql` reads its own files and provides `field User.orders to Order @disposable`. Then `viewer { name, orders { total } }` works. The function of `orders` receives the ID of the user. The SQL plugin has to know from its own files that there is an entity `User`, because it does not receive the declarations of the GraphQL plugin. If `User` does not exist, the error is at `orders` in the SQL plugin's file.
- A link back: `field Order.customer to User` of the SQL plugin would have to return a complete `User`, which only the GraphQL plugin can load. If the schema has `Query.user(id: ID!): User`, the author can load the customer from `Root`: a component reads `customerId` of the order and calls `fn(id: String) => user(id) { when Some { name } }`. A direct link needs a way for one provided field to call the function of another, and this doc has none.
- Order: fields on the same record start in the same run of the plan, so `Root.viewer` and `Root.report` do not wait for each other. `orders` waits for `viewer`, because its record arrives with that response. An error of `orders` does not affect `viewer`.
- The same plugin twice, for two servers: both schemas have fields such as `Root.viewer`, and two definitions of one name are an error, so this does not work in the first version. It needs a name for each use in the config, and the library needs that name as a constant to select the network function.
- Shared: the store, the plan, the index and the runtime. Not shared: files, constants, the library and the network function. The store does not take an ID of one plugin for an ID of another, because the name of the field is part of its key.

## 8. Pull requests

1. Three refactors: `DefinitionLocation` moves to `common_lang_types` (#2159), a definition holds the text of its literal (#2160), and the index of declarations holds a `DeclarationId` (#2161).
2. The interface: the types of `plugin.rs`, `HostLanguage::PluginLibrary`, the argument of `run`, the crate `graphql_plugin` and the binary `isograph-graphql`. The plugin declares nothing, and core only stores the list. This PR needs `App::Context` in `freddie_cli`. A small PR above it builds the binary in the release job on each platform. Publishing it is not decided.
3. The config accepts `plugins` and reports the mistakes in it.
4. The compiler loads and watches the files of the plugins, and reports a file that it cannot read. Nothing reads the texts yet.
5. The compiler calls `declarations`. The index and the lookups read provided declarations, with their places. `RelatedInformation` has a `DeclarationId` (#2162).
6. The editor uses the places: the lines of the whole text, find references, and rename of an author's field on a provided entity (#2163).
7. `project_errors` reports `provided_declaration_errors` (#2164).
8. `SelectableFunction::Library` exists, and the TypeScript generator prints the `LibraryFunction`. This PR lands after #1964 and #1998.
9. The generator writes files only for `used_provided_declarations`.
10. The VS Code extension sends the unsaved text of a schema, and the editor shows the errors in it.
11. The crate `graphql_plugin` provides types, unions, links and the fields of `Query` without arguments. `@isograph/graphql` has `request` and `requestList` with their types, and both throw. `demos/blog` is checked in with its generated files and its graph. `.github/workflows/js.yml` runs its type check, and `scripts/regenerate-demo-graphs.sh` writes its graph. Until here the demo does not run.
12. `request` and `requestList` send requests, and `setNetwork` exists. `demos/blog` runs in a browser against a small server in the demo.
13. Fields with arguments, enums and input objects, in one PR each.
14. Step 3: core computes `SelectedRecord`, then the plugin has `constants`.

## Open questions

1. What is the type of a list that can be null, such as `nodes: [Post]`? In the GitHub schema, 318 of 343 lists of objects can be null.
   - `Option<Array<Option<Post>>>` is exact. The author cannot select anything in it, because only a member with the declared type `Array<X>` applies a selection set to each item, and `when Some { title }` selects on the array. It needs a new rule in core: the value of a variant is also taken for a list.
   - `Array<Option<Post>>`, and the library turns `null` into an empty list. Nothing changes in core. The author cannot tell a missing list from an empty one.
   - The recommendation is the second option for lists of objects. A list of scalars has the exact type, because nobody selects in it.
2. Does `fn() => bio` load `bio` when it is called? With all fields it reads the record, and in step 3 the page requests `bio` with the record.
   - A plugin can change the selection of a `fn` (#2043). `fn() => bio` then returns a promise wrapper of `bio`. The page requests less, but an author's code that reads a plain value in step 1 breaks when step 2 lands.
   - The plugin provides `field User.refetched to User @disposable`, which requests the user by its ID, and the author writes `fn() => refetched { bio }`. Core does not change, and the selection shows that a request is sent.
   - The recommendation is the second option, and #2043 is closed.
3. Is one request for each link acceptable until step 3? `posts { author { name } }` sends one request for each post, also when all posts have the same author. The library can collect the requests of one microtask into one HTTP call, which removes the extra round trips but not the repeated data. The recommendation is to accept it, because the demo is small and the alternative puts all members of the author into every query for posts.
4. What happens to the provided declarations while the config has an error? This needs an answer before PR 5.
   - With the types of section 3, `declarations_of_plugin` returns `None` while the config does not parse or the value of the plugin is wrong. Each name of the schema is then undefined, so one mistake in the config causes an error at every use.
   - The source files do not have this problem. `ProjectFiles` keeps the patterns of the last valid config and the paths of the plugin files, so their texts stay in the database.
   - `ProjectFiles` does not solve it for the declarations. It belongs to the task that reads the disk, and it has only paths. `declarations` also needs the value of the plugin, which the database reads from the current text of the config.

## What was tested

- `demos/blog` was compiled with the branch of #1964. A script then made the changes that PR 8 describes in the generated files. The type check passes, and it reports `name.valu` as an error. With the library of PR 12 and a small server function, both pages rendered in Node with the requests of section 2. A cleanup aborted the open requests, a failed `author` reached `readPromise`, and no rejection was unhandled.
- The get-or-create store of #2112, with `selfKey`, sent one request for equal constants and one ID, and another request for another text or ID.
- The computation of `SelectedRecord` ran on the real plans, with a test for each rule about members, variants, links, `fn` and `Whole`, except for a field on every type.
- PRs 2 to 4 have tests: the config with its errors, the files on disk, and the binary `isograph-graphql` with a config that names the plugin.
- Not tested: the changes in the editor, the time to check all declarations of the GitHub schema, and the generator itself.
