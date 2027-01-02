# The plugin API

This page is the complete reference for plugins of the compiler, written for coding agents that write or change one. It has every function that a plugin implements, every type that it receives or returns, and the errors that a mistake causes. If you want to learn how to write a plugin, read [Writing a plugin](./writing-a-plugin.md) instead.

A plugin is Rust code that is compiled into the compiler. It runs only while the compiler runs, on a developer's computer or in CI, and the compiler trusts it. Only the TypeScript that it generates reaches the browser.

The API has no stable version. After you update the repository, `cargo build` shows what changed.

## Source files

These are the files to read when this page doesn't answer a question. The comments of the trait and its types on this page are copied from the first one.

- `crates/isograph_compiler/src/plugin.rs` has the trait `Plugin`, the types that its functions return, and the code that calls the plugins.
- `crates/isograph_compiler/src/execution_plan.rs` and `loadable_step.rs` have the plans.
- `crates/isograph_compiler/src/schema.rs`, `entity_definition.rs` and `selectable_definition.rs` have the functions that look up types and fields.
- `crates/typescript_artifacts/src` writes the generated files.
- `crates/isograph_test_plugin/src/lib.rs` is a small plugin that uses most of the API. `crates/isograph_test_plugin_cli/src/main.rs` is its program, and `demos/silly-pets` is a project that uses it.
- `crates/graphql_plugin/src/lib.rs` is the plugin `graphql`. It reads a large file, divides the work into memos and adds a step that sends requests.

## A complete plugin

This plugin reads a JSON file of feature flags. It defines the struct `Flags` with one member for each flag, and the fields `Root.environment` and `Root.flags to Flags`. It also adds a step that logs when a plan constructs `Root.flags`. The rest of the page uses it as its example.

Every folder in `crates` is a member of the Cargo workspace, so the root `Cargo.toml` stays as it is.

```toml title="crates/flags_plugin/Cargo.toml"
[package]
name = "flags_plugin"
version = { workspace = true }
edition = { workspace = true }
license = { workspace = true }

[dependencies]
common_lang_types = { path = "../common_lang_types" }
intern = { path = "../../relay-crates/intern" }
iso_types = { path = "../iso_types" }
isograph_compiler = { path = "../isograph_compiler" }
isograph_extract_typescript = { path = "../isograph_extract_typescript" }
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
prelude = { path = "../prelude" }
serde = { workspace = true, features = ["derive"] }
serde_json = { workspace = true }
span = { path = "../span" }
tracing = { workspace = true }
typescript_artifacts = { path = "../typescript_artifacts" }

[lints]
workspace = true
```

```rust title="crates/flags_plugin/src/lib.rs"
use std::collections::BTreeMap;
use std::path::PathBuf;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, Location, RelativePathToSourceFile,
    SelectableName, TextSource,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, ArgumentValue, BOOLEAN, ClientId, CompilationProfile, Entity, EntityBody, Field,
    FieldOwner, FieldType, IsoType, IsographDb, LoadablePlanKey, Member, PlanIndex, PlanStep, Plugin,
    PluginFile, PluginStep, SelectableDeclarationDirectiveSet, SelectableKey, StepIndex, Struct,
    WithFiles, file_contents, plugin_file, reached_plans, root_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use span::Span;
use typescript_artifacts::TypeScriptArtifact;

#[derive(Debug)]
pub struct FlagsPlugin;

#[derive(Deserialize)]
pub struct FlagsConfig {
    environment: String,
    file: PathBuf,
}

impl Plugin<TypeScriptHostLanguage> for FlagsPlugin {
    const NAME: &'static str = "flags";

    type Config = FlagsConfig;

    fn files(config: &FlagsConfig) -> DiagnosticResult<Vec<PathBuf>> {
        config.file.clone().wrap_vec().wrap_ok()
    }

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
            .map(|name| {
                let member = Member {
                    type_: entity_type(BOOLEAN),
                    description: None,
                };
                (name.as_str().intern().to(), member)
            })
            .collect();
        let entity = Entity {
            description: None,
            type_parameters: Vec::new(),
            body: EntityBody::Struct(Struct { id: None, members }),
        };
        WithFiles {
            value: entity,
            files: Vec::new(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &FlagsConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        "Flags".intern().to::<EntityName>().wrap_vec().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &FlagsConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        match (entity.lookup(), name.lookup()) {
            ("Root", "environment") => environment_field(config).wrap_some(),
            ("Root", "flags") => flags_field(db, client, config)?.wrap_some(),
            _ => None,
        }
        .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &FlagsConfig,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let names: &[&str] = match owner {
            FieldOwner::Entity(entity) if entity.lookup() == "Root" => &["environment", "flags"],
            FieldOwner::Entity(_) | FieldOwner::EveryType => &[],
        };
        let names = names.iter().map(|name| name.intern().to());
        names.collect::<Vec<_>>().wrap_ok()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &FlagsConfig,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
        let flags = SelectableKey::bare("Root".intern().to(), "flags".intern().to());
        let file = PluginFile::hashed("log_read", TypeScriptArtifact(LOG_READ.into()));
        let mut additions = Vec::new();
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
        WithFiles {
            value: additions,
            files: file.wrap_vec(),
        }
        .wrap_ok()
    }
}

/// The value of each flag. The compiler reports a file that it cannot read.
#[memo]
fn flags<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<BTreeMap<String, bool>> {
    let Some(text) = file_contents(db, client, path) else {
        return BTreeMap::new().wrap_ok();
    };
    serde_json::from_str(text).map_err(|error| {
        let source = TextSource {
            relative_path_to_source_file: path,
            span: None,
        };
        let whole_file = Location::new(source, Span::from_usize(0, text.len()));
        Diagnostic::new(error.to_string(), whole_file.wrap_some())
    })
}

fn entity_type(name: &str) -> IsoType {
    IsoType::Entity(EntityType::new(name.intern().to(), Vec::new()))
}

fn environment_field(config: &FlagsConfig) -> WithFiles<Field, TypeScriptHostLanguage> {
    let value = serde_json::Value::from(config.environment.as_str());
    let text = format!("export const environment = () => {value};\n");
    let file = PluginFile::hashed("environment", TypeScriptArtifact(text.into()));
    let field = Field {
        description: "The environment that this app is built for."
            .intern()
            .to::<DescriptionValue>()
            .wrap_some(),
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: None,
        directive_set: SelectableDeclarationDirectiveSet::None,
        function: file.export("environment"),
    };
    WithFiles {
        value: field,
        files: file.wrap_vec(),
    }
}

fn flags_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &FlagsConfig,
) -> DiagnosticResult<WithFiles<Field, TypeScriptHostLanguage>> {
    let path = plugin_file(db, config.file.as_path());
    let values = serde_json::json!(flags(db, client, path).clone_err()?);
    let text = format!("export const values = {values:#};\n");
    let values_file = PluginFile::named("values", TypeScriptArtifact(text.into()));
    let file = PluginFile::hashed("flags", TypeScriptArtifact(FLAGS.into()));
    let field = Field {
        description: None,
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: FieldType::from(entity_type("Flags")).wrap_some(),
        directive_set: SelectableDeclarationDirectiveSet::None,
        function: file.export("flags"),
    };
    WithFiles {
        value: field,
        files: vec![file, values_file],
    }
    .wrap_ok()
}

const FLAGS: &str = "import { applyDirectly } from '@isograph/runtime';
import { values } from './values';

export const flags = () => applyDirectly(values);
";

fn log_read_step(config: &FlagsConfig, file: &PluginFile<TypeScriptHostLanguage>) -> PluginStep {
    let environment = ArgumentValue::String(config.environment.as_str().intern().to());
    PluginStep {
        function: file.export("logRead"),
        directive_set: SelectableDeclarationDirectiveSet::None,
        arguments: BTreeMap::from([("environment".intern().to(), environment)]),
        globals: BTreeMap::new(),
    }
}

const LOG_READ: &str = "type Input = {
  readonly parameters: { readonly environment: string };
};

export const logRead = ({ parameters: { environment } }: Input) => {
  console.log(`read the flags of ${environment}`);
};
";

#[cfg(test)]
mod tests;
```

The second crate is the program. It passes the plugin to the compiler:

```toml title="crates/flags_cli/Cargo.toml"
[package]
name = "flags_cli"
version = { workspace = true }
edition = { workspace = true }
license = { workspace = true }

[[bin]]
name = "isograph-flags"
path = "src/main.rs"

[dependencies]
flags_plugin = { path = "../flags_plugin" }
isograph_cli = { path = "../isograph_cli" }
isograph_compiler = { path = "../isograph_compiler" }
isograph_extract_typescript = { path = "../isograph_extract_typescript" }

[lints]
workspace = true
```

```rust title="crates/flags_cli/src/main.rs"
use std::process::ExitCode;

use flags_plugin::FlagsPlugin;
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&FlagsPlugin])
}
```

A project turns the plugin on in its config and then selects the fields without declaring them:

```json title="demos/flags-app/isograph.config.json"
{
  "source_files": ["src/**/*.iso", "src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "flags": { "environment": "production", "file": "flags.json" }
  }
}
```

```json title="demos/flags-app/flags.json"
{
  "newCheckout": true,
  "darkMode": false
}
```

```ts title="demos/flags-app/src/page.ts"
import { iso } from './__isograph/iso';

export const banner = iso(`
  field Root.banner => {
    environment
    flags {
      newCheckout
    }
  }
`)(({ data }) => {
  const checkout = data.flags.newCheckout ? '/new-checkout' : '/checkout';
  return `This is ${data.environment}. The checkout is at ${checkout}.`;
});

export const loadBanner = iso(`fn() => banner`);
```

The compiler writes these files for the plugin:

<!-- prettier-ignore -->
```ts title="src/__isograph/plugins/flags/environment_e61a9b5c6faf72bc.ts"
export const environment = () => "production";
```

```ts title="src/__isograph/plugins/flags/flags_f5bc174b14ffa1cb.ts"
import { applyDirectly } from '@isograph/runtime';
import { values } from './values';

export const flags = () => applyDirectly(values);
```

<!-- prettier-ignore -->
```ts title="src/__isograph/plugins/flags/values.ts"
export const values = {
  "darkMode": false,
  "newCheckout": true
};
```

The struct becomes a type in `types.ts`:

```ts title="src/__isograph/types.ts"
export type Flags = {
  readonly darkMode: boolean;
  readonly newCheckout: boolean;
} & {
  readonly [nominal]: readonly ['Flags'];
};
```

The added step is in the plan of the entrypoint, after the step that constructs `Root.flags`:

<!-- prettier-ignore -->
```ts title="src/__isograph/loadables/0f9ce83b41071232/loadable.ts"
    {
      kind: 'ConstructField',
      field: Root__flags__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: getRecordPlan1,
    },
    {
      kind: 'ConstructOpaqueField',
      field: logRead,
      selfKey: null,
      args: [
        {
          name: 'environment' as ArgumentName,
          value: {
            kind: 'Literal',
            value: 'production',
          },
        },
      ],
      data: null,
    },
```

## Build, run and test

```sh
cargo build --bin isograph-flags
target/debug/isograph-flags compile --config demos/flags-app/isograph.config.json
```

