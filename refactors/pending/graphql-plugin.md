# The GraphQL plugin

A plugin provides entities and fields, and a project can use several plugins at once. The first plugin reads a GraphQL schema. It returns the entities and the fields as Rust values. The compiler prints them as the text of an iso file and treats this text like `built_ins.iso`: it reads the text in memory and writes it to `__isograph/sources`.

```iso
// printed by the compiler, in src/__isograph/sources/graphql.iso
struct Pet @readonly @source("schema.graphql", Option.Some(SourcePosition { line: 7, column: 6 })) {
  id: String @id @source("schema.graphql", Option.Some(…))
}

field Pet.name to String @readonly @provided @source("schema.graphql", …)
```

- This part of the plugin reads the schema, declares its types and fields, and gives each field its type, its function and the constant of that function. A project can therefore select every field, and the compiler, the editor and TypeScript check the selection. [graphql-store.md](graphql-store.md) has the functions of the fields, the requests and the store, with which a page runs.
- `@readonly` says that a rename does not change the declaration. The formatter can change its layout. `@source` says where the declaration comes from. `@provided` says that a plugin has the function of the field. The three do not depend on each other.

## 1. The model

```graphql
# demos/pets/schema.graphql, shortened
interface Node { id: ID! }
type Query {
  viewer: Person!  pet(id: ID!): Pet  pets(filter: PetFilter): [Pet!]!
  search(text: String!, limit: Int = 10): [SearchResult!]!
}
type Person implements Node { id: ID!  name: String! }
type Pet implements Node {
  id: ID!  name: String!  nicknames: [String!]!  species: Species!
  stats: PetStats  weightHistory: [Float]
}
type PetStats { cuteness: Int! }
enum Species { CAT DOG }
union SearchResult = Pet | Person
input PetFilter { species: [Species!]  minimumAge: Int! = 0 }
```

The plugin returns these declarations. The block leaves out `@readonly` and `@source`, and `@provided` on each `field`. The comments name the function of the library.

```iso
struct Query {}
struct Person { id: String @id }
struct Pet { id: String @id }
struct PetStats {}
enum Species { CAT, DOG }
enum SearchResult { Pet(Pet), Person(Person) }
struct PetFilter { species: Option<Array<Species>>, minimumAge: Number }
field Root.viewer to Person                                                       // readLink
field Root.pet(id: String) to Option<Pet>                                         // readOptionalLink
field Root.pets(filter: Option<PetFilter>) to Pet                                 // readLinks
field Root.search(text: String, limit: Option<Number>) to SearchResult            // readLinks
field Person.name to String                                                       // readScalar
field Pet.name to String                                                          // readScalar
field Pet.nicknames to String                                                     // readScalar
field Pet.species to Species                                                      // readScalar
field Pet.stats to Option<PetStats>                                               // readOptionalLink
field Pet.weightHistory to Option<Number>                                         // readScalar
field PetStats.cuteness to Number                                                 // readScalar
```

### Structs and fields

- A struct says that each of its members is there. A GraphQL response has only what the request selected. The struct of a GraphQL type therefore has only `id`, and each other field of the type is a `field`, also a scalar and an enum.
- `id: String @id` is a member if the type implements the interface `Node` and that interface declares `id`, because only `Node` promises that the ID is unique. The struct of any other type is empty, and its `id` is a `field` like the others.
- An input object is a struct with all its members, because the author writes the whole value.
- Each field of the query type is a `field` on `Root`, so the author writes no field for the request. The query type is also a struct with the same fields and the same functions, because a field of another type can have the query type as its type.
- An author's field on `Root` cannot have the name of a field of the query type. Core reports "Field `Root.viewer` is defined more than once." at the declaration that is later in its order of the files. For a name that differs only in case, such as a page `Root.Viewer`, it reports "The names of the fields `Root.Viewer` and `Root.viewer` differ only in case." The author renames their field.

### Types

