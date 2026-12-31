# The plugin API

This page describes each function that a plugin implements and each type that it receives or returns. [Writing a plugin](./writing-a-plugin.md) is the introduction. It builds a compiler with a small plugin, and most examples on this page are from that plugin.

The API is the module [`plugin.rs`](https://github.com/isographlabs/isograph/blob/i2/crates/isograph_compiler/src/plugin.rs) of the crate `isograph_compiler`. It has no stable version. After an update of the repository, `cargo build` shows what changed.

## Crates

A plugin is a crate in the workspace of the compiler. It imports from these crates:

- `isograph_compiler` has the trait `Plugin`, the types of its values, the plans and the functions that read the project.
- `common_lang_types` has the names, such as `EntityName`, and `Diagnostic`, `DiagnosticResult`, `Location`, `TextSource`, `FileSpan`, `DefinitionLocation` and `RelativePathToSourceFile`.
- `iso_types` has `EntityType`, `option_type` and `unit_type`, and the names of the built-in types.
- `typescript_artifacts` has `TypeScriptArtifact`, the content of a generated file.
- `isograph_extract_typescript` has `TypeScriptHostLanguage`.
- `intern` has the traits `Intern` and `Lookup`, which convert between a name and its text.
- `prelude` has the trait `Postfix`, with `wrap_ok()`, `wrap_some()`, `wrap_vec()`, `wrap_err()` and `to()`, and the trait `ErrClone`. `clone_err()?` takes the value out of a reference to a `Result`.
- `span` has `Span`, a range of bytes.
- `pico_macros` has `#[memo]`. A crate that uses it also needs the dependencies `pico` and `tracing`.
- `serde` has `Deserialize`, for the config.
- `iso_value_check` and `isograph_parser` have the numbers and booleans of [`ArgumentValue`](#argumentvalue).

## The program

```rust
pub fn run<TProfile: CompilationProfile>(plugins: Plugins<TProfile>) -> ExitCode
```

`isograph_cli::run` is the whole compiler: the commands, the daemon and the language server. Its argument is the list of the plugins that the program contains:

```rust
pub type Plugins<TProfile> = &'static [&'static dyn AnyPlugin<TProfile>];
```

Every type with the trait `Plugin` also has the trait `AnyPlugin`, so the list can be `&[&GraphQLPlugin, &FlagsPlugin]`. You do not implement `AnyPlugin` yourself.

`CompilationProfile` selects the host language, which is the language of the app and of the generated files. TypeScript is the only one:

```rust
pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
```

Each function of a plugin has a type parameter `TProfile: CompilationProfile<HostLanguage = THostLanguage>`. A plugin only passes it on.

The order of the list has two effects. If two plugins define the same name, the first one is used until the conflict is fixed. If two plugins add a step at the same place, the step of the first one runs first. The order of the keys in the config has no effect on either.

## When the compiler calls a plugin

The compiler reads the config first. For each key in the section `plugins`, it makes the `Config` of the plugin and calls `files`. If this fails, the compiler reports an error at the value of the plugin and calls no other function of the plugin.

After that, the compiler asks a plugin when it needs an answer:

- To find out what a name in a literal is, it calls `entity` or `field` with this name. It asks every plugin that is on, also about names that the project or the compiler defines, such as `String`.
- To check the project, it calls `entity_names`, and `field_names` for each type of the project and for `FieldOwner::EveryType`. It calls `entity` and `field` for each name in these lists, and `errors` for each file of the plugin.
- To complete a name in the editor, it uses the same lists.
- To write the generated files, which it does only in a project without errors, it calls `additions` for each plan of a `fn`. The hover over a top-level `fn` calls it for the plans of this `fn`.
- For "Go to Definition", it calls `entity_location` or `field_location`.

There is no fixed order between these calls, and the plugin has no state between them. The functions have no `self`.

### When a function runs again

The compiler is built on [Pico](../design-docs/pico.md). It keeps the results of `entity`, `entity_names`, `field`, `field_names` and `additions`, one for each combination of the plugin, the client and the other arguments. A function runs again only if the value of the plugin in the config, the list of its files or something that the function read from the database has changed.

If the new result equals the old one, nothing that depends on it runs again. The files are compared separately from the rest. If a function returns the same field with a new text for a file with the same name, the compiler writes this file, and does not check the selections of the field again. That is why `Field` and `Entity` contain neither the text of a file nor a location.

`errors`, `entity_location` and `field_location` have no stored result of their own. Put expensive work in a memo.

A `ClientId` stands for the files on disk or for one editor with its unsaved texts. Pass it on to each function that reads the project.

### What a function can read

A function reads the project through the database: the text of its files with [`file_contents`](#functions-that-read-the-project), and other facts with functions such as `entity_names`. It must not open a file, read a clock or read an environment variable, because the compiler does not notice when these change.

A function must not ask for something that depends on its own answer. Pico panics on such a cycle.

- `files` receives only the config.
- `entity` and `entity_names` can read the text of files. They must not look up an entity or a field.
- `field` and `field_names` can read the text of files, `entity_names`, `entity_body` and `named_type_parameters`. They must not look up a field.
- `errors`, `additions`, `entity_location` and `field_location` can look up entities and fields. `errors` must not read the errors of the project, for example with `compiler_errors_in_file`.

These rules include the functions that your function calls.

### Panics

A panic in a plugin ends the daemon. The command that is running prints `the lsp connection closed` or that the daemon exited, and `isograph logs` prints the message of the panic. The next command starts a new daemon, which panics again if nothing changed. Return an error for everything that the author of the app can cause.

## The trait `Plugin`

```rust
pub trait Plugin<THostLanguage: HostLanguage>: Debug + Sync {
    const NAME: &'static str;

    type Config: DeserializeOwned;

    fn files(config: &Self::Config) -> DiagnosticResult<Vec<PathBuf>>;

    fn entity<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, THostLanguage>>>;

    fn entity_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
    ) -> DiagnosticResult<Vec<EntityName>>;

    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, THostLanguage>>>;

    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>>;

    fn entity_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        entity: EntityName,
    ) -> Option<DefinitionLocation>;

    fn field_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation>;

    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>>;

    fn additions<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, THostLanguage>>;
}
```

Only `NAME` and `Config` are required. Each function has a default that returns nothing: an empty list, `None` or `Ok(None)`.

A plugin for TypeScript implements `Plugin<TypeScriptHostLanguage>`. The type itself is usually an empty struct with `#[derive(Debug)]`.

### `NAME`

The key of the plugin in the section `plugins` of the config, and the name of its folder in `__isograph/plugins`. A plugin without a key in the config is off, and defines nothing. A key that no plugin of the program has is an error:

```text
This compiler has no plugin `flags`.
```

Two plugins in one program need two names. If they have the same one, the compiler never calls the second one.

### `Config`

The type of the value under this key. `serde` makes it from the JSON value.

```rust
#[derive(Deserialize)]
pub struct FlagsConfig {
    environment: String,
    file: PathBuf,
}
```

A value that does not fit is an error at this value in the config, for example:

```text
The config of the plugin `flags` is not valid: missing field `file`
The config of the plugin `flags` is not valid: invalid type: integer `1`, expected a string
The config of the plugin `flags` is not valid: unknown key `fil`.
```

An unknown key is an error also if the type does not have `#[serde(deny_unknown_fields)]`. The compiler does not find such a key in a type with `#[serde(flatten)]`, in an untagged enum and in an internally tagged enum.

A plugin without options can use an empty struct. The value in the config is then `{}`.

### `files`

The files that the plugin reads, such as a schema. The compiler reads them, watches them and compiles again after a change. A relative path starts at the folder of the config. A file can be outside that folder.

```rust
fn files(config: &FlagsConfig) -> DiagnosticResult<Vec<PathBuf>> {
    config.file.clone().wrap_vec().wrap_ok()
}
```

These problems are errors at the value of the plugin in the config:

- The function returns an error. Its location is not used.
- A file does not exist: ``The plugin `flags` needs the file `flags.json`, which does not exist.``
- The compiler cannot read a file: ``The plugin `flags` cannot read `src`. The file could not be read: Is a directory (os error 21)``

In the last two cases, the compiler still calls the other functions, and `file_contents` returns `None` for the file. Return as much as possible in this case and no second error about the file.

The list depends only on the config, so a plugin cannot read a file whose path is in another file. The files must not be in `__isograph`, because the compiler deletes what it did not generate there.

### `entity`

The type `name`, and the generated files that it needs. The function returns `Ok(None)` for a name that is not one of the plugin.

```rust
fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &FlagsConfig,
    name: EntityName,
) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
    if name.lookup() != "Flags" {
        return None.wrap_ok();
    }
    let path = plugin_file(db, config.file.as_path());
    let members = flags(db, client, path)
        .clone_err()?
        .keys()
        .map(|name| (name.as_str().intern().to(), entity_type(BOOLEAN)))
        .collect();
    WithFiles {
        value: Entity::Struct(Struct { id: None, members }),
        files: Vec::new(),
    }
    .wrap_some()
    .wrap_ok()
}
```

[`Entity`](#entity-1) describes the three kinds of types. [Errors](#errors) describes what happens with an `Err`.

The files of a type are always written, also if no literal uses the type.

### `entity_names`

Every name for which `entity` returns a type. `types.ts` contains the types in this list, completion offers them, and the compiler checks them.

The list can also have a name for which `entity` returns an error. The compiler then reports this error also if no literal uses the name, and completion does not offer the name.

The compiler does not compare the list with `entity`. If the two do not agree, this happens:

- `entity` returns a type that is not in the list. Literals can use the type. It is not in `types.ts` and not in completion, its files are not written, and the compiler reports no error in it.
- The list has a name for which `entity` returns `Ok(None)`. `isograph compile` fails with ``Entity `Nothing` is not defined.``

### `field`

The field `name` on `owner`, and the generated files that it needs. The function returns `Ok(None)` for a name that is not one of the plugin.

```rust
match (entity.lookup(), name.lookup()) {
    ("Root", "environment") => environment_field(config).wrap_some(),
    ("Root", "flags") => flags_field(db, client, config)?.wrap_some(),
    _ => None,
}
.wrap_ok()
```

[`FieldOwner`](#fieldowner) is the type that the field is on, or `EveryType` for a field that every type has. For a selection on a `Pet`, the compiler asks with `Entity(Pet)` and with `EveryType`. The owner can be any type, also one of the project or of another plugin. The plugin cannot ask whether the field is defined already.

A struct of the plugin has its members already. `field` must not return them again.

The files of a field are written if a literal selects the field.

### `field_names`

Every name for which `field` returns a field on `owner`. The compiler finds conflicts and wrong types only in the fields with these names, and completion offers only them. It does not compare the list with `field`. A field that is not in the list can be selected.

The list can also have a name for which `field` returns an error. The compiler then reports this error also if no literal selects the field.

The compiler asks for the list only on a type that a literal defines or that is in the `entity_names` of a plugin. A field on a type that is not defined is never found, and is no error.

### `entity_location`

The place that the editor opens for "Go to Definition" on the type, and shows among its references. `None` means that there is no such place, and is the default. The compiler asks only for a type that `entity` returns.

```rust
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: FileSpan,
}
```

`path` is a file that the compiler reads, usually one of `files`. `span` is a range of bytes in the text that `file_contents` returns for it. It is the range of the name in the definition.

The location is not a part of `Entity`, because each edit above the definition changes it. The compiler would then check everything that uses the type again.

### `field_location`

The same for a field that `field` returns, and for a member of a struct that `entity` returns.

```rust
fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &TestConfig,
    owner: FieldOwner,
    name: SelectableName,
) -> Option<DefinitionLocation> {
    (owner == FieldOwner::Entity("Root".intern().to())
        && matches!(name.lookup(), "silly" | "sillyPet"))
    .to_option()?;
    let path = plugin_file(db, config.file.as_path());
    let text = file_contents(db, client, path).as_ref()?;
    DefinitionLocation {
        path,
        span: FileSpan(Span::from_usize(0, text.len())),
    }
    .wrap_some()
}
```

This example is from the plugin of the tests. Its field is the text of a file, so the location is the whole text.

### `errors`

The errors in `path`, which is one of `files`. Use this function for an error that belongs to a file and to no type or field, such as a syntax error between two definitions of a schema.

```rust
file_contents(db, client, path)
    .iter()
    .flat_map(|text| text.match_indices('!'))
    .map(|(start, mark)| {
        let span = FileSpan(Span::from_usize(start, start + mark.len()));
        Diagnostic::new("Unexpected `!`.", span)
    })
    .collect()
```

The spans are ranges of bytes in the text that `file_contents` returns for `path`. A file without a text must have no errors. If the function returns one for it, the command fails with `flags.json is checked but has no text`.

The compiler calls the function only when it collects errors. An error here does not stop a selection from being resolved.

### `additions`

The steps that the plugin adds to the plan of a `fn` and to the plans below it, and the generated files that these steps need. [Plans](#plans) describes how a plugin reads the plans and where a step can go.

The compiler calls the function once for each distinct plan `root`. Two `fn`s with equal plans share one call. A top-level `fn` and a nested `fn` each have a plan of their own, and the compiler calls the function for both.

The files are always written, also if the list of steps is empty.

If the function returns an error, no generated file is written. `isograph compile` prints the message and exits with 2. `isograph errors` and the editor do not show it, and its location is not used.

## Errors

```rust
pub type DiagnosticResult<T> = Result<T, Diagnostic>;

pub struct Diagnostic<L = Option<Location>> {
    pub message: StringKey,
    pub location: L,
    pub code_actions: Vec<QuickFix>,
    pub related_information: Vec<RelatedInformation>,
}

impl<L> Diagnostic<L> {
    pub fn new(message: impl Intern, location: L) -> Self;
}
```

`Diagnostic::new("…", None)` is an error without a location. An error with a location points into a file:

```rust
let source = TextSource {
    relative_path_to_source_file: path,
    span: None,
};
let whole_file = Location::new(source, Span::from_usize(0, text.len()));
Diagnostic::new(error.to_string(), whole_file.wrap_some())
```

The span is a range of bytes in the text that `file_contents` returns for `path`. `code_actions` and `related_information` are for errors in literals, and are empty here.

An error of `entity_names` or `field_names`, and an error of `entity` or `field` for a name in these lists, is reported once:

- With a location, it is reported there.
- Without one, it is reported at the value of the plugin in the config.
- A literal that uses the name has no error of its own.
- Several errors with the same message and the same place are reported as one. So a memo can return its error to all functions that need the memo.

An error of `entity` or `field` for a name that is not in the list is the way to say why a name is missing. Each use of the name shows the message in place of `is not defined`, and the location of the error is not used. The same holds for each error of `field` on a type that is in no list of types, because the compiler does not ask for its `field_names`. If the list itself failed with the same error, the use shows no error of its own. The plugin `graphql` uses this for a field of the schema that it does not support.

While the project has an error, the compiler writes no generated files.

### Conflicts and wrong types

The compiler checks the types and fields in the lists, and reports these errors at the value of the plugin in the config:

- Two plugins define a name. The error is at the plugin that is later in the config.

  ```text
  Field `Root.environment` is defined more than once, by the plugin `flags` and by the plugin `probe`.
  Entity `Flags` is defined more than once, by the plugin `flags` and by the plugin `probe`.
  ```

- Two names of fields on one type differ only in case.

  ```text
  The names of these fields differ only in case: `Root.Environment` by the plugin `probe`, `Root.environment` by the plugin `flags`.
  ```

- A field on every type has the name of a field on one type.

  ```text
  These fields have the same name, and a record can match more than one of them: `Flags.newCheckout` by the plugin `flags`, `T.newCheckout` by the plugin `probe`.
  ```

- A type in a field or in a type is not defined or has the wrong number of arguments, or a type parameter is declared twice.

  ```text
  The plugin `probe` gives the field `Root.probe` the target `Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the field `Root.probe` the target `Array`. Wrong number of type arguments: `Array` takes 1, and this type passes 0.
  The plugin `probe` gives the field `Root.probe` the parameter `a: Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the field `T.probe` the type parameter `T`. The type parameter `T` is declared more than once.
  The plugin `probe` gives the entity `One` the key `id: Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the entity `One` the variant `Some(Nope)`. Entity `Nope` is not defined.
  ```

If a plugin and a literal define a name, the definition of the plugin is used and the error is at the literal: ``Field `Root.banner` is defined more than once. The earlier definition is in the plugin `probe`.`` If a plugin defines a built-in type such as `String`, this error is in the generated file `built_ins.iso`.

## Names and types

### Names

Each kind of name has a Rust type of its own: `EntityName`, `SelectableName` for a field, `VariableName` for a parameter, `ValueKeyName` for a member of a struct, `VariantName` and `TypeParameterName`. `DescriptionValue` and `StringLiteralValue` are texts of the same form.

```rust
let name: EntityName = "Flags".intern().to();
let text: &'static str = name.lookup();
```

They are small copyable keys of a table of texts, so a comparison is cheap.

The compiler does not check that a name of a plugin is one that iso accepts. A name that is not an identifier, such as the member `dark-mode`, makes `isograph compile` fail with `` `dark-mode` is not an identifier name. `` A field with such a name cannot be selected.

### `IsoType`

```rust
pub enum IsoType {
    Entity(EntityType),
    Parameter(TypeParameterName),
}

impl EntityType {
    pub fn new(name: EntityName, arguments: Vec<IsoType>) -> Self;
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

`Entity` is a type such as `Flags` or `Option<Pet>`. `Parameter` is a type parameter such as `T`. `EntityType::new` does not check the number of arguments. The compiler does that later and reports an error at the config.

`isograph_compiler` exports `root_type()` and `string_type()`, and `iso_types` also has `unit_type()` and `option_type(value)`. `isograph_compiler` also exports the names of built-in types. `STRING`, `NUMBER` and `BOOLEAN` are texts, and `*ARRAY` is an `EntityName`:

```rust
let boolean = IsoType::Entity(EntityType::new(BOOLEAN.intern().to(), Vec::new()));
let list = IsoType::Entity(EntityType::new(*ARRAY, boolean.wrap_vec()));
```

### `Entity`

```rust
pub enum Entity {
    Opaque(PluginExport),
    Struct(Struct),
    Enum(BTreeMap<VariantName, Option<IsoType>>),
}
```

- `Opaque` is a type whose TypeScript type is an export of a file of the plugin. It corresponds to an [`entity` literal](../fields.md#types-that-typescript-defines).
- `Struct` is a struct with members. The compiler generates its TypeScript type.
- `Enum` has the type of the payload for each variant. `None` is a variant without a payload.

The plugin of the tests has one of each. This is its opaque type `Voice`:

```rust
let file = PluginFile::named("voice", TypeScriptArtifact(VOICE.to_owned()));
(Entity::Opaque(file.export("Voice")), file.wrap_vec())
```

```ts title="src/__isograph/plugins/test/voice.ts"
export type Voice = (text: string) => string;

export const voice: Voice = (text) => `${text.toUpperCase()}!`;
```

The file is made with [`named`](#pluginfile), so the app can import the value `voice` from it.

A type of a plugin has no type parameters and no description, and it cannot be a wrapper such as `struct PetId(String)`.

### `Struct`

```rust
pub struct Struct {
    pub id: Option<(ValueKeyName, IsoType)>,
    pub members: BTreeMap<ValueKeyName, IsoType>,
}
```

`id` is the member with [`@id`](../fields.md#what-the-function-receives), and `members` are the others. With an `id`, the function of each field on the type receives the ID as `self`. Without one, it receives the whole record.

Each member is also a field that a selection can read. The value of the struct is an object with these members. Whoever constructs the record, such as a field with this type as its target, has to provide all of them. If a value can be missing or arrives later, define a field and not a member.

### `Field`

```rust
pub struct Field {
    pub description: Option<DescriptionValue>,
    pub parent: IsoType,
    pub type_parameters: Vec<TypeParameterName>,
    pub parameters: Vec<FieldParameter>,
    pub target: Option<IsoType>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub function: PluginExport,
}
```

- `description` is Markdown. The editor shows it on hover.
- `parent` is the type before the dot. It belongs to the owner that `field` was asked about: a type of that entity, or a type parameter for `EveryType`. `field Option<Pet>.foo` has the parent `Option<Pet>`, and a field on every type has a parent such as `IsoType::Parameter("T".intern().to())`.
- `type_parameters` are those after the name, such as `U` in `field<T> T.get<U>(key: U)`. The ones of the parent are not in this list.
- `parameters` are in the order in which a selection passes the arguments.
- `target` is the type after `to`. `None` is a field without `to`, whose value is what the function returns.
- `directive_set` says whether the function also returns a cleanup.
- `function` is [the function that constructs the value](#the-function-of-a-field).

The type of a field without `to` is the return type of its function. TypeScript infers it, and the plugin does not write it down.

### `FieldParameter`

```rust
pub struct FieldParameter {
    pub name: VariableName,
    pub type_: IsoType,
    pub source: ParameterSource,
}

pub enum ParameterSource {
    Caller,
    Global,
}
```

`Caller` is a parameter that each selection passes. `Global` is a parameter with [`@global`](../parameters.md#globals), which the app passes once in the first argument of a top-level `fn`. The field `SillyPet.shout(voice: Voice @global)` of the plugin of the tests has this one:

```rust
let voice = FieldParameter {
    name: "voice".intern().to(),
    type_: entity_type("Voice"),
    source: ParameterSource::Global,
};
```

If two fields or steps in one `fn` need a global with one name, they need the same type.

### `SelectableDeclarationDirectiveSet`

```rust
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}
```

`Disposable(DisposableDirectiveSet::default())` is [`@disposable`](../fields.md#fields-with-a-cleanup). The function returns a pair of the value and a cleanup. `None(EmptyDirectiveSet {})` is a function that returns only the value. A [step](#pluginstep) has the same choice.

### `FieldOwner`

```rust
pub enum FieldOwner {
    Entity(EntityName),
    EveryType,
}
```

The owner has no type arguments. For a field on `Option<Pet>` the owner is `Entity(Option)`, and the `parent` of the returned field has the arguments.

## Generated files

### `WithFiles`

```rust
pub struct WithFiles<T, THostLanguage: HostLanguage> {
    pub value: T,
    pub files: Vec<PluginFile<THostLanguage>>,
}
```

A value of the plugin with the files that it needs. The list has the file that the value points to, and every other file of the plugin that this file imports. The compiler does not check that it is complete. If the file of a field is missing, `isograph compile` succeeds, and `tsc` reports that it cannot find the module.

### `PluginFile`

```rust
impl<THostLanguage: HostLanguage> PluginFile<THostLanguage> {
    pub fn named(name: &str, content: THostLanguage::Artifact) -> Self;
    pub fn hashed(prefix: &str, content: THostLanguage::Artifact) -> Self;
    pub fn export(&self, name: &str) -> PluginExport;
    pub fn name(&self) -> PluginFileName;
    pub fn content(&self) -> &THostLanguage::Artifact;
}
```

The path of a file is `__isograph/plugins/<plugin>/<name>.ts`. A `/` in the name is a folder.

- `named("values", text)` is `plugins/flags/values.ts`. Use it for a file that the app or another file of the plugin imports, because its path stays the same when its content changes.
- `hashed("requests/Pet", text)` is `plugins/graphql/requests/Pet_3af769be02488550.ts`. The suffix is the first 16 digits of the SHA-256 hash of the content. Use it for a file that only a field, an opaque type or a step points to. The compiler writes the new path into each import when the content changes. Two different contents get two paths, so several functions can return files with one prefix.

Several functions of a plugin can return the same file, and the compiler writes it once. These rules hold for the names:

- Two files of a plugin with the same name must have the same content. If they differ, the compiler panics with ``The plugin `probe` returned two files `same` with different contents.``
- Two names must differ in more than case, because some file systems do not distinguish them. The compiler does not check this.
- An empty segment of a path, `.` and `..` make `isograph compile` fail: ``The artifact path `plugins/probe/../x.ts` has an empty, `.` or `..` segment.``

The extension is always `.ts`. The file cannot contain JSX.

An import of another file of the plugin is relative to the file: `./values` in the same folder, `../values` from a folder below. An import has no extension. `../../types` from a file directly in the folder of the plugin is the generated `types.ts`. A file can import packages of the app, such as `@isograph/runtime`.

### `PluginExport`

```rust
pub struct PluginExport { /* private */ }

impl PluginExport {
    pub fn file(self) -> PluginFileName;
    pub fn name(self) -> ExportName;
}
```

`file.export("environment")` is the only way to make one. It points to an export of this file, and the plugin has to return the file as well. The compiler does not read the text of the file, so a wrong name is an error of `tsc`.

The name has to be an identifier, and for a step it must not be a reserved word such as `delete` or `default`. Otherwise `isograph compile` fails.

### `TypeScriptArtifact`

```rust
pub struct TypeScriptArtifact(pub String);
```

The text of a file. The compiler writes it unchanged and does not format it.

To put a text or another value into the code, convert it to JSON, which is also valid TypeScript. `serde_json::Value::from(text)` writes the quotes and escapes what has to be escaped.

### When files are written and deleted

- The files of a type in `entity_names` are always written.
- The files of a field are written if a literal selects the field.
- The files of `additions` are written for each plan of a `fn`.

The compiler writes nothing while the project has an error. It deletes every file in `__isograph` that is not in the result of the last compilation, so an old file with a hash disappears.

## The TypeScript functions

### The function of a field

The function of a field receives one object:

- `self` is the ID of the record if its type has a member with `@id`, and otherwise the record. On `Root` it is `null`.
- `parameters` has the value of each parameter under its name, also those of the globals.
- `data` is always `null`, because a field of a plugin has no selection set.

It returns what the function of a field in a literal returns:

- Without `to`, it returns the value.
- With `to`, it returns a constructed field, such as [`applyDirectly(record)`](../fields.md#fields-with-to).
- With `Disposable`, it returns a pair of one of these and a cleanup.

This is the file of the disposable field `log(text: String)` of the plugin of the tests. It is a field on every type, so the type of `self` is not known:

```ts title="src/__isograph/plugins/test/functions/log_6a13bf395934c728.ts"
type Input = {
  readonly self: { readonly id?: unknown } | null;
  readonly parameters: { readonly text: string };
};

export const log = ({ self, parameters: { text } }: Input) => {
  const subject = self?.id == null ? text : `${text} ${self.id}`;
  console.log(`created ${subject}`);
  return [text, () => console.log(`destroyed ${subject}`)] as const;
};
```

The plugin writes the type of the input itself. TypeScript reports these mistakes in a generated file:

- The file does not have the export.
- The function of a `Disposable` field returns no pair.
- The function of a field with a target returns no constructed field.

TypeScript does not report a function that expects another input than the one it receives, or a record that does not have the type of the target.

A field with type parameters has a generic function, such as `<U>({ parameters: { toy } }: Input<U>) => toy` for `SillyPet.bring<U>(toy: U)`.

### The function of a step

The function of an added step receives the same object with two differences. `self` is always the record of the plan and never its ID, and `parameters` has the arguments and the globals of the step.

Without `Disposable`, the compiler ignores what the function returns. With it, the function returns a pair of any value and a cleanup.

### Cleanups

The cleanup of a field or a step in the plan of a `fn` runs when the caller of the `fn` runs the cleanup that it received. The cleanups run in the opposite order of the steps. For a step in a plan below it, the field that leads to the record decides when the record is cleaned up. This happens at the latest with the cleanup of the `fn`.

For a nested `fn`, each call has a cleanup of its own. If the caller has not run it, it runs with the cleanup of the enclosing `fn`.

If a function throws while a `fn` runs, the caller receives no cleanup. The cleanups of the steps before it do not run.

## Plans

A [plan](../how-isograph-works/generated-artifacts.md#record-plans) is the list of steps that a `fn` runs on one record. A step that leads to records, such as the one of a field with `to`, has a plan of its own for these records. A plugin can read all of them and add steps.

### `LoadablePlanKey`

```rust
pub struct LoadablePlanKey {
    pub selection: RecordPlanKey,
    // private
}

impl LoadablePlanKey {
    pub fn captured_values(&self) -> &[CapturedValue];
}
```

The key of one plan. `additions` receives the key of the plan of a `fn` as `root`. The key does not contain the `fn`, because `fn`s with equal plans share it. `captured_values` is only for a nested `fn`. These are the values that [the enclosing selection set has already](../loadable-fields.md#fields-that-the-page-already-has), so the plan has no steps for them.

A plugin finds the top-level `fn`s that have the plan `root` with a comparison:

```rust
let texts = loadable_literals(db, client)
    .iter()
    .copied()
    .filter(|text| loadable_record_plan_key(db, client, *text).as_ref() == Ok(root))
    .collect::<Vec<LoadableText>>();
```

`loadable_literals` returns the text of each top-level `fn`, such as `fn() => banner`, and `loadable_record_plan_key` returns the key of its plan. The list is empty if only nested `fn`s have the plan. A function that does this runs again when a top-level `fn` is added, removed or gets another plan.

### `reached_plans`

```rust
#[memo]
pub fn reached_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<Vec<ReachedPlan>>

pub struct ReachedPlan {
    pub key: LoadablePlanKey,
    pub nested: Vec<Option<PlanIndex>>,
}

impl ReachedPlan {
    pub fn steps<'db, TProfile: CompilationProfile>(
        &self,
        db: &'db IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<impl Iterator<Item = (&'db PlanStep, Option<PlanIndex>)>>;
}

pub struct PlanIndex(pub usize);
pub struct StepIndex(pub usize);
```

`reached_plans` returns the plan `root` and every plan below it. Because of `#[memo]`, the caller receives a reference to the stored result. `PlanIndex` is a position in this list, and the plan of the `fn` has the index 0. `StepIndex` is the position of a step in its plan.

`steps` returns the steps of one plan in the order in which they run. The second item is the plan of the records of the step, if the step has one. To walk down, continue with this index. A plan can lead back to itself, for example for a component that contains itself, so remember the plans that you have visited or walk over the list instead.

This loop from [Writing a plugin](./writing-a-plugin.md#step-4-an-added-step) finds each step of `Root.flags` in all plans of a `fn`:

```rust
let plans = reached_plans(db, client, root.clone()).clone_err()?;
for (plan, reached) in plans.iter().enumerate() {
    for (index, (step, _)) in reached.steps(db, client)?.enumerate() {
        if matches!(step, PlanStep::Field(step) if step.field == flags) {
            additions.push(Addition {
                plan: PlanIndex(plan),
                index: StepIndex(index + 1),
                step: log_read_step(config, file.reference()),
            });
        }
    }
}
```

The list has no steps of any plugin, not even of the one that asks. So the order of the plugins has no effect on what each of them reads.

If two equal steps in different plans lead to records, their records share one entry in the list. A step that is added to this entry runs for the records of both.

### `PlanStep`

```rust
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    SelectionSet(PlanSelectionSet),
    Loadable(LoadableStep),
}

impl PlanStep {
    pub fn record_plan_key(&self) -> Option<&RecordPlanKey>;
    pub fn value_count(&self) -> usize;
}
```

- `Field` constructs a field or reads a member of a struct.
- `Variant` is `when` in a selection set or an arm of a `match`. Its record is the payload of the variant.
- `SelectionSet` makes the object of a selection set that no field has in front of it, as in `fn() => { age }`.
- `Loadable` is a nested `fn`.

`record_plan_key` is the plan of the records of the step. Use the index of `steps` instead when you add steps. `value_count` is the number of values that the step adds to the values of its plan. It is 1, or for a field with `to` and a variant, the number of different selection sets that read the records.

### `ExecutionPlanStep`

```rust
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub self_key: Option<SelectableName>,
    pub arguments: Vec<ArgumentValue<LocalOrGlobal>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

pub enum ExecutionPlanStepTarget {
    Opaque,
    To(RecordPlanKey),
}
```

- `field` is the field that the step constructs.
- `self_key` is the member with `@id` whose value the function receives as `self`. It is `None` if the function receives the record.
- `arguments` has one value for each parameter that is not a global, in the order of the parameters. [`received_values`](#functions-that-read-the-project) returns the values together with their names and the globals.
- `directive_set` is the one of the field.
- `data` is the selection set of the field itself, with the position of each value.
- `target` is the plan of the records for a field with `to`, and `Opaque` for a field without it.

### `SelectableKey`

```rust
pub struct SelectableKey {
    pub selectable: SelectableName,
    // private
}

impl SelectableKey {
    pub fn bare(entity: EntityName, selectable: SelectableName) -> Self;
    pub fn entity(self) -> FieldOwner;
    pub fn parent(self) -> &'static ParentKey;
}
```

A field with its parent. `SelectableKey::bare("Root".intern().to(), "flags".intern().to())` is the field `flags` on `Root`. `bare` is for a parent without type arguments. For a field on a type such as `Option<Pet>`, compare `entity()` and `selectable`.

### `VariantStep`

```rust
pub struct VariantStep {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: RecordPlanKey,
}
```

`when Some` on an `Option` has the entity `Option` and the variant `Some`. The steps of `nested` run only if the record is this variant.

### `LoadableStep`

```rust
pub struct LoadableStep {
    pub selection: RecordPlanKey,
    pub captured_variables: Vec<PlanVariable>,
    // private
}

impl LoadableStep {
    pub fn captured_values(&self) -> &[(CapturedValue, ValueIndex)];
    pub fn plan_key(&self) -> LoadablePlanKey;
}
```

A nested `fn`. The value of the step is the function that the component receives. The plan of the nested `fn` is not in the `reached_plans` of the enclosing `fn`, because it runs later and with a cleanup of its own. The compiler calls `additions` for it separately, and `root` is then `plan_key()`.

To read the plan of a nested `fn` while you handle the enclosing one, call `reached_plans(db, client, step.plan_key())`. You cannot add steps to it from there. An `Addition` always refers to the plans of `root`.

`captured_variables` are the variables of the enclosing `fn` that the nested one uses.

### `NestedPlan`

```rust
#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: LoadablePlanKey,
) -> DiagnosticResult<NestedPlan>

pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanReader>,
}

pub struct ExecutionPlan(pub Vec<PlanStep>);

pub enum PlanReader {
    WholeRecord,
    Fields(PlanSelectionSet),
    Match(MatchProjection),
}

pub struct MatchProjection {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ValueIndex>,
}

pub struct PlanSelectionSet(pub BTreeMap<SelectionName, ValueIndex>);
pub struct ValueIndex(pub usize);
```

`nested_record_plan` returns one plan for its key. `ReachedPlan::steps` calls it, and most plugins do not need it. A `RecordPlanKey` becomes a `LoadablePlanKey` with `.to()`.

`selection_sets` says what the readers of the records receive. A reader is a selection without a selection set, which receives the whole record, a selection set, or a `match`. `ValueIndex` is the position of a value among the values of the steps. In the plan of a nested `fn`, the captured values are first.

`RecordPlanKey::readers()` returns the readers as `RecordPlanReader`, which has the variants `WholeRecord`, `Fields` and `Match`.

### `ArgumentValue`

```rust
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Number(FiniteNumber),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}

pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    pub declared_payload: Option<EntityName>,
    pub payload: ArgumentValue<TVariable>,
}

pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

pub enum LocalOrGlobal {
    Local(PlanVariable),
    Global(VariableName),
}

pub struct PlanVariable(pub usize);
```

The value of an argument in a plan, and the value that an added step passes to its function. The compiler has already replaced the parameters of the fields between the `fn` and the step. The variables that are left are those of the `fn`:

- `Local(PlanVariable(0))` is the first variable of the `fn`. The variables of a top-level `fn` are its parameters. Those of a nested `fn` are the `captured_variables`, and then its own parameters.
- `Global(name)` is a global. `global_value(name)` makes the pair of the name and this value.

The other variants are the values of a literal:

- `String` is `ArgumentValue::String("production".intern().to())`.
- `Number` has a `FiniteNumber`. `finite_number(NumberValue("12".intern().to()))` makes one, or returns an error if the number is too large. `finite_number` is in `iso_value_check`, and `NumberValue` is in `isograph_parser`.
- `Boolean` is the enum `Boolean::{True, False}` of the crate `isograph_parser`.
- `Object` is a struct with members, `Wrapper` is a wrapper such as `PetId("p1")`, and `Variant` is a variant of an enum. The function receives them in [the TypeScript form](../fields.md#in-typescript) of the type.

An added step can copy an argument of a step in the same plan, for example the ID in `pet(id)`. The `Local` variables of a plan are the same in every plan of one `root`.

### `Addition`

```rust
pub struct Addition {
    pub plan: PlanIndex,
    pub index: StepIndex,
    pub step: PluginStep,
}
```

`plan` is a position in the list of `reached_plans(db, client, root)`. If the list has no such position, the step is ignored without an error.

The new step runs before the step at `index`. `StepIndex(0)` is the start of the plan. An index after the last step is the end of the plan, for example `StepIndex(reached.nested.len())`. The indexes do not count added steps, so a plugin does not have to correct them for its own steps.

Several steps with the same `plan` and `index` run in the order of the plugins in the program, and those of one plugin in the order of its list.

A step in the plan of the `fn` runs once for each call of the `fn`. A step in a plan below it runs once for each record that this plan runs on. If a field constructs its records only when its data has arrived, the step runs at that time.

An added step does not change what the others do. The other steps and the components receive the same values as without it. If the step is the last one of the `fn`, the `fn` still returns its own value, because the compiler adds a step that returns it.

### `PluginStep`

```rust
pub struct PluginStep {
    pub function: PluginExport,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub arguments: BTreeMap<VariableName, ArgumentValue<LocalOrGlobal>>,
    pub globals: BTreeMap<VariableName, IsoType>,
}
```

- `function` is [the function that the step calls](#the-function-of-a-step).
- `directive_set` says whether the function returns a cleanup.
- `arguments` are the values that the function receives in `parameters`. The compiler does not know the types that the function expects, and does not check the values.
- `globals` are the globals that the function receives, with their types. The function finds them in `parameters` under their names, next to the arguments. If an argument and a global have the same name, the function receives the global.

A call of the `fn` with a step that needs a global has the global in its first argument, and TypeScript reports a missing one. This holds for each top-level `fn` whose plans have the step, and for each top-level `fn` with a nested `fn` whose plans have it. The editor shows these globals on hover over the top-level `fn`, with the name of the plugin. It does not show them if the literal of the `fn` or of a field that it reaches has an error. This is an example:

```text
The plugin `silly` needs the global `cache: String`.
```

These mistakes are possible:

- Two steps or fields in one `fn` need a global with the same name and different types. `isograph compile` fails with ``The global `x` has more than one type in this page.``
- The type of a global is not defined. The compiler does not check this, and `tsc` reports that `types.ts` has no such export.
- An argument contains a `Global` that is not in `globals`. If no field in the `fn` needs this global, the app is not asked for it, and the function receives `undefined`.

This step passes a text and gets a cleanup:

```rust
let step = PluginStep {
    function: file.export("log"),
    directive_set: SelectableDeclarationDirectiveSet::Disposable(
        DisposableDirectiveSet::default(),
    ),
    arguments: BTreeMap::from([("text".intern().to(), text)]),
    globals: BTreeMap::new(),
};
```

## Functions that read the project

These functions of `isograph_compiler` are useful in a plugin. The first argument is always the database. A function with `#[memo]` returns a reference to its stored result.

```rust
pub fn plugin_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    file: &Path,
) -> RelativePathToSourceFile
```

The path under which the database has a file of `files`. Pass the same path that `files` returned. The function panics if the database cannot have such a path. For a path that `files` returned this does not happen, because the compiler reports it as an error of the config first.

```rust
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String>
```

The text of a file. It is `None` if the file does not exist, if it cannot be read, or if it is neither a source file nor one of the files of a plugin.

```rust
#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName>
```

The names of all types of the project, of the plugins and of the compiler.

```rust
pub fn received_values<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: &[ArgumentValue<LocalOrGlobal>],
) -> DiagnosticResult<Vec<(VariableName, ArgumentValue<LocalOrGlobal>)>>
```

The name and the value of each parameter of a field, also of its globals. `field` and `arguments` are those of an `ExecutionPlanStep`. Use it in `additions`.

`entity_body` returns whether a type is opaque, a struct or an enum, with its members or variants. `named_type_parameters` returns its type parameters. `field_type`, `field_target` and `field_directive_set` return facts about a field and must not be used in `field` and `field_names`.

## All entry points of an app

An entry point is a top-level `fn`. Some plugins need to know all of them at once. An example is a file with every GraphQL query of the app, from which a server learns which queries it accepts (trusted documents). Other examples are a list of the permissions that each page needs, and a file with all SQL queries.

The API has no good way to do this yet, and it needs one:

- The compiler calls `additions` for one `fn` at a time. A call does not receive the other ones.
- A plugin cannot collect a value from each call in a variable of its own. The compiler stores the result of `additions` and does not call it again for a `fn` that did not change. After an edit of one page, the variable would miss the values of all other pages.
- No function of the trait returns a file for the whole project. A file always belongs to a type, to a field or to a call of `additions`.

Until then, a plugin can find all top-level `fn`s itself with [`loadable_literals`](#loadableplankey), and return the same file with the same content from each call of `additions`. This has three disadvantages. Each change of any `fn` runs `additions` again for all of them. The file does not exist in a project without a top-level `fn`. No function returns the nested `fn`s, so the plugin has to find them in the steps of the plans.

## What a plugin cannot do

- It cannot be loaded at run time or from a package. It is compiled into the compiler.
- It cannot add a syntax, a directive or a command, and it cannot change the runtime.
- It cannot change or remove a type, a field or a step that something else defines.
- It cannot add steps to the plans of a nested `fn` from the call for the enclosing one.
- Its steps cannot pass a value to other steps. A step and a field of the plugin share a value only through a global of the app or through a variable in a generated file.
- Its field cannot have a selection set, so `data` is always `null`. The function of the field can read the members of the record if the type has no `@id`.
- It cannot define several fields with one name on different instances of a type, such as `Edge<String>.node` and `Edge<Number>.node`.
- Its types cannot have type parameters, and it cannot define a wrapper.
- It cannot describe a type, a member, a variant or a parameter. Only a field has a description.
- It cannot give a location for a variant.
- It cannot report an error at a literal of the app. `errors` reports errors in the files of the plugin. An error of `field` for a name that is not in `field_names` is shown where the name is used.
- `additions` does not receive the `fn`s that have the plan. A plugin can [find the top-level ones](#loadableplankey), and there is no function that returns the nested ones.
- It cannot write a file outside of its folder in `__isograph/plugins`, or a file with another extension than `.ts`.
- It does not receive the unsaved text of a file such as `flags.json` or `schema.graphql`, because the extensions for VS Code and Zed send only the languages of source files. Its answers follow the file on disk.
- It cannot choose its files from the content of another file.
- It does not take part in a rename. The editor refuses to rename a type or a field that a plugin defines. A rename of a type of the project succeeds also if a plugin defines a field on it, and the plugin still answers for the old name.