The program has all [commands](../workflow.md#commands) of `isograph`. `compile` and `errors` exit with 0 if the project has no errors, with 1 if it has some, and with 2 if the command itself failed.

After every build, restart the daemon with `target/debug/isograph-flags restart --config <path>`, because the running one still contains the old plugin. If you forget, the next command fails:

```text
the running daemon is a different build of isograph
  daemon:  …
  command: …
Run `isograph-flags restart --config <path>`.
```

A change of the config or of a file of the plugin doesn't need a restart.

An editor has to run the same program. If it runs `isograph`, it reports ``This compiler has no plugin `flags`.``

- In VS Code, set `isograph.pathToIsograph` in the settings of the workspace to the absolute path of the program. Run `Developer: Reload Window` after each build.
- In Zed, set `lsp.isograph.binary.path` to that path and `lsp.isograph.binary.arguments` to `["lsp"]`.

### A unit test

A test can create a database without a file on disk, and ask the compiler for the errors of the project. This one needs the line `#[cfg(test)] mod tests;` in `lib.rs`:

```rust title="crates/flags_plugin/src/tests.rs"
use std::path::{Path, PathBuf};

use common_lang_types::{AbsolutePath, CurrentWorkingDirectory, Diagnostic};
use isograph_compiler::{
    ClientId, CompilationProfile, ConfigFile, ConfigText, FileSpan, IsographDb,
    compiler_errors_in_file, plugin_file,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;
use span::Span;

use crate::FlagsPlugin;

struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

const CLIENT: ClientId = ClientId(1);

fn project(flags: &str) -> IsographDb<TestProfile> {
    let mut db = IsographDb::new(&[&FlagsPlugin]);
    let directory =
        AbsolutePath::try_from(PathBuf::from("/project")).expect("the path is absolute");
    db.set(CurrentWorkingDirectory::try_from(directory.reference()).expect("the path is UTF-8"));
    let config = r#"{
        "source_files": ["src/**"],
        "plugins": { "flags": { "environment": "test", "file": "flags.json" } }
    }"#;
    db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
    let path = plugin_file(db.reference(), Path::new("flags.json"));
    db.insert_disk_file(path, flags.to_owned());
    db
}

#[test]
fn a_flag_that_is_not_a_boolean_is_an_error() {
    let db = project(r#"{ "darkMode": 1 }"#);
    let path = plugin_file(db.reference(), Path::new("flags.json"));
    assert_eq!(
        compiler_errors_in_file(db.reference(), CLIENT, path),
        &Diagnostic::new(
            "invalid type: integer `1`, expected a boolean at line 1 column 15",
            FileSpan(Span::new(0, 17)),
        )
        .wrap_vec()
        .wrap_ok()
        .wrap_some()
    );
}
```

The other functions that read the project work on the same database, such as `field_target` and `entity_body`.

### Before a commit

```sh
cargo fmt
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p flags_plugin
```

If you change the plugin of the tests, the generated files of the silly pets demo and the fixtures of the language server change too. `pnpm --filter silly-pets-demo iso compile` writes the first ones with `target/debug/isograph-test-plugin`. `scripts/regenerate-lsp-fixtures.sh` writes the fixtures, and `cargo test -p isograph_cli --lib fixtures` compares them.

The lints of the workspace apply to a crate with `[lints] workspace = true`. They forbid `println!`, `eprintln!`, `bool::then`, `bool::then_some` and `#[allow]`. The code of the repository uses the methods of `prelude::Postfix`, so write `value.wrap_ok()` in place of `Ok(value)`.

## Crates

A plugin imports from these crates:

- `isograph_compiler` has the trait `Plugin`, the types of its values, the plans and the functions that read the project.
- `common_lang_types` has the names, such as `EntityName`, and `Diagnostic`, `DiagnosticResult`, `Location`, `TextSource`, `FileSpan`, `DefinitionLocation` and `RelativePathToSourceFile`.
- `iso_types` has `EntityType`, `OpaqueType`, `option_type`, `unit_type`, `infallible_promise_type` and the names of the built-in types.
- `typescript_artifacts` has `TypeScriptArtifact`, the content of a generated file.
- `isograph_extract_typescript` has `TypeScriptHostLanguage`.
- `intern` has the traits `Intern` and `Lookup`, which convert between a text and a name.
- `prelude` has the traits `Postfix` and `ErrClone`. `Postfix` has `wrap_ok()`, `wrap_some()`, `wrap_vec()`, `wrap_err()` and `to()`. `ErrClone` has `clone_err()`, and `memo(…).clone_err()?` gets a reference to the value of a memo that returns a `Result`.
- `span` has `Span`, a range of bytes.
- `pico_macros` has `#[memo]`. The code that it generates also needs the dependencies `pico` and `tracing`.
- `serde` has `Deserialize`, for the config.
- `iso_value_check` and `isograph_parser` have the numbers and booleans of [`ArgumentValue`](#argumentvalue).

## The program

```rust
pub fn run<TProfile: CompilationProfile>(plugins: Plugins<TProfile>) -> ExitCode

/// The plugins that a compiler contains, such as
/// `&[&GraphQLPlugin, &MyPlugin]`. This is the argument of `isograph_cli::run`.
/// The order decides only which added step runs first, as `Addition` describes.
pub type Plugins<TProfile> = &'static [&'static dyn AnyPlugin<TProfile>];
```

`isograph_cli::run` is the whole compiler, with its commands, the daemon and the language server. Give it every plugin that the program should contain. A project can only turn on a plugin from this list.

`CompilationProfile` selects the host language, which is the language of the app and of the generated files. TypeScript is the only one:

```rust
pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
```

That's why each function of a plugin has the type parameter `TProfile: CompilationProfile<HostLanguage = THostLanguage>`. A plugin passes it on and does nothing else with it.

The order of the list decides which plugin's step runs first if two plugins add a step at the same place. It doesn't decide which definition is used if two plugins define the same name. In that case, the compiler reports an error and uses the plugin whose `NAME` is first in alphabetical order. The order of the keys in the config has no effect on either.

## When the compiler calls a plugin

The compiler starts with the config. For each key in the section `plugins`, it reads the `Config` of the plugin and calls `files`. If one of them fails, it reports an error at that key and calls no other function of the plugin.

After that, it calls a function whenever it needs an answer:

- To find out what a name in a literal is, it calls `entity` or `field` with this name. It asks every plugin that is on, even about names that the project or the compiler defines, such as `String`.
- To check the project, it calls `entity_names`, and `field_names` for each type of the project and for `FieldOwner::EveryType`. Then it calls `entity` and `field` for each name in these lists, `errors` for each file of the plugin, and `additions` for each plan of a `fn`. It leaves out an entrypoint that reaches an error in a literal. All of this also happens in an open editor, shortly after an edit.
- To complete a name in the editor, it uses the same lists.
- To write the generated files, it uses the same results of `additions`. It only does this in a project without errors.
- To show an entrypoint on hover, it calls `additions` for the plans of this entrypoint.
- For "Go to Definition", it calls `entity_location` or `field_location`.

You can't rely on an order between these calls. The functions have no `self`, so a plugin has nowhere to keep state between them.

### When a function runs again

The compiler is built on [Pico](../design-docs/pico.md), which stores the results of functions. It stores what `additions` returns. It doesn't store what the other functions return, and it can call them again after any edit. For example, it asks about a name again after somebody adds or removes a literal. Put expensive work in [a memo](#memos).

The compiler does store what it computes from an answer, such as the definition of a field. If the new definition equals the old one, nothing that depends on it runs again. The generated files are compared separately from the rest of the result. So when `field` returns the same field with a new text for one of its files, the compiler writes this file and doesn't check the selections of the field again. `Field` and `Entity` contain neither the text of a file nor a location, because these change often and would cause exactly these checks.

A `ClientId` stands for the files on disk or for one editor with its unsaved texts. Pass it on to each function that reads the project.

### What a function can read

A function reads the project through the database. It gets the text of its files from [`file_contents`](#functions-that-read-the-project), and other facts from functions such as `entity_names`. It must not open a file, read a clock or read an environment variable, because the compiler can't know when these change.

A function also must not ask for something that depends on its own answer. Pico panics on such a cycle with `Cyclic dependency detected. This is not supported in pico.` These are the limits, and they include everything that your function calls:

- `files` receives only the config.
- `entity` and `Plugin::entity_names` can read the text of files. They must not look up a type or a field.
- `field` and `field_names` can read the text of files, `entity_names`, `entity_body` and `named_type_parameters`. They must not look up a field.
- `errors`, `additions`, `entity_location` and `field_location` can look up types and fields. `errors` and `additions` must not read the errors of the project, for example with `compiler_errors_in_file`.

### Memos

A function with `#[memo]` stores its result, so that several functions of the plugin can share the work. `flags` in the example parses the file once for `entity` and for `field`.

- The first parameter is the database. It can have at most eight more.
- A parameter can be a value or a reference. Its type needs `Hash` and `Clone`.
- The function returns an owned value, whose type needs `PartialEq`. The caller receives a reference to the stored value.
- It returns a `DiagnosticResult` if it can fail. The caller passes the error on with `.clone_err()?`.

### How a plugin stays fast

After an edit, the compiler runs only the functions whose input changed. Whether that helps depends on how the plugin divides its work:

- `entity` and `field` answer for one name. They shouldn't compute all types or fields and pick one of them. The compiler can ask `field` about one name on every type, so it should first find out whether the field is its own.
- A memo should return as little as its callers need. For a large file, write one memo for each definition in the file. If a single memo returns all definitions, an edit of one of them changes the result for everybody. With one memo per definition, the results for the others stay the same, and nothing that depends on them runs again.

[Working with Pico](../design-docs/pico.md) has more examples, and `crates/graphql_plugin/src/lib.rs` does this for a schema.

### Panics

A panic in a plugin ends the daemon. The command that is running prints `the lsp connection closed` or says that the daemon exited. The next command starts a new daemon, which panics again if nothing changed. Return an error for everything that the author of the app can cause.

### Finding a mistake

- `isograph-flags logs` prints the message of a panic, for example the one of a cycle.
- `isograph-flags compile` prints an error that occurs when the files are written, such as a wrong name of an export or a global with two types. `isograph-flags errors` and the editor don't show these.
- `tsc` checks the generated files. It reports an export that doesn't exist, a file that the plugin did not return, and a function that returns a value of the wrong form.
- If a type or a field is missing in completion but works in a literal, its name is missing in `entity_names` or `field_names`.

## The trait `Plugin`

```rust
/// A plugin gives a project types and fields that no `iso` literal declares.
/// The plugin `graphql`, for example, reads a GraphQL schema and defines the
/// type `Pet` and the field `Pet.name`. A plugin can also add its own steps to
/// what a `fn` runs, such as a step that sends a request, and it can report
/// errors in the files that it reads.
///
/// A plugin is usually an empty struct. It is a part of the compiler, because
/// `main` passes it to `isograph_cli::run`, and a project turns it on with a
/// key in its config. Only `NAME` and `Config` are required. The default of
/// each function adds nothing.
///
/// No function has a `self`. The compiler calls `files` first and the others in
/// any order, and a call cannot leave a value for the next one.
///
/// # Arguments
///
/// - `db` is the database of the compiler, which has the files and the literals
///   of the project. You pass it to functions such as `file_contents`.
/// - `client` says which text a file has: the one on disk, or the one in an
///   editor, which may not be saved yet. You pass it on together with `db`.
/// - `config` is the value that the project gave the plugin in its config.
///
/// # What a function can read
///
/// The compiler can call each function again after any edit. Work that takes
/// long, such as parsing a schema, belongs in a function with `#[memo]`, which
/// stores its result.
///
/// The compiler stores what it computes from the answers. It does not notice
/// that an answer changes if the reason is not in `db`. So a function reads a
/// file with `file_contents` and never with `std::fs`, and it does not read a
/// clock or an environment variable.
///
/// The compiler panics if a function asks for something that depends on its own
/// answer, directly or through another function that it calls.
///
/// - `entity` and `Self::entity_names` can read files. They must not ask for a
///   type or a field.
/// - `field` and `field_names` can read files and call the functions
///   `entity_names`, `entity_body` and `named_type_parameters` of this crate.
///   They must not ask for a field.
/// - The other functions can ask for types and fields. `errors` and `additions`
///   must not ask for the errors of the project, as `compiler_errors_in_file`
///   and `IsographDb::editor_buffer_paths_of_client` do.
///
/// # Errors
///
/// Return an error for every mistake that the author of the app can make,
/// because a panic ends the compiler.
///
/// The compiler reports an error of `entity_names` or `field_names`, and an
/// error of `entity` or `field` for a name in these lists, even if no literal
/// uses the name. The error appears once, at its location, which is a range in
/// the text that `file_contents` returns. An error without a location appears
/// at the plugin in the config. A literal that uses the name then gets no error
/// of its own.
///
/// If the name is not in the list, each literal that uses it shows the message
/// in place of "is not defined", and the location is not used. This is how a
/// plugin explains why it does not support something.
///
/// An error of `additions` also appears once, at its location or at the plugin
/// in the config.
#[expect(unused_variables, reason = "a default returns nothing")]
pub trait Plugin<THostLanguage: HostLanguage>: Debug + Sync {
    /// The name under which a project turns the plugin on. With the name
    /// `"flags"`, the config has the key `flags` in its section `plugins`, and
    /// the generated files of the plugin are in `__isograph/plugins/flags`. A
    /// plugin without a key in the config is off. Two plugins of one compiler
    /// need different names.
    const NAME: &'static str;

    /// The options that a project can set. `serde` reads this type from the
    /// value in the config, such as `{ "file": "flags.json" }`.
    ///
    /// A key that the type does not have is an error in the config, also
    /// without `#[serde(deny_unknown_fields)]`. The compiler cannot find such a
    /// key in a type with `#[serde(flatten)]`, in an untagged enum or in an
    /// internally tagged enum.
    type Config: DeserializeOwned;

    /// The files that the plugin reads, such as a schema. The compiler reads
    /// and watches them, and the other functions get their text from
    /// `file_contents`. A relative path starts at the folder of the config.
    ///
    /// The compiler calls this function first, each time that it reads the
    /// config. If it returns an error, the error appears at the plugin in the
    /// config, even if it has a location, and no other function is called. If a
    /// file does not exist, the compiler reports that itself, and
    /// `file_contents` returns `None`.
    fn files(config: &Self::Config) -> DiagnosticResult<Vec<PathBuf>> {
        Vec::new().wrap_ok()
    }

    /// Defines the type `name`, such as `Pet`, and returns the generated files
    /// that the type needs.
    ///
    /// The compiler calls this function when it needs to know what a type name
    /// is. It asks every plugin about every name, even about `String` and the
    /// types of the project, so return `Ok(None)` for a name that is not yours.
    /// A name for which this function returns a type also has to be in
    /// `entity_names`.
    fn entity<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, THostLanguage>>> {
        None.wrap_ok()
    }

    /// Lists every type that `entity` defines. The compiler uses the list for
    /// completion, to write `types.ts` and the files of the types, and to find
    /// types with conflicts or errors.
    ///
    /// The compiler does not compare the list with `entity`. A literal can use
    /// a type that is missing here, but the type is not in `types.ts`. If the
    /// list has a name for which `entity` returns `Ok(None)`,
    /// `isograph compile` fails.
    ///
    /// The list can also have a name for which `entity` returns an error. The
    /// compiler then reports the error even if no literal uses the name.
    fn entity_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
    ) -> DiagnosticResult<Vec<EntityName>> {
        Vec::new().wrap_ok()
    }

    /// Defines the field `name` on the type `owner`, and returns the generated
    /// files that the field needs. For `Pet.name`, `owner` is
    /// `FieldOwner::Entity` with `Pet`, and `name` is `name`. The files are
    /// written if a literal selects the field.
    ///
    /// The compiler calls this function when it needs to know what a field is.
    /// To find `name` on a `Pet`, it asks about `Pet` and also about
    /// `FieldOwner::EveryType`, which is for fields that every type has, such
    /// as `field<T> T.log`. Return `Ok(None)` for a field that is not yours.
    /// The owner can be a type of the project or of another plugin. If it is a
    /// struct of this plugin, do not return its members here, because `entity`
    /// has already defined them.
    ///
    /// The compiler can ask about one name on every type. So find out first
    /// whether the field is yours, and do everything that takes long after
    /// that.
    ///
    /// `Field::parent` has to fit `owner`. It is a type of that entity, such as
    /// `Option<Pet>` for `Option`, or a type parameter for `EveryType`.
    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, THostLanguage>>> {
        None.wrap_ok()
    }

    /// Lists every field that `field` defines on `owner`. The compiler uses the
    /// list for completion, and to find fields with conflicts or errors.
    ///
    /// The compiler does not compare the list with `field`, so a literal can
    /// select a field that is missing here. It calls this function for
    /// `EveryType` and for each type that a literal defines or that a plugin
    /// has in `entity_names`. It does not ask about other types, so nothing
    /// reports a field on a type that does not exist. As in `entity_names`, the
    /// list can have a name for which `field` returns an error.
    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        Vec::new().wrap_ok()
    }

    /// Says where a type is defined, so that "Go to Definition" on `Pet` can
    /// open the line `type Pet` in the schema. Return `None` if there is no
    /// such place.
    ///
    /// The location is the range of the name in the text that `file_contents`
    /// returns, usually for one of `files`. The compiler calls this function
    /// only for a type that `entity` defines.
    ///
    /// The location is not a part of `Entity`, because every edit above the
    /// definition moves it. The compiler would then check everything that uses
    /// the type again.
    fn entity_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        None
    }

    /// Says where a field is defined, as `entity_location` does for a type. The
    /// compiler calls this function for the fields that `field` defines, and
    /// for the members of the structs that `entity` defines.
    fn field_location<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        None
    }

    /// Reports the errors in one of `files` that belong to no type or field,
    /// such as a syntax error between two definitions of a schema.
    ///
    /// The compiler calls this function for each file when it collects the
    /// errors of the project. A literal is still checked if this function
    /// returns an error, but no generated files are written.
    ///
    /// Each span is a range of bytes in the text that `file_contents` returns
    /// for `path`. If `file_contents` returns `None`, return no errors, because
    /// a span has to be in a text.
    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        Vec::new()
    }

    /// Adds steps to what a `fn` runs, and returns the generated files that the
    /// steps need. The plugin `graphql` adds a step that sends the request of a
    /// page before the fields of the page are constructed.
    ///
    /// A `fn` runs a plan, which is a list of steps, and most steps construct
    /// one field. If a field leads to records, such as `Root.pet to Pet`, these
    /// records have a plan of their own. `reached_plans` returns the plan
    /// `root` and all plans below it, and `ReachedPlan::steps` returns the
    /// steps of one of them. Neither returns a step that a plugin added.
    ///
    /// The compiler calls this function to check the project, also in an open
    /// editor, to write the generated files, and to show an entrypoint on
    /// hover. It calls the function once for each different plan of a `fn`.
    /// `root` is the plan of an entrypoint, such as `fn() => HomePage`, or of a
    /// nested `fn` in a selection set, such as `loadMore: fn() => { age }`. Two
    /// of them with equal plans share one call. The plan of a nested `fn` is
    /// not below the plan of the `fn` around it.
    ///
    /// The files are written even if the list of steps is empty.
    ///
    /// Return an error if the plugin does not support what a `fn` selects. The
    /// location can be in a literal of the app. The compiler does not check an
    /// entrypoint that reaches an error in a literal, so the error of the
    /// plugin appears when the other one is fixed.
    fn additions<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, THostLanguage>> {
        WithFiles {
            value: Vec::new(),
            files: Vec::new(),
        }
        .wrap_ok()
    }
}
```

A plugin for TypeScript implements `Plugin<TypeScriptHostLanguage>`. The sections below add the error texts, examples and details that don't fit into the comments.

### `NAME`

A key in the config that no plugin of the program has is an error:

```text
This compiler has no plugin `flags`.
```

If two plugins of one program have the same name, the compiler never calls the second one. It doesn't report this.

### `Config`

```rust
#[derive(Deserialize)]
pub struct FlagsConfig {
    environment: String,
    file: PathBuf,
}
```

If the value in the config doesn't fit the type, the compiler reports an error there. The text after the colon comes from `serde`, except for an unknown key:

```text
The config of the plugin `flags` is not valid: missing field `file`
The config of the plugin `flags` is not valid: invalid type: integer `1`, expected a string
The config of the plugin `flags` is not valid: unknown key `fil`.
```

A plugin without options can use an empty struct. The value in the config is then `{}`.

### `files`

```rust
fn files(config: &FlagsConfig) -> DiagnosticResult<Vec<PathBuf>> {
    config.file.clone().wrap_vec().wrap_ok()
}
```

A file can be outside the folder of the config. It must not be in `__isograph`, because the compiler deletes every file there that it did not generate.

The function receives only the config, so a plugin can't read a file whose path is written in another file.

All of these problems are reported at the value of the plugin in the config:

- The function returned an error. The compiler calls no other function of the plugin.
- The compiler can't use the path: ``The plugin `flags` cannot read `<file>`, because <reason>.`` The reason is that the path has no form relative to the working directory, that the relative path is not UTF-8, or that the path is not absolute. Here too, the compiler calls no other function of the plugin.
- A file does not exist: ``The plugin `flags` needs the file `flags.json`, which does not exist.``
- The compiler can't read a file: ``The plugin `flags` cannot read `src`. The file could not be read: Is a directory (os error 21)``

In the last two cases the other functions are still called, and `file_contents` returns `None` for the file. Return as much as you can without the file, and don't return a second error about it. The memo `flags` in the example returns an empty map.

### `entity`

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
        .map(|name| {
            let member = Member {
                type_: entity_type(BOOLEAN),
                description: None,
            };
            (name.as_str().intern().to(), member)
        })
        .collect();
    let entity = Entity {
        description: None,
        type_parameters: Vec::new(),
        body: EntityBody::Struct(Struct { id: None, members }),
    };
    WithFiles {
        value: entity,
        files: Vec::new(),
    }
    .wrap_some()
    .wrap_ok()
}
```