- `T!` is `T`, and `T` is `Option<T>`. `Int` and `Float` are `Number`, and `ID` is `String`.
- The type of a `field` leaves out the outermost list, for objects and for scalars, because a selection set applies to each item. `field Root.terms to Term` in the Presidents demo follows the same rule. `[String!]!` and `[String!]` are `to String`, `[String]` is `to Option<String>`, and `[[Int!]!]!` is `to Array<Number>`.
- An argument and a member of an input object write each list: `[Species!]` is `Option<Array<Species>>`.
- A selection passes every argument, because iso has no default values. The plugin does not use the default of the schema: `limit: Int = 10` is `limit: Option<Number>`, and the author writes `Option.Some(10)`.
- A GraphQL enum is an enum without payloads. A union is an enum with one variant for each type.
- An interface is an enum too, with one variant for each object type that names it after `implements`. GraphQL requires that an object type names each of its interfaces itself, also those that another interface implements. `interface Actor { login: String! }` with the types `User` and `Bot` is `enum Actor { Bot(Bot), User(User) }`. An interface is never a variant. An interface that no type implements is an enum without variants.
- A field of an interface is a `field` on the enum, such as `field Actor.login to String`. A selection can use it beside a variant: `actor { login, when User { name } }`. The function of such a field, and the function of an author's field on an interface, receive the value of the enum as `self`, such as `{ kind: 'Actor.User', value: … }`, and not an ID. This also holds for `Node`, whose `id` is a `field`.
- The `@source` of a variant is the name of the interface after `implements` in the object type. For a union, it is the name of the type in the union.
- The text declares every type of the schema except scalars, also a type that only a mutation uses or that nothing uses.
- The author declares the type of a custom scalar: ``export const DateTime = iso(`entity DateTime`)<string>();``. Without the declaration, each provided declaration that names `DateTime` has the error "Entity `DateTime` is not defined.", also if nothing selects the field (open question 1).
- `Mutation` and `Subscription` are structs with fields like every other object type. At first, `Root` has no field for them, so a page cannot select them.
- The member `id` has no parameters. If the field `id` of a type that implements `Node` has arguments in the schema, the text does not have them.

### Names

The plugin gives each name of the schema a name that is valid in iso, and it turns that name back into the name of the schema when it talks to the server. No name causes an error, and nothing is left out because of its name.

- A name that is valid in iso and free does not change. This includes names of fields and members that start with `_`, such as `_service`, `_meta` and `_and`.
- A type and an enum value need an uppercase first letter. `query_root` is `Query_root`, `created_asc` is `Created_asc`, and `ASC` stays as it is. A name that starts with `_` gets the prefix `V`: `_text` is `V_text`, and `_1536X1536` is `V_1536X1536`.
- An argument cannot be called `true` or `false` in iso. `true` is `true_`.
- A name that is taken gets `_` at its end, repeated until it is free. `scalar date` beside `scalar Date` is `Date_`.
- Core refuses two entities, or two fields or members of one type, whose names differ only in case. Such a name is therefore taken too: the field `a` beside `A` is `a_`. Two enum values or two arguments can differ only in case, such as `CREATED_ASC` and `Created_asc`.
- A name that is valid in the schema keeps its form, and the renamed one gives way. Several renamed names get their names in alphabetical order, so the order of the declarations in the schema changes nothing. If two valid names differ only in case, such as `URL` and `Url`, only one can keep its form. It is the first in alphabetical order, so `Url` is `Url_`.
- The names of the types depend on all types of the schema, also on those that do not parse. A syntax error in one type therefore does not rename another.
- The names of the built-in entities are taken, in any case. `type Root` is `Root_`, `type option` is `Option_`, and `scalar Number` and `scalar string` are `Number_` and `String_`, which the author declares. The standard scalars `Int`, `Float`, `String`, `Boolean` and `ID` stay the built-in types.
- Core passes these names to the plugin. A memo of core reads them from `built_ins.iso`, so there is no second list, and a new built-in entity needs no change of a plugin. It renames a type of the schema that has its name.

```rust
// from crates/graphql_plugin/src/names.rs
/// The name in iso for each of `names`, which are all names of one group in the schema: its types, or the fields, the enum values or the members of one type, or the arguments of one field.
/// `taken` are the names of the built-in entities for the types, and empty for every other group.
pub(crate) fn iso_names<TName: Copy + Ord + Lookup, TIsoName: Copy + From<StringKey> + Lookup>(names: impl IntoIterator<Item = TName>, kind: NameKind, taken: &BTreeSet<TIsoName>) -> BTreeMap<TName, TIsoName>;
pub(crate) enum NameKind { Entity, Selectable, Variant, Argument }
```