[`Entity`](#entity-1) has the four kinds of types. The files of a type in `entity_names` are always written, even if no literal uses the type. [Errors and where they appear](#errors-and-where-they-appear) describes what happens with an `Err`.

### `entity_names`

The compiler doesn't notice if the list and `entity` disagree. You'll see one of these effects:

- `entity` returns a type that is missing in the list. Literals can use the type, but it is in neither `types.ts` nor completion. Its files are not written, and the compiler reports no error in it.
- The list has a name for which `entity` returns `Ok(None)`. `isograph compile` fails with ``Entity `Nothing` is not defined.``

Completion doesn't offer a name for which `entity` returns an error.

### `field`

```rust
match (entity.lookup(), name.lookup()) {
    ("Root", "environment") => environment_field(config).wrap_some(),
    ("Root", "flags") => flags_field(db, client, config)?.wrap_some(),
    _ => None,
}
.wrap_ok()
```

A plugin can't ask whether something else defines the field already. If it does, the compiler reports [a conflict](#conflicts-and-wrong-types).

### `field_names`

Completion offers only the fields in this list, and the compiler finds conflicts and wrong types only in them. A field that is missing here still works in a literal.

### `entity_location`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: FileSpan,
}

/// Byte offsets from the start of a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileSpan(pub Span);
```

`path` is a file that the compiler reads, usually one of `files`, and `span` is a range in the text that `file_contents` returns for it. The editor also shows the location when it lists the references of the type.

### `field_location`

This example is from the plugin of the tests. The value of its field is the text of a file, so the location is the whole text:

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

### `errors`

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

If the function returns an error for a file without a text, the command fails with `flags.json is checked but has no text`.

### `additions`

[Plans](#plans) describes how a plugin reads the plans and where a step can go.

If the function returns an error, the compiler reports it at its location, or at the value of the plugin in the config if it has none. It appears once, even if the function returns it for several plans. The compiler doesn't check an entrypoint that reaches an error in a literal, so the error of the plugin appears after the author has fixed the other one.

`additions` can look up where the app defines a field, so its error can be at a literal. This one is at the definition of `Root.banner`:

```rust
let banner = SelectableKey::bare("Root".intern().to(), "banner".intern().to());
let location = selectable_definition_locations(db, client, banner)
    .next()
    .map(|definition| {
        let source = TextSource {
            relative_path_to_source_file: definition.path,
            span: None,
        };
        Location::new(source, definition.span.0)
    });
Diagnostic::new("The banner must not read the flags.", location).wrap_err()
```

## Errors and where they appear

```rust
pub type DiagnosticResult<T> = Result<T, Diagnostic>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic<L = Option<Location>> {
    pub message: StringKey,
    pub location: L,
    pub code_actions: Vec<QuickFix>,
    pub related_information: Vec<RelatedInformation>,
}

impl<L> Diagnostic<L> {
    pub fn new(message: impl Intern, location: L) -> Self;
}

pub struct TextSource {
    pub relative_path_to_source_file: RelativePathToSourceFile,
    pub span: Option<Span>,
}

impl Location {
    pub fn new(text_source: TextSource, span: Span) -> Self;
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self;
    pub fn from_usize(start: usize, end: usize) -> Self;
}
```

`Diagnostic::new("…", None)` is an error without a location. An error with one points into a file:

```rust
let source = TextSource {
    relative_path_to_source_file: path,
    span: None,
};
let whole_file = Location::new(source, Span::from_usize(0, text.len()));
Diagnostic::new(error.to_string(), whole_file.wrap_some())
```

The span is a range of bytes in the text that `file_contents` returns for `path`. In a debug build, `Span::new` panics if the start is after the end. Leave `span` in `TextSource` at `None`. With a value, the other span would start there. `code_actions` and `related_information` are for errors in literals, and `Diagnostic::new` leaves them empty.

An error of `entity_names` or `field_names`, and an error of `entity` or `field` for a name in these lists, is reported once:

- With a location, it is reported there. Without one, it is reported at the value of the plugin in the config.
- A literal that uses the name gets no error of its own.
- Several errors with the same message at the same place are reported as one. That's why a memo can return its error to every function that needs it.

With `"newCheckout": "yes"` in `flags.json`, both `entity` and `field` of the example fail, and the author reads one error:

```text
demos/flags-app/flags.json:1:1: invalid type: string "yes", expected a boolean at line 2 column 22
```

An error of `additions` is also reported once, at its location or at the value of the plugin in the config.

If `entity` or `field` fails for a name that is missing in the list, each use of the name shows the message in place of `is not defined`, and the location of the error is not used. The plugin `graphql` does this for a field of the schema that it doesn't support. The same happens to every error of `field` on a type that is in no list of types, because the compiler doesn't ask for the `field_names` of such a type. If the list itself failed with the same error, the use of the name gets no error.

While the project has an error, the compiler leaves the plugin's generated files unchanged.

### Conflicts and wrong types

The compiler checks the types and fields in the lists. It reports these errors at the value of the plugin in the config:

- Two plugins define the same name. The error is at the plugin that is later in the config.

  ```text
  Field `Root.environment` is defined more than once, by the plugin `flags` and by the plugin `probe`.
  Entity `Flags` is defined more than once, by the plugin `flags` and by the plugin `probe`.
  ```

- The names of two fields on one type differ only in case.

  ```text
  The names of these fields differ only in case: `Root.Environment` by the plugin `probe`, `Root.environment` by the plugin `flags`.
  ```

- A field on every type has the name of a field on one type.

  ```text
  These fields have the same name, and a record can match more than one of them: `Flags.newCheckout` by the plugin `flags`, `T.newCheckout` by the plugin `probe`.
  ```

- A type or a field uses a type that is not defined or has the wrong number of arguments, or it declares a type parameter twice. A field has a type parameter that it does not use, two parameters with the same name, a parameter called `true` or `false`, or a global whose type contains a type parameter. The compiler checks a field in the same way as a `field` of an author.

  ```text
  The plugin `probe` gives the field `Root.probe` the target `Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the field `Root.probe` the target `Array`. Wrong number of type arguments: `Array` takes 1, and this type passes 0.
  The plugin `probe` gives the field `Root.probe` the parameter `a: Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the field `T.probe` the type parameter `T`. The type parameter `T` is declared more than once.
  The plugin `probe` gives the field `Root.probe` the type parameter `U`. The type parameter `U` is declared after the name and is in no parameter type and not after `to`.
  The plugin `probe` gives the field `Root.probe` the parameter `a: Number`. `Root.probe` declares `a` more than once.
  The plugin `probe` gives the field `Root.probe` the parameter `true: String`. Naming variables `true` or `false` is not allowed.
  The plugin `probe` gives the field `T.probe` the parameter `a: T`. `a` has the directive `@global`, so its type cannot contain the type parameter `T`.
  The plugin `probe` gives the entity `One` the key `id: Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the entity `One` the variant `Some(Nope)`. Entity `Nope` is not defined.
  The plugin `probe` gives the entity `One` the payload `Nope`. Entity `Nope` is not defined.
  The plugin `probe` gives the entity `One` the type parameter `T`. The type parameter `T` is declared more than once.
  ```