The way back uses the same map, read from its values to its keys. It depends only on the schema and the names of the built-in entities, and no two names of a group have the same name in iso, so each name in the map leads back to exactly one. The standard scalars have no way back: `Int` and `Float` are both `Number`, and `ID` and `String` are both `String`. The type of a variable in a request therefore comes from the argument in the schema, and not from the iso type. The text of a request also needs the names of fields, arguments and types in the schema, for example in `... on query_root`. The keys of an input object go back in the variables. Two kinds of names are values at runtime: an enum value goes back in the variables and gets its iso name in a response, and `__typename` in a response is a type of the schema, which gives the variant of a union or of an interface. A field gets its iso name when the library reads a response. Nothing is built for the requests.

### Errors of the schema

- A schema without a query type has the error "The schema has no query type." at the start of the file.
- A type, a field, an argument, a member or an enum value that is defined twice, and a type that is not defined, are errors at their place. GraphQL does not allow such a schema.
- An extension of a type that does not exist or that is of another kind is an error at the name of the type, because the declarations lack what the extension adds.
- A definition that does not parse is one error. Its type is not declared, and a field with that type stays in the text.
- A field with a type that is not defined also stays in the text, with the name from the schema. Of two definitions with the same name, the text has the last one.
- The plugin reports no other mistake in a schema, because the declarations do not depend on it. For example, an interface as the type of an argument is `Option<Node>`, as for every other type.

### What the author writes

```tsx
// from demos/pets/src/pages.tsx
export const PetCard = iso(`
  field Pet.PetCard { name, nicknames, species, stats { when Some { cuteness } } }
`)(({ data }) => () => { /* … */ });
export const HomePage = iso(`
  field Root.HomePage(id: String) {
    viewer { name }
    pet(id) { when Some { PetCard, weightHistory } }
    pets(Option.None)
  }
`)(({ data }) => () => {
  const { viewer, pet } = useCell(data);
  const found = readPromise(pet).Some;
  return <main><h1>{readPromise(useCell(readPromise(viewer).name))}</h1>{found != null && <found.PetCard />}</main>;
});
```

- `viewer`, `pet` and `pets` are each a promise wrapper, and so is every link below them, such as `stats`, because every link waits for its value in the store (see [graphql-store.md](graphql-store.md)). A scalar such as `name` is a cell of a promise wrapper. The value of `nicknames` is a `ReadonlyArray<string>`. The value of `weightHistory` is a `ReadonlyArray<Option<number>> | null`, because a list that can be null gives `null`.
- A selection without a selection set receives the record itself. For a scalar or an enum, this is the value. `pets` is a `ReadonlyArray<Pet>`, and the type `Pet` has only `id`. A `PetStats` without a selection set is its record, which holds only its store key.
- The function of an author's field receives the ID as `self` if the type has one, and else the record, which holds its store key. It selects what it needs, as `PetCard` does.

## 2. The architecture

- Core is the crates `isograph_compiler`, `isograph_lsp` and `isograph_cli`. It knows entities, fields, selections and the plan. It knows a plugin as a name and a few functions that take and return data. It does not know GraphQL or TypeScript.
- The plugin is the crate `graphql_plugin`. It knows the GraphQL schema, the types and the names of iso, and the names of the functions in its library. It writes no iso text. It does not know TypeScript, SWC, the plan or the project's files. It depends on `common_lang_types`, `graphql_schema_parser`, `iso_types`, `isograph_parser` and `line_index` and not on core, so it cannot call core.
- The generator of the host language is `typescript_artifacts`. It knows the plan and TypeScript. For a plugin it knows only the npm package of the library.
- A binary passes its plugins to `isograph_cli::run`. The binary `isograph` passes the plugin `json`, which provides `field<T> T.json`. The binary `isograph-graphql`, from the crate `isograph_graphql_cli`, passes the plugin `graphql`. Its `main.rs` is the only file that names the plugin, the generator and the package together.
- Only plain data goes in and out of a plugin: the config, the contents of files, the names of the built-in entities, declarations and errors. A plugin never receives the database or a callback. It can therefore call a WebAssembly module in the binary.
- The library of the plugin is `@isograph/graphql`. A second host language needs its own library with functions of the same names. The runtime `@isograph/runtime` does not know plugins.

```text
schema.graphql --files--> graphql_plugin --entities, fields, function names--> core
src/*.tsx --iso literals------------------------------------------------------> core
core --iso text--> src/__isograph/sources/graphql.iso
core --plan, types--> typescript_artifacts --> src/__isograph/*.ts, which import @isograph/graphql
```