- An enum with the [`EnumDirectiveSet`](#enumdirectiveset) `Unwrappable` breaks one of these rules: it has one type parameter `T`, it has two variants, exactly one of them has the payload `T`, and the payload of the other one does not contain `T`. The compiler reports only the first rule that the enum breaks, and only if the entity has no other error.

  ```text
  The plugin `probe` gives the entity `Access` the directive `@unwrappable`. Expected one type parameter, found 2.
  The plugin `probe` gives the entity `Access` the directive `@unwrappable`. Expected two variants, found 3.
  The plugin `probe` gives the entity `Access` the directive `@unwrappable`. Expected one variant with the payload `T`, found 0.
  The plugin `probe` gives the entity `Access` the variant `Denied`. Expected a type without `T`, found `Option<T>`.
  ```

If a plugin and a literal define the same name, the definition of the plugin is used and the error is at the literal: ``Field `Root.banner` is defined more than once. The earlier definition is in the plugin `probe`.`` If a plugin defines a built-in type such as `String`, this error is in the generated file `built_ins.iso`.

## Names and types

### Names

Each kind of name has its own Rust type, so that you can't pass one in place of another: `EntityName`, `SelectableName` for a field, `VariableName` for a parameter, `ValueKeyName` for a member of a struct, `VariantName` and `TypeParameterName`. `DescriptionValue` and `StringLiteralValue` are texts of the same form.

```rust
let name: EntityName = "Flags".intern().to();
let text: &'static str = name.lookup();
```

A name is a small key into a table of texts. You can copy it, and a comparison is cheap.

The compiler doesn't check that iso accepts the names of a plugin. If a name is not an identifier, such as the member `dark-mode`, `isograph compile` fails with `` `dark-mode` is not an identifier name. `` A literal can't select a field with such a name.

### `IsoType`

```rust
/// A type everywhere except after `to`, such as the type of a parameter or of a
/// member.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::From, strum::Display)]
pub enum IsoType {
    /// An entity with its type arguments, such as `Option<User>`.
    #[strum(transparent)]
    Entity(EntityType),
    /// A type parameter in scope, such as `T`.
    #[strum(transparent)]
    Parameter(TypeParameterName),
}

pub struct EntityType<TArgument = IsoType> {
    // private
}

impl<TArgument> EntityType<TArgument> {
    pub fn new(name: EntityName, arguments: Vec<TArgument>) -> Self;
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[TArgument];
}
```

`Entity` is a type such as `Flags` or `Option<Pet>`, and `Parameter` is a type parameter such as `T`. `EntityType::new` accepts any number of arguments. If the number is wrong, the compiler reports it later, at the config.

For built-in types, `isograph_compiler` exports `root_type()` and `string_type()`, and `iso_types` has `unit_type()`, `option_type(value)` and `infallible_promise_type(value)`. `isograph_compiler` also exports the names of the built-in types. `STRING`, `NUMBER` and `BOOLEAN` are texts, and `*ARRAY` and `*CELL` are `EntityName`s:

```rust
let boolean = IsoType::Entity(EntityType::new(BOOLEAN.intern().to(), Vec::new()));
let list = IsoType::Entity(EntityType::new(*ARRAY, boolean.wrap_vec()));
```

### `FieldType`

```rust
/// The type after `to` of a field. It is also the type of a selection, because
/// the type arguments of the record can contain a `_`. `FieldType::from` takes
/// an `IsoType`. In a `FieldType<()>`, a `_` is `FieldType::Opaque(())`, and
/// the compiler finds out which `_` of which field it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::From, strum::Display)]
pub enum FieldType<TOpaque = OpaqueType> {
    /// An entity with its type arguments, such as `Option<User>` or
    /// `Option<_>`.
    #[strum(transparent)]
    #[from]
    Entity(EntityType<FieldType<TOpaque>>),
    /// A type parameter in scope, such as `T`.
    #[strum(transparent)]
    #[from]
    Parameter(TypeParameterName),
    /// `_`, a part whose type only TypeScript knows.
    #[strum(to_string = "_")]
    Opaque(TOpaque),
}

/// One `_` in the type of one field. Its type is known to TypeScript, from the
/// function of that field.
pub struct OpaqueType {
    // private
}

impl OpaqueType {
    pub fn field(&self) -> SelectableKey;
    pub fn index(&self) -> usize;
    pub fn arguments(&self) -> &[FieldType];
}
```

`Field::target` is an `Option<FieldType<()>>`, and `field_type` returns a `FieldType`, in which each `_` has its `OpaqueType`. This is the `target` of a field `field Root.panel to Option<_>`:

```rust
let option = EntityType::new(OPTION.intern().to(), FieldType::Opaque(()).wrap_vec());
let target = FieldType::Entity(option);
```

### `Entity`

```rust
/// A type that a plugin defines. Isograph calls every type an entity.
///
/// If a type in it does not exist or has the wrong number of arguments, the
/// error appears at the plugin in the config.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    /// The text that the editor shows when somebody hovers over the type. It is
    /// Markdown, like the text of `@description` in a literal.
    pub description: Option<DescriptionValue>,
    /// The type parameters after the name, such as `T` in
    /// `struct Edge<T> { node: T }`. A type in `body` refers to one of them
    /// with `IsoType::Parameter`.
    pub type_parameters: Vec<TypeParameterName>,
    /// What a value of the type is.
    pub body: EntityBody,
}

/// What a value of a type is. A literal can declare the same four kinds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntityBody {
    /// A type that the plugin writes in TypeScript, such as
    /// `export type Voice = (text: string) => string`. The export has the type,
    /// and it needs as many type parameters as the entity. This is like an
    /// `entity` literal.
    Opaque(PluginExport),
    /// A value of another type under a name of its own, such as
    /// `struct PetId(String)`. The item is the type in the parentheses. The
    /// compiler writes the TypeScript type.
    Wrapper(IsoType),
    /// A record with members, such as `struct Pet { name: String }`. The
    /// compiler writes its TypeScript type.
    Struct(Struct),
    /// One of several variants, such as `enum Mood { Happy, Hungry(Food) }`.
    /// The compiler writes the TypeScript type.
    Enum(Enum),
}
```

This is the enum `Mood` with a description for the type and for one of its variants, as in `enum Mood @description("How a pet feels.") { Happy, Hungry(Food) @description("The pet wants food.") }`:

```rust
fn description(text: &str) -> Option<DescriptionValue> {
    DescriptionValue::from(text.intern()).wrap_some()
}

let happy = Variant {
    payload: None,
    description: None,
};
let hungry = Variant {
    payload: entity_type("Food").wrap_some(),
    description: description("The pet wants food."),
};
Entity {
    description: description("How a pet feels."),
    type_parameters: Vec::new(),
    body: EntityBody::Enum(Enum {
        directive_set: EnumDirectiveSet::None,
        variants: BTreeMap::from([
            ("Happy".intern().to(), happy),
            ("Hungry".intern().to(), hungry),
        ]),
    }),
}
```

`Opaque` corresponds to an [`entity` literal](../fields.md#types-that-typescript-defines). The type `Voice` of the plugin of the tests is one:

```rust
let file = PluginFile::named("voice", TypeScriptArtifact(VOICE.into()));
let body = EntityBody::Opaque(file.export("Voice"));
```

```ts title="src/__isograph/plugins/test/voice.ts"
export type Voice = (text: string) => string;

export const voice: Voice = (text) => `${text.toUpperCase()}!`;
```

The app imports the value `voice` from this file, so the plugin makes it with [`named`](#pluginfile).

The entity and the export need the same number of type parameters. With the parameter `T`, `types.ts` contains `export type Stream<T> = Stream__entity<T>;`, where `Stream__entity` is the export. The compiler doesn't check the number, and `tsc` reports a wrong one.

A type parameter is `IsoType::Parameter`. The plugin of the tests defines `struct SillyPair<T> { first: T, second: T }` this way: its `type_parameters` has `T`, and the type of both members is `IsoType::Parameter("T".intern().to())`. A use of the type passes the argument, as in `EntityType::new("SillyPair".intern().to(), string_type().wrap_vec())`.

### `Struct`

```rust
/// The members of a struct. A selection can read each of them, so a plugin does
/// not define a field for a member.
///
/// Whoever creates a record has to provide all members. For a value that can
/// arrive later, define a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
    /// The member that identifies a record, such as `id: PetId @id`. The
    /// function of each field on the type receives its value as `self`. Without
    /// such a member, the function receives the whole record.
    pub id: Option<(ValueKeyName, Member)>,
    /// The other members.
    pub members: BTreeMap<ValueKeyName, Member>,
}
```

The value of a struct is an object with these members. If a function of the plugin constructs a record, for example in a field with this type as its target, it has to return all of them. [`@id`](../fields.md#what-the-function-receives) is described with the fields.

### `Enum`

```rust
/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enum {
    /// `Unwrappable` is `@unwrappable` in an `enum` literal, such as
    /// `enum Access<T> @unwrappable { Denied(String), Granted(T) }`. An author
    /// can then write `Access* { chart }` for a field `chart` of the type
    /// `Access<String>`. In the object of this selection set, `chart` is a
    /// `String`, and `data` is an `Access<{ … }>` around the object. If `chart`
    /// is a `Denied`, this `Denied` is the value of `data`.
    ///
    /// Such an enum has one type parameter and two variants. The payload of one
    /// variant is the type parameter, and the payload of the other one does not
    /// contain it.
    pub directive_set: EnumDirectiveSet,
    /// The variants by name.
    pub variants: BTreeMap<VariantName, Variant>,
}
```

### `EnumDirectiveSet`

```rust
/// The directives of an `enum` that change what an author can write.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EnumDirectiveSet {
    /// `@unwrappable`. The enum can be an unwrap.
    Unwrappable,
    /// No `@unwrappable`. The enum cannot be an unwrap.
    None,
}
```

This is `enum Access<T> @unwrappable { Denied, Granted(T) }`:

```rust
let type_parameter = "T".intern().to();
let denied = Variant {
    payload: None,
    description: None,
};
let granted = Variant {
    payload: IsoType::Parameter(type_parameter).wrap_some(),
    description: None,
};
Entity {
    description: None,
    type_parameters: type_parameter.wrap_vec(),
    body: EntityBody::Enum(Enum {
        directive_set: EnumDirectiveSet::Unwrappable,
        variants: BTreeMap::from([
            ("Denied".intern().to(), denied),
            ("Granted".intern().to(), granted),
        ]),
    }),
}
```

### `Member` and `Variant`

```rust
/// One member of a struct, such as `name: String`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The type after the colon.
    pub type_: IsoType,
    /// The text that the editor shows when somebody hovers over the member. It
    /// is Markdown, and also the comment of the member in the TypeScript type.
    pub description: Option<DescriptionValue>,
}

/// One variant of an enum, such as `Happy` or `Hungry(Food)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    /// The type in the parentheses, or `None` for a variant without them.
    pub payload: Option<IsoType>,
    /// The text that the editor shows when somebody hovers over the variant. It
    /// is Markdown.
    pub description: Option<DescriptionValue>,
}
```

The value of a wrapper and of an enum has [the TypeScript form](../fields.md#in-typescript) that it has for a type of the project. A variant without a payload still has its `kind`, as in `{ kind: 'Option.None', value: null }`.

### `Field`

```rust
/// A field that a plugin defines. The app selects it like a field that an `iso`
/// literal declares. The name of the field is the argument `name` of
/// `Plugin::field`.
///
/// `field Pet.owner(kind: String) to Owner` has the `parent` `Pet`, one item in
/// `parameters` and the `target` `Owner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The text that the editor shows when somebody hovers over the field. It
    /// is Markdown, like the text of `@description` in a `field` literal.
    pub description: Option<DescriptionValue>,
    /// The type before the dot. For a field on every type, this is a type
    /// parameter, such as `T` in `field<T> T.log`.
    pub parent: IsoType,
    /// The type parameters after the name, such as `U` in
    /// `field<T> T.get<U>(key: U)`. Those of the parent, such as `T`, are not
    /// in this list.
    pub type_parameters: Vec<TypeParameterName>,
    /// The parameters, in the order in which a selection passes the arguments.
    pub parameters: Vec<FieldParameter>,
    /// The type after `to`, such as `Owner` in `field Pet.owner to Owner`. A
    /// selection can select from this type. `FieldType::from` takes an
    /// `IsoType`. `FieldType::Opaque(())` is a `_`, a part of the value whose
    /// type TypeScript takes from the function, as in `to Async<Result<_>>`.
    /// `None` is a field without `to`. Its type is `_`, so its value is what
    /// the function returns. `Cell<Owner>` says that the value is a cell of an
    /// `Owner`. A selection then selects from the `Owner` in the cell.
    pub target: Option<FieldType<()>>,
    /// `Disposable` is `@disposable` in a `field` literal. The function then
    /// returns a pair of the value and a cleanup.
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The function that constructs the value of the field. It receives and
    /// returns the same as the function of a `field` literal with this parent,
    /// `to` and directive. Its `data` is always `null`, because a field of a
    /// plugin has no selection set. Return its file in the same `WithFiles`.
    pub function: PluginExport,
}
```

`parent` can be an instance of a type. `field Option<Pet>.foo` has the parent `Option<Pet>`, although the compiler asked with the owner `Option`. A field on every type has a parent such as `IsoType::Parameter("T".intern().to())`.

The section [The function of a field](#the-function-of-a-field) says what `function` receives and returns.

### `FieldParameter`

```rust
/// One parameter of a field, such as `kind: String` in
/// `field Pet.owner(kind: String)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldParameter {
    /// The function of the field finds the value under this name in
    /// `parameters`.
    pub name: VariableName,
    /// The type after the colon, such as `String`.
    pub type_: IsoType,
    /// `Caller` is a parameter that each selection of the field passes.
    /// `Global` is `@global` in a `field` literal. The app passes such a value
    /// once, in the first argument of an entrypoint.
    pub source: ParameterSource,
    /// The text that the editor shows when somebody hovers over the field or
    /// over an argument for the parameter. It is Markdown.
    pub description: Option<DescriptionValue>,
}

/// Who passes the value of a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterSource {
    /// The selection of the field, or the call of the `fn`.
    Caller,
    /// The app, in the object of globals.
    Global,
}
```

The field `SillyPet.shout(voice: Voice @global)` of the plugin of the tests has a [global](../parameters.md#globals):

```rust
let voice = FieldParameter {
    name: "voice".intern().to(),
    type_: entity_type("Voice"),
    source: ParameterSource::Global,
    description: description("Changes the name of the pet into a shout."),
};
```

If two fields or steps in one `fn` need a global with the same name, it needs the same type in both.

### `SelectableDeclarationDirectiveSet`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable,
    None,
}
```