## 3. The interfaces

### Between core and a plugin

```rust
// from crates/common_lang_types/src/plugin.rs
pub struct Plugin {
    /// The key of the plugin in the section `plugins` of the config.
    pub name: PluginName,
    pub library: LibraryName,
    /// Reads the value under the key, and returns the files that the compiler loads and watches. The error has no location, because the value has no positions.
    pub files: fn(&serde_json::Value) -> Result<Vec<PluginPath>, Diagnostic<()>>,
    /// Returns what the plugin declares when it reads these files. The set has the names of the built-in entities, which no provided entity can have.
    pub declarations: fn(&serde_json::Value, &[PluginFile<'_>], &BTreeSet<EntityName>) -> ProvidedDeclarations,
}
pub struct PluginName(pub &'static str);
/// The name under which generated code imports the library of a plugin, such as the name of an npm package.
pub struct LibraryName(pub &'static str);
/// The path of a file, relative to the folder of the config file.
pub struct PluginPath(pub String);
pub struct PluginFile<'a> { pub path: RelativePathToSourceFile, pub contents: &'a str }
/// What a plugin provides, and the errors of its files. Every name is an iso identifier, and a struct or an enum has no type parameters. The plugin reports anything else in `errors`.
pub struct ProvidedDeclarations { pub entities: Vec<ProvidedEntity>, pub fields: Vec<ProvidedField>, pub errors: Vec<Diagnostic<DefinitionLocation>> }
pub struct ProvidedEntity { pub name: EntityName, pub body: ProvidedEntityBody, pub description: Option<DescriptionValue> }
pub enum ProvidedEntityBody { Struct(ProvidedStruct), Enum(Vec<ProvidedVariant>) }
pub struct ProvidedStruct {
    /// The member with `@id`.
    pub id: Option<ProvidedMember>,
    pub other_members: Vec<ProvidedMember>,
}
pub struct ProvidedMember { pub name: ValueKeyName, pub type_: IsoType, pub description: Option<DescriptionValue> }
pub struct ProvidedVariant { pub name: VariantName, pub payload: Option<IsoType>, pub description: Option<DescriptionValue> }
pub struct ProvidedField {
    /// A type parameter is every type, as in `field<T> T.json`.
    pub parent: IsoType,
    pub name: SelectableName,
    /// In the order in which a selection passes the arguments.
    pub parameters: Vec<ProvidedParameter>,
    /// The type after `to`.
    pub target: Option<IsoType>,
    pub function: LibraryFunction,
    /// The generator prints `function(constant)` as the function of the field. `None` for the field of a step, whose constant comes from the plan (see `plugin-steps.md`). Core reports a selection of a field without a constant.
    pub constant: Option<serde_json::Value>,
    pub description: Option<DescriptionValue>,
}
pub struct ProvidedParameter { pub name: VariableName, pub type_: IsoType, pub description: Option<DescriptionValue> }
/// The name of a function that the library exports.
pub struct LibraryFunction(pub &'static str);
// from crates/isograph_graphql_cli/src/main.rs
const GRAPHQL: Plugin = graphql_plugin::plugin(LibraryName("@isograph/graphql"));
fn main() -> ExitCode { isograph_cli::run::<TypeScript>(&[GRAPHQL]) }
// from crates/isograph_cli/src/lib.rs
/// Panics if two plugins have one name, or if one is called `built_ins`.
pub fn run<TProfile: CompilationProfile>(plugins: &'static [Plugin]) -> ExitCode;
```

Core calls `files` when the config changes, and `declarations` when the config or a file of that plugin changes. The files have the order of `files`, and the unsaved text of the editor if there is one.

For example, the plugin declares `field Pet.stats to Option<PetStats>` with this value. `pet` and `option_of_pet_stats` are of the type `IsoType`.

```rust
ProvidedField {
    parent: pet,
    name: "stats".intern().to(),
    parameters: Vec::new(),
    target: option_of_pet_stats.wrap_some(),
    function: LibraryFunction("readOptionalLink"),
    constant: json!({ "field": "stats", "kinds": null }).wrap_some(),
    description: None,
}
```

These types have no place for the value of `@source`. A PR after PR 14 adds it.

### Who provides the function of a field

`@provided` on a `field` has no argument. Core looks for the field in `fields` of the `ProvidedDeclarations` of each plugin that the config names.