This type says whether a function also returns a cleanup. Fields and [steps](#pluginstep) both have it.

- `Disposable` is [`@disposable`](../fields.md#fields-with-a-cleanup). The function returns a pair of the value and a cleanup.
- `None` is a function that returns only the value.

### `FieldOwner`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    #[display("every_type")]
    EveryType,
}
```

The owner is the type that a field is on, or `EveryType` for a field that every type has. It has no type arguments, so the owner of a field on `Option<Pet>` is `Entity(Option)`.

## Generated files

### `WithFiles`

```rust
/// Something that a plugin defines, together with the generated files that it
/// needs.
#[derive(PartialEq)]
pub struct WithFiles<T, THostLanguage: HostLanguage> {
    /// The type, the field or the list of steps.
    pub value: T,
    /// The files that `value` points to, and each file of the plugin that these
    /// files import. A file of a type in `entity_names` can be missing, because
    /// it is always written. The compiler does not notice another missing file.
    /// TypeScript then reports that it cannot find the module.
    pub files: Vec<PluginFile<THostLanguage>>,
}
```

If the file of a field is missing in the list, `isograph compile` succeeds and `tsc` reports the import that it can't resolve.

### `PluginFile`

```rust
/// A TypeScript file that the compiler writes into
/// `__isograph/plugins/<plugin>`. The file has the functions of fields and
/// steps, or the type of an `EntityBody::Opaque`.
///
/// Several functions of a plugin can return the same file, and it is written
/// once. Two files with the same name must have the same content. Otherwise the
/// compiler panics. A `/` in a name is a folder. Two names have to differ in
/// more than case, because some file systems do not distinguish them, and the
/// compiler does not check this.
#[derive(Clone, PartialEq)]
pub struct PluginFile<THostLanguage: HostLanguage> {
    name: PluginFileName,
    content: THostLanguage::Artifact,
}

impl<THostLanguage: HostLanguage> PluginFile<THostLanguage> {
    /// Makes a file whose path stays the same when its content changes. Use it
    /// for a file that the app or another file of the plugin imports. In the
    /// plugin `graphql`, `named("store", text)` is
    /// `__isograph/plugins/graphql/store.ts`.
    pub fn named(name: &str, content: THostLanguage::Artifact) -> Self {
        Self {
            name: name.intern().to(),
            content,
        }
    }

    /// Makes a file with a hash of its content in the name. In the plugin
    /// `graphql`, `hashed("requests/PetPage", text)` is
    /// `__isograph/plugins/graphql/requests/PetPage_e7c7e121ea050df0.ts`. Files
    /// with different contents never have the same name, so several functions
    /// can use one prefix.
    ///
    /// Use it for a file that only a field, a type or a step of the plugin
    /// points to. The compiler writes the new path into each import when the
    /// content changes. It does not do that for an import that the app or
    /// another file of the plugin contains.
    pub fn hashed(prefix: &str, content: THostLanguage::Artifact) -> Self {
        let hash = Sha256::digest(content.reference());
        Self::named(format!("{prefix}_{hash:.16x}").as_str(), content)
    }

    /// Points to the export `name` of this file, such as the function of a
    /// field. Return the file as well, in the same `WithFiles`. The compiler
    /// does not read the text of the file, so only TypeScript reports an export
    /// that does not exist.
    pub fn export(&self, name: &str) -> PluginExport {
        PluginExport {
            file: self.name,
            name: name.intern().to(),
        }
    }

    /// The path of the file in the folder of the plugin, without `.ts`.
    pub fn name(&self) -> PluginFileName {
        self.name
    }

    /// The text of the file, as it was passed to `named` or `hashed`.
    pub fn content(&self) -> &THostLanguage::Artifact {
        self.content.reference()
    }
}
```

The path of a file is `__isograph/plugins/<plugin>/<name>.ts`. For `hashed`, the name ends with the first 16 digits of the SHA-256 hash of the content.

The extension is always `.ts`, so the file can't contain JSX.

A file imports another file of the plugin with a relative path and without an extension: `./values` in the same folder, or `../values` from a folder below. For a file directly in the folder of the plugin, `../../types` is the generated `types.ts`. A file can also import packages of the app, such as `@isograph/runtime`.

Two mistakes in a name have an error:

- Two files with the same name and different contents make the compiler panic with ``The plugin `probe` returned two files `same` with different contents.``
- An empty segment of a path, `.` or `..` makes `isograph compile` fail with ``The artifact path `plugins/probe/../x.ts` has an empty, `.` or `..` segment.``

### `PluginExport`

```rust
/// A function or a type in a generated file of the plugin. `PluginFile::export`
/// makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PluginExport {
    file: PluginFileName,
    name: ExportName,
}

impl PluginExport {
    /// The name of the file, as `PluginFile::name` returns it.
    pub fn file(self) -> PluginFileName {
        self.file
    }

    /// The name of the export in the file.
    pub fn name(self) -> ExportName {
        self.name
    }
}
```

`file.export("environment")` is the only way to make one.

The name has to be an identifier. For a step, it also must not be a reserved word. Otherwise `isograph compile` fails with one of these messages:

```text
`dark-mode` is not an identifier name.
`delete` is a reserved word.
`await` is a reserved word in a module.
`eval` cannot name a binding in a module.
```

### `TypeScriptArtifact`

```rust
/// The text of a generated file. If a memo returns the text as an `Arc<str>`,
/// the calls of a function such as `Plugin::field` share it and copy nothing.
///
/// The function of a field constructs the value from an object with three keys.
/// `self` is the ID of the record if the entity has a key with `@id`, and
/// otherwise the record. `data` is `null`, and `parameters` has the value of
/// each parameter under its name. The function returns what the function of a
/// `field` literal with the same target and directives returns, such as
/// `applyDirectly(value)`, or the cell itself if the target starts with `Cell`.
///
/// The function of an added step receives the same object, but `self` is always
/// the record.
///
/// TypeScript reports a file without the export, and a function that returns no
/// pair for a `@disposable` field. If the field has a target other than `_`,
/// it also reports a function that returns no constructed field. If the target
/// starts with `Cell`, it reports a function that returns no cell instead, and
/// only if a `fn` reaches the field. If such a target has no `_`, the other two
/// errors also need a `fn` that reaches the field. TypeScript does not check
/// that the function accepts the object, or any other part of the type of the
/// value.
#[derive(Clone, PartialEq)]
pub struct TypeScriptArtifact(pub Arc<str>);
```

The compiler writes the text as it is and doesn't format it.

To put a value into the code, convert it to JSON, which is also valid TypeScript. `serde_json::Value::from(text)` writes the quotes and escapes the characters that need it. The function `environment_field` in the example does this.

### When files are written and deleted

- The files of a type in `entity_names` are always written.
- The files of a field are written if a literal selects the field.
- The files of `additions` are written for each plan of a `fn`.

The compiler writes `__isograph/sources/built_ins.iso` even when the project has an error, provided the output directory is available. After a successful compilation, it deletes every file in `__isograph` that is not a part of the result. A file with an old hash disappears this way.

## The TypeScript functions

### The function of a field

The function receives one object:

- `self` is the ID of the record if its type has a member with `@id`, and otherwise the record. On `Root` it is `null`.
- `parameters` has the value of each parameter under its name, including the globals.
- `data` is always `null`, because a field of a plugin has no selection set.

What it returns depends on the field, as in a literal:

- With no `target` or with the target `_`, it returns the value.
- With a `target` that starts with `Cell`, such as `Cell<Owner>`, it returns the cell.
- With any other `target`, it returns a constructed field, such as [`applyDirectly(record)`](../fields.md#fields-with-to). `applyDirectly` is for a record that exists already. A field that has to wait for its records returns something else, as in [Fetching data](../external-data-sources.md#a-field-that-leads-to-a-record).
- With `Disposable`, it returns a pair of one of these and a cleanup.

This is the file of the disposable field `log(text: String)` of the plugin of the tests. The field is on every type, so the plugin doesn't know the type of `self`:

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

A field with type parameters has a generic function. For `SillyPet.bring<U>(toy: U)` it is `<U>({ parameters: { toy } }: Input<U>) => toy`.

The plugin writes the type of the input itself, and TypeScript checks only a part of it. It reports an error in a generated file in these cases:

- The file doesn't have the export.
- The function of a `Disposable` field doesn't return a pair.
- The function of a field whose target is not `_` and doesn't start with `Cell` doesn't return a constructed field.
- The function of a field whose target starts with `Cell` doesn't return a cell, and a `fn` reaches the field. If the target has no `_`, the first two errors of such a field also need a `fn` that reaches it.

It doesn't report a function that expects another input than the one it receives, or a value that doesn't have the type of the target, also if the value is in a cell.

### The function of a step

The function of an added step receives the same object with two differences. `self` is always the record and never its ID, and `parameters` has the arguments and the globals of the step.

Without `Disposable`, the compiler ignores what the function returns. With it, the function returns a pair of any value and a cleanup.

### Cleanups

If a field or a step is in the plan of a `fn`, its cleanup runs when the caller runs the cleanup that the `fn` returned. The cleanups run in the opposite order of the steps. For a step in a plan below it, the field that leads to the record decides when the record is cleaned up. This happens at the latest with the cleanup of the `fn`.

Each call of a nested `fn` has a cleanup of its own. If the caller hasn't run it, it runs with the cleanup of the enclosing `fn`.

If a function throws while a `fn` runs, the caller receives no cleanup, and the cleanups of the steps before it don't run.

## Plans

A [plan](../how-isograph-works/generated-artifacts.md#record-plans) is the list of steps that a `fn` runs on one record. If a step leads to records, such as the step of a field with `to`, these records have a plan of their own. A plugin can read all of these plans and add steps to them.

### `LoadablePlanKey`

```rust
/// The key of one plan. Only the plan of a `fn` in a selection set can have
/// captured values. Two `fn`s with the same selection share a plan if they
/// capture the same values, whatever the positions of these values are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadablePlanKey {
    pub selection: RecordPlanKey,
    /// In the order of the `LoadableStep` that has this key.
    captured_values: Vec<CapturedValue>,
}

impl LoadablePlanKey {
    pub fn captured_values(&self) -> &[CapturedValue];
}
```

`additions` receives the key of the plan of a `fn` as `root`. The key doesn't say which `fn` it belongs to, because several of them can share a plan.

`captured_values` is only for a nested `fn`. It has the values that [the enclosing selection set has already](../loadable-fields.md#fields-that-the-page-already-has), so the plan has no steps for them.

To find the entrypoints that have the plan `root`, compare the keys:

```rust
let texts = loadable_literals(db, client)
    .iter()
    .copied()
    .filter(|text| loadable_record_plan_key(db, client, *text).as_ref() == Ok(root))
    .collect::<Vec<LoadableText>>();
```

`loadable_literals` returns the text of each entrypoint, such as `fn() => banner`, and `loadable_record_plan_key` returns the key of its plan. The result is empty if only nested `fn`s have the plan. A function that does this runs again when an entrypoint is added, removed or gets another plan.

`plans_of_fns` also covers the nested `fn`s. For a list of entrypoints, it returns the plan of each of them and of each nested `fn` that they reach. With one entrypoint in the list, you can check whether `root` is one of its plans:

```rust
let reaches_root = plans_of_fns(db, client, std::iter::once(text))?.contains(root);
```

If an entrypoint reaches an error in a literal, its plans can have no end, and `plans_of_fns` then never returns. Leave these entrypoints out with `loadable_has_errors(db, client, text)`. `additions` can call this function, although it can't read the errors themselves.

### `reached_plans`

```rust
/// The plan `root` of a `fn` and each plan that it reaches through its steps,
/// in the order in which they are reached. The plans of the records of equal
/// steps are one entry. The plan of a `fn` in a selection set is a root of its
/// own, so it is not included. The steps of plugins are not included either.
#[memo]
pub fn reached_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<Vec<ReachedPlan>>

/// A plan that a `fn` reaches.
#[derive(Debug, PartialEq, Eq)]
pub struct ReachedPlan {
    pub key: LoadablePlanKey,
    /// For each step, the plan of its records. A plan can reach itself.
    pub nested: Vec<Option<PlanIndex>>,
}

impl ReachedPlan {
    /// Each step with its item of `nested`.
    pub fn steps<'db, TProfile: CompilationProfile>(
        &self,
        db: &'db IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<impl Iterator<Item = (&'db PlanStep, Option<PlanIndex>)>>;
}

/// The index of a plan in the `reached_plans` of a `fn`. The plan of the `fn` has
/// the index 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlanIndex(pub usize);

/// The index of a step in a plan, without the steps of any plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StepIndex(pub usize);
```

`steps` returns the steps of one plan in the order in which they run. The second item is the plan of the records of the step, if it has one.

To visit every plan, loop over the list. If you follow the indexes from plan to plan instead, remember the plans that you've visited, because a plan can lead back to itself. That happens with a component that contains itself.

This loop finds each step of `Root.flags` in all plans of a `fn`, and adds a step after it:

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

No plugin's steps are in the list, not even those of the plugin that asks. The order of the plugins therefore has no effect on what each of them reads.

If two equal steps in different plans lead to records, these records share one entry in the list. A step that you add to this entry runs for the records of both.

### `PlanStep`

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    Layer(LayerStep),
    /// Its value is the object of the selection set.
    SelectionSet(PlanSelectionSet),
    Loadable(LoadableStep),
}

impl PlanStep {
    /// The plan of the records of the step. A `fn` has no such plan.
    pub fn record_plan_key(&self) -> Option<&RecordPlanKey>;

    /// The number of values that the step appends to the values of its plan.
    pub fn value_count(&self) -> usize;
}
```

- `Field` constructs a field or reads a member of a struct.
- `Variant` is `when` in a selection set or an arm of a `match`. Its record is the payload of the variant.
- `Layer` goes into a list, or into a `Cell` that is unwrapped. Its records are the items of the list, or the value in the cell.
- `SelectionSet` makes the object of a selection set that has no field in front of it, as in `fn() => { age }`.
- `Loadable` is a nested `fn`.

When you add steps, use the index that `steps` returns and not `record_plan_key`. `value_count` is 1 for most steps. For a field with `to`, a variant and a layer, it is the number of different selection sets that read the records.

### `ExecutionPlanStep`

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// The key of the record that the function of `field` receives as `self`.
    /// `None` when it receives the record.
    pub self_key: Option<SelectableName>,
    /// One value for each parameter of `field` that is not a global, in order.
    pub arguments: Vec<ArgumentValue<LocalOrGlobal>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanData>,
    pub target: ExecutionPlanStepTarget,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ExecutionPlanStepTarget {
    Opaque,
    To(RecordPlanKey),
}
```

- `field` is the field that the step constructs.
- `self_key` is the member with `@id`.
- `arguments` has neither names nor globals. [`received_values`](#functions-that-read-the-project) returns the values with both.
- `data` is the selection set of the field itself, with the position of each value. [`PlanData`](#plandata) also says what the unwraps in the selection set remove.
- `target` is `Opaque` for a field whose type is `_`, such as a field without `to`. It is `To` with the plan of the records for every other field.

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

This is a field together with its parent. `SelectableKey::bare("Root".intern().to(), "flags".intern().to())` is the field `flags` on `Root`. `bare` is only for a parent without type arguments. For a field on a type such as `Option<Pet>`, compare `entity()` and `selectable`.

### `VariantStep`

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VariantStep {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: RecordPlanKey,
}
```

`when Some` on an `Option` has the entity `Option` and the variant `Some`. The steps of `nested` run only if the record is this variant.

### `LayerStep`

```rust
/// The record of its plan is a cell or a list. `nested` is the plan of each
/// value in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LayerStep {
    pub layer: OutsideLayer,
    pub nested: RecordPlanKey,
}

/// A layer that braces go into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OutsideLayer {
    Cell,
    Array,
}

impl OutsideLayer {
    pub fn of_entity(entity: EntityName) -> Option<Self>;
}
```

With `Cell* { favoritePet { name } }` and `field Root.favoritePet to Cell<Pet>`, the record of the step `favoritePet` is the cell. The only step of its plan is a `Layer`, whose record is the pet, and the plan of this record has the step `name`. The steps of `nested` run on the first value of the cell and again on each later one. For a list, they run on each item.

### `LoadableStep`

```rust
/// The value of the step is a function that runs the plan of `selection` on the
/// record of the step. The variables of that plan are `captured_variables`,
/// then the arguments of the call. Its first values are `captured_values`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadableStep {
    /// It has one selection set with one item.
    pub selection: RecordPlanKey,
    pub captured_variables: Vec<PlanVariable>,
    /// Each value once, in the order of `FieldValue`, with its position in the
    /// plan of the step.
    captured_values: Vec<(CapturedValue, ValueIndex)>,
}

impl LoadableStep {
    pub fn captured_values(&self) -> &[(CapturedValue, ValueIndex)];
    pub fn plan_key(&self) -> LoadablePlanKey;
}
```

This is the step of a nested `fn`. The plan of the nested `fn` is missing in the `reached_plans` of the enclosing `fn`, because it runs later and has a cleanup of its own. The compiler calls `additions` for it separately, with `plan_key()` as `root`.

You can read the plan of a nested `fn` while you handle the enclosing one, with `reached_plans(db, client, step.plan_key())`. You can't add steps to it from there, because an `Addition` always refers to the plans of `root`.

`captured_variables` are the variables of the enclosing `fn` that the nested one uses.

### `NestedPlan`

```rust
/// Each reader of `key` gets one projection into the values computed for this
/// record.
#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: LoadablePlanKey,
) -> DiagnosticResult<NestedPlan>

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanReader>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<PlanStep>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanReader {
    WholeRecord,
    Fields(PlanData),
    Match(MatchProjection),
    /// It returns the value at this position, which a `LayerStep` appends.
    Layer(ValueIndex),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchProjection {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ValueIndex>,
}

/// A map from the alias of each selection to the position of its value.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanSelectionSet(pub BTreeMap<SelectionName, ValueIndex>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValueIndex(pub usize);
```

`nested_record_plan` returns one plan for its key. Most plugins don't need it, because `ReachedPlan::steps` calls it. A `RecordPlanKey` becomes a `LoadablePlanKey` with `.to()`.

`selection_sets` says what the readers of the records receive. A reader is a selection set, a `match`, a layer with a reader for each value in it, or a selection without a selection set, which receives the whole record. `ValueIndex` is the position of a value among the values of the steps. In the plan of a nested `fn`, the captured values are first.

`RecordPlanKey::readers()` returns the readers as `RecordPlanReader`, which has the variants `WholeRecord`, `Fields`, `Match` and `Layer`.

### `PlanData`

```rust
/// What the function of a step receives as `data`, or what a reader returns.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    /// Where the unwraps remove layers in the object of `selection_set`.
    pub layers: Option<PlanLayers>,
}

/// `Cell`, or an enum with `@unwrappable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LayerType {
    Cell,
    Enum(EnumLayerType),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnumLayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter.
    pub variant: VariantName,
    /// The other variant, if its payload is an `InfalliblePromise<Unit>`.
    pub promise_variant: Option<VariantName>,
}

/// Where the removed layers are in one value.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanLayers {
    /// The value is a layer that an unwrap removes.
    Removed(RemovedLayer),
    /// The value is of an enum that stays.
    Variants(PlanVariants),
    /// The value is the object of a selection set, with one item for each
    /// alias. `None` for a value that stays as it is.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is of a selection with unwraps before it, or of the selection
    /// set of a declaration with unwraps.
    Unwrapped(UnwrappedLayers),
    /// The value is a list, and each item has these layers.
    List(Box<PlanLayers>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnwrappedLayers {
    /// In written order.
    pub unwraps: Vec<LayerType>,
    /// For the value that the unwraps stand before.
    pub payload: Option<Box<PlanLayers>>,
}

/// A `Cell` or an enum that is no longer in the value of a field.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RemovedLayer {
    pub removed_by: UnwrapPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

/// The place of an unwrap. Of two unwraps around one selection, the one that is
/// written first is less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnwrapPosition {
    /// Counts the `PlanLayers::Unwrapped` from the declaration or the nested
    /// `fn` inwards.
    pub unwrapped: usize,
    /// The index in the `unwraps` of that `UnwrappedLayers`.
    pub index: usize,
}

/// Where the removed layers are in the payloads of an enum that stays.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload does not stay as it is.
    pub arms: BTreeMap<VariantName, PlanLayers>,
}
```

With `Pet.name` of the type `Cell<Async<String>>`, the selection `Cell* Async* name` has an `Unwrapped` with the `unwraps` `Cell` and `Async` with the variant `Ready` and the `promise_variant` `Pending`. Its `payload` is a `Removed` with the index 0, whose `payload` is a `Removed` with the index 1. For `=> Cell* Async* { name }`, the `payload` of the `Unwrapped` is an `Object` with these two `Removed` at `name`.

A selection inside braces has no `layers` of its own. What its unwraps remove is in the `layers` of the nearest declaration or nested `fn` around it. A nested `fn` has its `layers` in the reader of its plan.

### `ArgumentValue`

```rust
/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    /// The entity of the declared payload. `None` for a type parameter, so
    /// `Box<T>(T)` applied to `String` differs from a wrapper declared with
    /// `String`.
    pub declared_payload: Option<EntityName>,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

/// What a variable of a declaration is in a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LocalOrGlobal {
    Local(PlanVariable),
    /// The value that the app passes under this name where it starts the page.
    Global(VariableName),
}