- One plugin has it: core uses its function.
- No plugin has it: "No plugin provides the function of `User.foo`.", at the directive.
- Two plugins have it: "The plugins `graphql` and `sql` both provide the function of `User.foo`.", at the directive. If both declare the field, the later declaration is also an error.
- A `field` in a `.iso` file without `@provided` is an error, as today. `@provided` on a `field` in an `iso` call is an error, because the call already gives the function. Both rules are those of #2222 for an `entity`.

### Inside core

```rust
// from crates/isograph_compiler/src/database.rs, in `impl IsographDb<TProfile>`
pub fn new(plugins: &'static [Plugin]) -> Self;
pub fn plugins(&self) -> &'static [Plugin];
// from crates/isograph_compiler/src/selectable_definition.rs
/// `Provided` is the function of a `field` with `@provided`.
pub enum SelectableFunction { Attached, SelectMember, SelectListMember, Provided }
// from crates/isograph_compiler/src/provided_function.rs
#[memo] pub fn provided_function<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<(LibraryName, LibraryFunction, Option<serde_json::Value>)>;
/// The provided fields that the author's literals select.
#[memo] pub fn used_provided_fields<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeSet<SelectableKey>;
// from crates/isograph_compiler/src/provided_texts.rs
pub enum TextProvider { Compiler, Plugin(PluginName) }
/// `built_ins.iso`, and `<name>.iso` for each plugin that the config names. Replaces `built_ins_path`.
#[memo] pub fn provided_texts<TProfile: CompilationProfile>(db: &IsographDb<TProfile>) -> BTreeMap<RelativePathToSourceFile, TextProvider>;
/// `None` if the config does not name the plugin, or if an error of the config or of a file prevents the call.
#[memo] fn declarations_of_plugin<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, plugin: PluginName) -> Option<ProvidedDeclarations>;
/// The text of `built_ins.iso`, or the result of `provided_iso_text`.
fn provided_text<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, provider: TextProvider) -> Option<String>;
// from crates/isograph_compiler/src/provided_iso_text.rs
/// The formatted text of the iso file of `plugin`.
fn provided_iso_text(plugin: PluginName, provided: &ProvidedDeclarations) -> String;
// from crates/isograph_compiler/src/database.rs, the body of the memo `file_contents`
match provided_texts(db).get(path.reference()) {
    Some(provider) => provided_text(db, client, provider.dereference()),
    None => read_file(db, client, path)?.ok().map(str::to_owned),
}
```

- `run` passes the plugins to the daemon through `App::Context` of `freddie_cli`. A memo can read the field `plugins` of the database, which Pico does not track, because it never changes.
- `source_file_paths` also lists the paths of `provided_texts`. The index, the lookups, the checks and the search for references then read a provided declaration like any other declaration in a `.iso` file.

### The generated file

```rust
// from crates/isograph_compiler/src/provided_texts.rs
/// Each file of `provided_texts`, without a plugin that reports an error.
pub fn provided_files<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> BTreeMap<ArtifactPath, String>;
// from crates/isograph_cli/src/effect.rs
/// Replaces `WriteBuiltInsEffect`, which has `file: (ArtifactPath, String)`.
pub struct WriteProvidedFilesEffect { pub folder: ArtifactFolder, pub files: ArtifactFiles, pub version: ProjectVersion }
// from crates/isograph_cli/src/write_artifacts.rs, in `impl ArtifactWriter`. Today it receives one path and its text.
pub(crate) fn write_beside_others(&mut self, folder: ArtifactFolder, files: ArtifactFiles, version: ProjectVersion) -> Result<(), WriteArtifactsError>;
```