/// A position in the arguments of the loadable whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);
```

This is the value of an argument in a plan. An added step also passes such values to its function.

The compiler has already replaced the parameters of the fields between the `fn` and the step, so the only variables left are those of the `fn`:

- `Local(PlanVariable(0))` is the first variable of the `fn`. The variables of an entrypoint are its parameters. Those of a nested `fn` are the `captured_variables`, followed by its own parameters.
- `Global(name)` is a global. `global_value(name)` makes a pair of the name and this value.

The other variants are the values of a literal:

- `String` is `ArgumentValue::String("production".intern().to())`.
- `Number` has a `FiniteNumber`. `finite_number(NumberValue("12".intern().to()))` makes one. If the number is too large, it returns the text ``This number has no finite value as a `Number`.`` as an error. `finite_number` is in `iso_value_check`, and `NumberValue` is in `isograph_parser`.
- `Boolean` is the enum `Boolean::{True, False}` of `isograph_parser`.
- `Object` is a struct with members, `Wrapper` is a wrapper such as `PetId("p1")`, and `Variant` is a variant of an enum. The function receives them in [the TypeScript form](../fields.md#in-typescript) of the type.

An added step can copy an argument of another step, for example the ID in `pet(id)`. The `Local` variables mean the same in every plan of one `root`.

### `Addition`

```rust
/// Puts a new step at one place in a plan. `Plugin::additions` returns a list
/// of them.
///
/// A new step does not change what the rest of the app receives. The other
/// steps get the same values as without it, and the `fn` returns the same
/// value.
///
/// If several steps have the same `plan` and `index`, those of the first plugin
/// in the list of `isograph_cli::run` run first. The steps of one plugin run in
/// the order in which `Plugin::additions` returns them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition {
    /// The plan that gets the step, as a position in the list that
    /// `reached_plans` returns for `root`. `PlanIndex(0)` is the plan of the
    /// `fn` itself. The compiler ignores a step for a plan that is not in the
    /// list.
    pub plan: PlanIndex,
    /// The new step runs before the step at this position, so `StepIndex(0)` is
    /// the start of the plan. If there is no step at this position, the new
    /// step runs last. The positions do not count added steps.
    pub index: StepIndex,
    /// What runs at this place.
    pub step: PluginStep,
}
```

To add a step at the end of a plan, use `StepIndex(reached.nested.len())`. Since the positions don't count added steps, you never have to correct them for the steps that you've added before.

A step in the plan of the `fn` runs once for each call of the `fn`. A step in a plan below it runs once for each record. If a field constructs its records only when its data has arrived, the step runs at that time.

An added step can be the last one of a `fn`. The `fn` still returns its own value, because the compiler then adds a step that returns it.

### `PluginStep`

```rust
/// A step that calls a function in a generated file of the plugin. The step
/// runs for each record that its plan runs on.
///
/// The function receives one object. Its `self` is the record, even if the type
/// of the record has an `@id`, and its `parameters` has the values of
/// `arguments` and `globals`. Neither the compiler nor TypeScript checks that
/// the function fits these values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginStep {
    /// The function to call. Return its file from `Plugin::additions` too.
    pub function: PluginExport,
    /// `Disposable` means that the function returns a pair of a value and a
    /// cleanup, like the function of a field with `@disposable`. With `None`,
    /// the compiler ignores what the function returns.
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The values that the function finds in `parameters`, by name. A value can
    /// be written here, or it can be copied from an argument of another step in
    /// a plan of the same `fn`, such as the ID in `pet(id)`.
    ///
    /// If a value contains a global, add this global to `globals`. You can
    /// leave it out only if a field in the same `fn` already needs it.
    pub arguments: BTreeMap<VariableName, ArgumentValue<LocalOrGlobal>>,
    /// Values that the app has to pass, by name and with their types, such as a
    /// function that sends requests. The app passes them in the first argument
    /// of each entrypoint that runs the step, and of each entrypoint with a
    /// nested `fn` that runs it. The function finds them in `parameters`.
    ///
    /// Within one `fn`, a global has the same type everywhere. Otherwise
    /// `isograph compile` fails. The compiler does not check that the type
    /// exists.
    pub globals: BTreeMap<VariableName, IsoType>,
}
```

The plugin `graphql` uses all of these fields. Its step sends the request of a page, so it runs first. It returns a cleanup, and it needs two globals that the app passes:

```rust
let step = PluginStep {
    function,
    directive_set: SelectableDeclarationDirectiveSet::Disposable,
    arguments: BTreeMap::from([("variables".intern().to(), ArgumentValue::List(variables))]),
    globals: [("graphqlStore", STORE), ("graphqlFetch", FETCH)]
        .into_iter()
        .map(|(name, type_)| {
            let type_ = entity_type(type_.intern().to(), Vec::new());
            (name.intern().to(), type_)
        })
        .collect(),
};
Addition {
    plan: PlanIndex(0),
    index: StepIndex(0),
    step,
}
```

If an argument and a global have the same name, the function receives the global.

If the app doesn't pass a global that a step needs, TypeScript reports an error at the call. The editor shows the globals when you hover over the entrypoint, unless its literal or a field that it reaches has an error:

```text
The plugin `silly` needs the global `cache: String`.
```

These mistakes are possible:

- Two steps or fields in one `fn` need a global with the same name and different types. `isograph compile` fails with ``The global `x` has more than one type in this page.``
- The type of a global is not defined. The compiler doesn't check this, and `tsc` reports that `types.ts` has no such export.
- An argument contains a `Global` that is missing in `globals`. If no field in the `fn` needs this global either, the app is never asked for it, and the function receives `undefined`.

## Functions that read the project

These functions of `isograph_compiler` are useful in a plugin. The first argument is always the database. A function with `#[memo]` returns a reference to its stored result.

### `plugin_file` and `file_contents`

```rust
/// Converts a path that `Plugin::files` returned into the path that
/// `file_contents` takes. Pass exactly the same path, such as the one in the
/// config.
///
/// This function panics if the database cannot have the path. That does not
/// happen for a path that `Plugin::files` returned, because the compiler then
/// reports an error in the config and calls no other function of the plugin.
pub fn plugin_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    file: &Path,
) -> RelativePathToSourceFile

/// Returns the text of `path` as `client` reads it.
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String>
```

The message of the panic in `plugin_file` starts with ``A plugin cannot read `<file>`, because``.

`file_contents` returns `None` if the file doesn't exist or can't be read. It also returns `None` for a file that is neither a source file nor one of the files of a plugin.

### Types

```rust
#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName>

/// The names of the keys or variants, and which variants have a payload. `Err`
/// when nothing that parsed follows `struct` or `enum`.
#[memo]
pub fn entity_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<ConstructorShape, MissingBody>>

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorShape {
    Opaque,
    Wrapper,
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<()>>),
}

/// The names that the definition gives to the type parameters. `None` when the
/// entity is not defined or its type parameters did not parse.
pub fn named_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<&Slice<TypeParameterName>>
```

`entity_names` returns the names of all types: those of the project, of the plugins and of the compiler. `field` and `field_names` can call all three functions. `entity` and `Plugin::entity_names` can call none of them.

`entity_body` returns `None` if the type is not defined. Its result uses `iso_value_check::{ConstructorShape, MemberNames}` and `isograph_parser::MissingBody`. `Record` is a struct with members. `MemberNames` is `Complete` or `Incomplete`, each with a map, and `Incomplete` means that a part of the literal did not parse. `parsed()` returns the map in both cases.

### Fields

```rust
/// The type after `to`, or the type of the member, as it is declared. The type
/// of a field without `to` is `_`. `Err` when the type has an error, and when no
/// definition has this key.
#[memo]
pub fn field_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<FieldType>

/// The type of what a selection of `field` leads to, as it is declared. `None`
/// when the type of the field is `_`. `Some(Err(_))` when the type has an
/// error, and when no definition has this key.
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<&DiagnosticResult<FieldType>>

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet>

/// The value of each parameter of `field`, in the order of the declaration.
/// `arguments` are those of a selection, which has none for a global.
pub fn received_values<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: &[ArgumentValue<LocalOrGlobal>],
) -> DiagnosticResult<Vec<(VariableName, ArgumentValue<LocalOrGlobal>)>>

pub fn global_value(name: VariableName) -> (VariableName, ArgumentValue<LocalOrGlobal>)

/// The location of each definition, the first one first. A definition in a
/// plugin that does not return its location has none.
pub fn selectable_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = DefinitionLocation>
```

`field` and `field_names` must not call the functions that take a `SelectableKey`, because these look up a field.

`received_values` is for `additions`. Pass it the `field` and the `arguments` of an `ExecutionPlanStep`. It returns the name and the value of each parameter, including the globals. It fails with ``Field `Root.Page` is not defined.`` or ``Wrong number of arguments for `…`. Expected n, got m.``

### Entrypoints

```rust
/// Each text of a top-level `fn`.
#[memo]
pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<LoadableText>

/// The key of the plan that a loadable runs on the value of `Root`. The last
/// value of that plan's steps is the value of the selection.
#[memo]
pub fn loadable_record_plan_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<LoadablePlanKey>

/// The plan of each of `literals` and of each nested `fn` that they reach,
/// once. The plans can have no end if `loadable_has_errors`.
pub fn plans_of_fns<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literals: impl Iterator<Item = LoadableText>,
) -> DiagnosticResult<IndexSet<LoadablePlanKey>>

/// Whether the literal of the top-level `fn` `text`, or of a field that it
/// reaches, has an error. If none has one, the plans of the `fn` have an end.
/// The errors of a `fn` in a file that is not a source file are not included.
#[memo]
pub fn loadable_has_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> bool
```

`LoadableText` is the text of an entrypoint. It is in `common_lang_types`. [`LoadablePlanKey`](#loadableplankey) has examples.

## All entrypoints of an app

Some plugins need to know all entrypoints at once. An example is a file with every GraphQL query of the app, from which a server learns which queries it accepts (trusted documents). Other examples are a list of the permissions that each page needs, and a file with all SQL queries.

The API has no good way to do this yet, and it needs one:

- The compiler calls `additions` for one `fn` at a time. A call does not receive the other ones.
- A plugin cannot collect a value from each call in a variable of its own. The compiler stores the result of `additions` and does not call it again for a `fn` that did not change. After an edit of one page, the variable would miss the values of all other pages.
- No function of the trait returns a file for the whole project. A file always belongs to a type, to a field or to a call of `additions`.

Until then, a plugin can find all entrypoints itself with [`loadable_literals`](#loadableplankey), and return the same file with the same content from each call of `additions`. This has three disadvantages. Each change of any `fn` runs `additions` again for all of them. The file does not exist in a project without an entrypoint. The plugin also has to leave out the entrypoints with errors before it asks `plans_of_fns` for the nested `fn`s.

## What a plugin cannot do

An author can write these things in iso, and a plugin has no way to define them yet. Each of them is a missing feature of the API:

- A field can't have a selection set, so `data` is always `null`. Its function can still read the members of the record if the type has no `@id`.
- One plugin can't define several fields with the same name on different instances of a type, such as `Edge<String>.node` and `Edge<Number>.node`.

These are limits of what plugins are for, or of how the compiler calls them:

- A plugin can't be loaded at run time or from a package.
- It can't add syntax, a directive or a command, and it can't change the runtime.
- It can't change or remove a type, a field or a step that something else defines.
- It can't add steps to the plans of a nested `fn` from the call for the enclosing one.
- `additions` doesn't receive the `fn`s that have the plan. A plugin can [find them](#loadableplankey).
- An added step can't pass a value to other steps. A step and a field of the plugin can share a value only through a global of the app or through a variable in a generated file.
- Only `additions` can report an error at a literal of its choice. `entity` and `field` must not look up where a field is defined, and `errors` is for the files of the plugin. An error of `field` for a name that is missing in `field_names` is shown wherever the name is used.
- It can't write a file outside its folder in `__isograph/plugins`, or a file with another extension than `.ts`.
- It can't choose its files from the content of another file.
- It can't give a location for a variant.
- It doesn't receive the unsaved text of a file such as `flags.json` or `schema.graphql`, because the extensions for VS Code and Zed send only the languages of source files. Its answers follow the file on disk.
- It doesn't take part in a rename. The editor refuses to rename a type or a field that a plugin defines. If you rename a type of the project on which a plugin defines a field, the rename succeeds and the plugin still answers for the old name.