- As for `built_ins.iso` today, each compile writes the file if it differs on disk. The daemon compiles after a change of a source file, and after an edit or a deletion in the artifact folder. A saved change of the schema also starts a compile (#2206).
- An error in the author's files does not stop the write, because the text does not depend on them and an error can point to the file. An error in the schema stops it, because the type with the error would disappear from the file until the next save. An error in the value of the plugin in the config stops it too, and the file on disk stays as it was. If the config as a whole is not valid, the compiler writes nothing.
- One write contains all files. The writer stops after another program made the same change three times. A write of one file would reset the count of the others.
- When the config no longer names the plugin, its declarations are gone, and nothing reads the file. The next compile without errors deletes it, because it deletes every file that it did not generate.
- No glob matches a file in a folder `__isograph/sources`, so an old copy after a change of `output_directory` is not read. The file of a plugin called `built_ins` would have the path of `built_ins.iso`, so `run` panics.
- `provided_iso_text` starts the text with a comment for the reader. It adds `@readonly` to each declaration and `@provided` to each field, and orders the declarations by name, with an entity before its fields. The member with `@id` is first in a struct. The other members and the variants keep the order of the plugin.
- `provided_iso_text` formats the text with `format_standalone_declaration` of `isograph_parser`, so the formatter of the editor changes nothing.
- From the GitHub schema come 1,221 structs, 240 of them with an ID and 341 of them for input objects, 308 enums, 45 of them for interfaces, and 5,864 fields, of which 673 have arguments. The largest enum is `Node` with 240 variants. The file has 3.6 MB, or 0.32 MB with gzip. The schema has 1.2 MB. A new line in the schema changes the position in each `@source` below it. A project can leave the file out of Git, because the compiler creates it again.

### `@readonly` and `@source`

```iso
// from crates/isograph_compiler/src/built_ins.iso
struct SourcePosition @readonly { line: Number, column: Number }
```

```rust
// from crates/isograph_compiler/src/directive_set.rs
/// `Deserialize` reads the arguments of the directive.
pub struct SourceDirective<'a> { pub file: &'a str, pub position: Option<SourcePosition> }
/// Both numbers count from 1. A column counts UTF-16 code units.
pub struct SourcePosition { pub line: f64, pub column: f64 }
// from crates/line_index/src/lib.rs, which gets `LineIndex` from crates/isograph_lsp. `FileOffset` moves to crates/common_lang_types.
/// Its lines and columns count from 0. `@source` has these numbers plus 1.
impl LineIndex { pub fn range(&self, span: FileSpan) -> lsp_types::Range; }
```

- `entity`, `struct`, `enum` and `field` accept both directives. A key of a struct and a variant accept `@source`. A parameter, a `fn` and a selection accept neither. The grammar does not change.
- The path is relative to the folder of the config. If only the file is known, the second argument is `Option.None`, as in `@source("schema.graphql", Option.None)`, because a directive has no default values. A line and a column are ordinary numbers, so `line: 0` and `line: 1.5` are not errors. Go to definition opens line 1 for both, because it drops the fraction and takes a number below 1 as the first line.
- Only go to definition reads `@source`. The compiler does not check that the file or the position exists, because the path can name a file that it does not read. With a wrong path or position, the editor opens a missing file or a wrong place.
- `@source` itself does not need `LineIndex` (#2225 to #2227). The plugin does, because the parser of the schema gives offsets, and the plugin cannot depend on `isograph_lsp`, which depends on core.
- Each project gets the name `SourcePosition`, as it gets `Never` today.

### After an edit of the schema

- A new line in the schema changes the numbers in each `@source` below it, and so the texts of these declarations. These run again: the plugin, the parser for each changed declaration, `declarations_in_file`, the checks of the provided text, and the write of the file.
- The result of `declarations_in_file` has only names and literals. It is equal, so the index and its readers do not run.
- For each name that the project uses, the memos that read its declaration run once, such as `entity_definition`, `field_type` and `field_directive_set`. Their results contain no span and no `@source`, so they are equal. The plans, the generated files and the checks of the author's literals do not run.
- `provided_function` is a memo for each field, because the result of `declarations_of_plugin` is for the whole plugin.

### What the generator needs

For `SelectableFunction::Provided`, the TypeScript generator calls `provided_function`, which returns the package, the name of the function and the constant. It does four things that differ from an author's field:

- In a plan, it imports the function by its name from the package and prints the call with the constant, such as `readOptionalLink({ field: 'stats', kinds: null })`. The step is otherwise the step of an author's field.
- In `output_type.ts`, it writes `import type { readLinks as resolver } from '@isograph/graphql';`. The type of the value is `ReturnType<ReturnType<typeof resolver>>`, because the call with the constant returns the function of the field.
- It writes no `param_type.ts` and no overload of `iso` for the field, because no `iso` call contains it.
- It writes files only for `used_provided_fields`.

### The library

The package `@isograph/graphql` exports the functions that [graphql-store.md](graphql-store.md) describes: `readScalar`, `readLink`, `readOptionalLink` and `readLinks` for the fields, and `checkOrFetch` for the step. Each receives its constant and returns the function of the field.

- The constant of `readScalar` is the name of the field in the schema, a string.
- The constant of a link is `{ field, kinds }`. `field` is the name of the field in the schema. `kinds` is `null` for a link to an object type. For a link to an interface or a union, it maps the name of each object type in the schema to the `kind` of its variant, such as `{ Pet: 'SearchResult.Pet', Person: 'SearchResult.Person' }`.
- The constant of `checkOrFetch` is the operation.

### The config and the files

```json
{ "source_files": ["src/**/*.tsx"], "plugins": { "graphql": { "schema": "schema.graphql" } } }
```

```rust
// from crates/isograph_config/src/compilation_options.rs, in `IsographProjectConfig`
/// Each key is the name of a plugin, and the plugin decides what the value can be.
#[serde(default)]
pub plugins: BTreeMap<String, serde_json::Value>,
// from crates/graphql_plugin/src/lib.rs
/// The path is relative to the folder of the config file.
#[derive(Deserialize)] #[serde(deny_unknown_fields)]
struct GraphQLConfig { schema: String }
// from crates/isograph_compiler/src/configured_plugins.rs
/// A plugin that the config names, with the value under its key.
pub struct ConfiguredPlugin { pub plugin: PluginName, pub config: serde_json::Value, pub files: Vec<RelativePathToSourceFile> }
/// A plugin with an error in its value is not in the list. The result has no locations, so an edit of white space in the config does not change it.
#[memo] pub fn configured_plugins<TProfile: CompilationProfile>(db: &IsographDb<TProfile>) -> Vec<ConfiguredPlugin>;
/// The error of the config as a whole or of `source_files`, and then those of the section `plugins`.
#[memo] pub fn config_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>) -> Vec<Diagnostic<Option<FileSpan>>>;
/// An error for each file that a plugin needs and that `client` cannot read.
#[memo] pub fn unreadable_plugin_files<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId) -> Vec<Diagnostic<Option<FileSpan>>>;
// from crates/isograph_cli/src/discover.rs
/// A mistake in the patterns of `source_files` does not affect the files of the plugins. A part that is not valid is `None`.
pub(crate) struct ProjectFiles { pub globs: Option<ProjectGlobs>, pub plugin_files: Option<BTreeSet<RelativePathToSourceFile>> }
```

- A mistake in the section is an error at the whole value under the key, because `serde_json::Value` has no positions.
- A file of a plugin that does not exist, that is outside of the folder of the config or that is in the artifact folder is an error at the same place.
- Each part of the config is valid by itself. A plugin with a mistake in its value provides nothing until the mistake is corrected, so each use of its declarations is an error too. The source files, the output directory and the other plugins do not change. A mistake in `source_files` does not affect the plugins. If the text of the config is not valid, no plugin provides anything.
- The task that reads the disk reads the files of all plugins again after each batch of file events that are not all reads. A file with the same text changes nothing.
- The Babel plugin and the SWC plugin accept the key and do not use it.
- A project cannot use the same plugin twice, for example for two servers.

### What the editor shows

- Go to definition on `Pet` or `name` in a literal opens the declaration in `__isograph/sources/graphql.iso`. Go to definition on the name in that declaration opens the place of its `@source`, for example `type Pet` in the schema.
- Find references, errors and their related locations stay in the iso files. For example, a custom scalar `DateTime` that the author does not declare gives "Entity `DateTime` is not defined." at each declaration in `graphql.iso` that names it. An error in the author's code does not stop the write, so the file is there.
- A mistake in the schema itself, such as a syntax error, is an error of the plugin in the schema.
- Rename of a provided name is refused, because its declaration has `@readonly`. Rename of an author's entity that a provided text names is refused, because the edit would be in a declaration with `@readonly`.
- The plugin receives the unsaved text of the schema. A syntax error then appears while the author types, and a new field can be selected before the schema is saved. For this, the `documentSelector` of the VS Code extension gets `{ scheme: 'file', pattern: '**/*.{graphql,graphqls,gql}' }`.
- With unsaved edits of the schema, the `graphql.iso` in memory is newer than the one on disk, which the editor opens. The first jump uses the lines of the text in memory. If the edit adds or removes a type or a field, the jump lands some lines above or below the declaration, and the second jump can start from another declaration. An edit that only moves lines does not change the lines of `graphql.iso`. After a save, the compiler writes the file, and both agree.

## 4. Pull requests

PRs 1 to 4 are open. PRs 12 to 16 need only PRs 3 and 6, so they can be built at the same time as PRs 7 to 11.

1. `@provided` on an `entity` (#2222), and `@readonly` in every file (#2223).
2. The compiler can read every constant value in the arguments of a directive (#2225).
3. `built_ins.iso` declares `SourcePosition`, and declarations, keys and variants accept `@source` (#2226).
4. Go to definition on the name in a declaration opens the place of its `@source` (#2227). #2164 is closed.
5. `WriteProvidedFilesEffect` replaces `WriteBuiltInsEffect`, still with one file.
6. #2204 changes: `ProvidedDeclarations` has the entities and the fields as Rust values, and `LibraryFunction` has only the name. #2205 (the config), #2206 (the files) and #2207 (the release job) stay as they are.
7. The compiler prints the declarations of each plugin as iso text and reads this text (#2256). `provided_texts` replaces `built_ins_path`. This PR replaces #2162.
8. The compiler writes the file of each plugin. `AGENTS.md` and `pico.md` name it as a file that is written also when the project has errors.
9. Rename refuses a `field` with `@readonly` and a use inside a declaration with `@readonly`. This PR replaces #2163.
10. A `field` accepts `@provided`, with `provided_function` and its errors. The TypeScript generator prints the function.
11. The generator writes only the provided fields that the project uses.
12. `LineIndex` moves to the crate `line_index`, and `FileOffset` moves to `common_lang_types` (#2234). Only the PR that adds the value of `@source` needs this.
13. The crate `graphql_plugin` provides the structs, the fields of the query type on `Root` and the fields without arguments, with their functions.
14. The crate provides enums, unions, fields with arguments and input objects, and interfaces (#2252), in one PR each.
15. The package `@isograph/graphql` has the store, `checkOrFetch` and the functions of the fields (#2332).
16. `demos/pets` has its schema and a local GraphQL server, which answers every query of the schema.
17. `demos/pets` has its pages. CI compiles them with the binary `isograph-graphql`, compares the generated files with the checked-in ones, and checks the types. The pages run when the pull requests of `graphql-store.md` are built. The GraphQL example in `mental-model.md` gets the types of its fields. The sentences there that a provided entity or field is not a declaration change in PRs 7 and 10.
18. The VS Code extension sends the unsaved text of a schema.

## Open questions

The PRs build the recommendation.

1. Does a project have to declare a custom scalar that it does not use? The declarations of the GitHub schema name 12 custom scalars, in about 1,200 places. Only mutations use one of them.
   - Yes. Core has no special case, and each type in `types.ts` is defined. This is the recommendation.
   - No. Core reports only the errors of the provided declarations that the project uses. `types.ts` then needs the same filter, and a mistake of the plugin stays hidden.

## What was tested

- The compiler of `i2` compiled the example of section 1 and a second project with lists that can be null, a nested list, a union and a type with an `id` but without `Node`. The provided fields were written as the author's fields, with the functions of the section "The library". `tsc` accepted an exact assertion of each type, with and without a selection set.
- The crate of #2235 to #2238 and #2252 gave the numbers for GitHub. The formatter changed nothing in the file.
- The crate read eight public schemas, of GitLab, WordPress, The Graph and five Hasura servers, without an error. Every field, argument, member, enum value and variant is in the text, except the arguments of a member `id`.
- A local merge of these PRs with the PRs of the plugin interface, `@source` and `@isograph/graphql` compiled the pets demo, GitHub and the eight schemas without an error, with the plugin in the config and a declaration of each custom scalar. `tsc` accepted the generated types.
- With the same merge, an interface and a union with the same types and the same selection gave the same type, except for the name in `kind`. `tsc` accepted exact assertions of the types, also for an interface in a list, for one that can be null, and for one without variants. It accepted a page that selects two variants of GitHub's `Node`. The compiler rejected a variant that does not exist.
- A page of the Presidents demo selected the fields `_service`, `_` and `_meta`, and `tsc` accepted it.
- Not tested: a page that runs, and the time that the plugin and the checks need for the GitHub schema.

## Requests

[graphql-store.md](graphql-store.md) has the design of the requests, the store and what a page shows, and nothing of it is built.
