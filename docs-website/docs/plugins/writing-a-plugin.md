# Writing a plugin

A plugin of the compiler defines types and fields that no `iso` literal declares. It can read files, such as a schema, and it writes the TypeScript code of its fields. The app selects these fields like all others. The plugin [`graphql`](../isograph-config.md#the-plugin-graphql) makes types, fields and requests from a GraphQL schema in this way.

A plugin can do four things:

- It defines types: a struct, an enum, or an opaque type whose TypeScript type it writes.
- It defines fields, with and without `to`.
- It adds steps to the plan of a `fn`, for example a step that sends a request before the fields are constructed.
- It reports errors in the files that it reads.

A plugin is Rust code that is a part of the compiler. It runs only while the compiler runs, on your computer or in CI. The compiler trusts it. A plugin that panics stops the compiler. A plugin does not change the runtime or React. In the browser, only the TypeScript code that it generated runs.

This page builds a small plugin step by step. [The plugin API](./plugin-api.md) describes every function and type.

## You build the compiler yourself

The compiler does not load plugins at run time, and there is no package or key in the config that adds one. The list of plugins is an argument of the function that starts the compiler. So a project with its own plugin needs its own build of the compiler:

1. Get the repository of Isograph.
2. Add a crate with the plugin.
3. Add a crate with a program that starts the compiler with the plugin.
4. Build this program, and use it in place of `isograph` in the terminal, in CI and in the editor.

The app has to be in the same repository for now, because [the npm packages of i2 are not published](../quickstart.md#get-the-repository).

### Get the repository

You need Git, the latest stable version of Rust from [rustup](https://rustup.rs/), Node 24.12.0 and pnpm 10.15.0. [The quickstart](../quickstart.md#get-the-repository) has the details. The code is on the branch `i2`:

```sh
git clone --branch i2 https://github.com/isographlabs/isograph.git
cd isograph
pnpm install
```

### Create the crate of the plugin

Every folder in `crates` is a member of the Cargo workspace, so the root `Cargo.toml` does not change. The plugin of this page is in the crate `flags_plugin`:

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

The first step of the plugin does not use all of these crates. The later steps do. `pico` and `tracing` are not in a `use` line, but the code that `#[memo]` generates needs them.

### Create the program

The crate `flags_cli` has only a `main` function. It passes the plugins to `isograph_cli::run`:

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

`TypeScript` tells the compiler which host language it generates. The list can have several plugins. For example, `&[&GraphQLPlugin, &FlagsPlugin]` with the crate `graphql_plugin` is a compiler with both.

## Step 1: a field

The first version of the plugin defines the field `Root.environment`. Its value comes from the config.

```rust title="crates/flags_plugin/src/lib.rs"
use common_lang_types::{DescriptionValue, DiagnosticResult, SelectableName};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, EmptyDirectiveSet, Field, FieldOwner, IsographDb, Plugin,
    PluginFile, SelectableDeclarationDirectiveSet, WithFiles, root_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

#[derive(Debug)]
pub struct FlagsPlugin;

#[derive(Deserialize)]
pub struct FlagsConfig {
    environment: String,
}

impl Plugin<TypeScriptHostLanguage> for FlagsPlugin {
    const NAME: &'static str = "flags";

    type Config = FlagsConfig;

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &FlagsConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        match (entity.lookup(), name.lookup()) {
            ("Root", "environment") => environment_field(config).wrap_some(),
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
            FieldOwner::Entity(entity) if entity.lookup() == "Root" => &["environment"],
            FieldOwner::Entity(_) | FieldOwner::EveryType => &[],
        };
        let names = names.iter().map(|name| name.intern().to());
        names.collect::<Vec<_>>().wrap_ok()
    }
}

fn environment_field(config: &FlagsConfig) -> WithFiles<Field, TypeScriptHostLanguage> {
    let value = serde_json::Value::from(config.environment.as_str());
    let text = format!("export const environment = () => {value};\n");
    let file = PluginFile::hashed("environment", TypeScriptArtifact(text));
    let field = Field {
        description: "The environment that this app is built for."
            .intern()
            .to::<DescriptionValue>()
            .wrap_some(),
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: None,
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
        function: file.export("environment"),
    };
    WithFiles {
        value: field,
        files: file.wrap_vec(),
    }
}
```

These are the parts:

- `NAME` is the key of the plugin in the config.
- `Config` is the type of the value under this key. The compiler reads it with `serde`.
- `field` gets an owner and a name, and returns the field with this name or `None`. The compiler asks every plugin about every field that a literal selects.
- `field_names` returns the names for which `field` returns a field. Completion and the search for conflicts and errors use this list.
- `Field` says what the compiler has to know about the field. `parent` is the type that has it. `target` is `None`, so this is a field without `to`. `function` points to the TypeScript function that constructs the value.
- `PluginFile::hashed` is a file that the compiler writes. Its name contains a hash of its content. The field and its files are returned together in a `WithFiles`.

The names in this API are not strings. `"environment".intern().to()` makes one, and `name.lookup()` returns its text. `wrap_ok()`, `wrap_some()` and `wrap_vec()` are other ways to write `Ok(…)`, `Some(…)` and `vec![…]`. They come from the trait `Postfix` of the crate `prelude`.

### Build it

```sh
cargo build --bin isograph-flags
```

The program is `target/debug/isograph-flags`. It has all [commands](../workflow.md#commands) of `isograph`.

### Use it in a project

[The quickstart](../quickstart.md#start-a-project-of-your-own) shows how to create a project in the folder `demos`. The one of this page is `demos/flags-app`. Two files of it refer to the plugin:

- In `package.json`, the script `iso` is `../../target/debug/isograph-flags`.
- The config turns the plugin on. A plugin without a key in `plugins` is off.

```json title="demos/flags-app/isograph.config.json"
{
  "source_files": ["src/**/*.iso", "src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "flags": { "environment": "production" }
  }
}
```

The app selects the field and does not declare it:

```ts title="demos/flags-app/src/page.ts"
import { iso } from './__isograph/iso';

export const banner = iso(`
  field Root.banner {
    environment
  }
`)(({ data }) => {
  const { environment } = data.getUnsafe();
  return `This is ${environment}.`;
});

export const loadBanner = iso(`fn() => banner`);
```

This command compiles the project:

```sh
target/debug/isograph-flags compile --config demos/flags-app/isograph.config.json
```

The compiler wrote the file of the plugin into the generated files. The plan of ``iso(`fn() => banner`)`` imports the function from it, and TypeScript knows that `environment` is a string.

<!-- prettier-ignore -->
```ts title="demos/flags-app/src/__isograph/plugins/flags/environment_e61a9b5c6faf72bc.ts"
export const environment = () => "production";
```

`loadBanner({})` returns a pair of the text `This is production.` and a cleanup.

### After a change of the plugin

Build the program again, and restart the daemon, because the running one still has the old plugin:

```sh
cargo build --bin isograph-flags
target/debug/isograph-flags restart --config demos/flags-app/isograph.config.json
```

If you forget the restart, the next command reports that the daemon is from another build. A change of the config needs no restart.

### Use it in the editor

An editor runs the same program as its language server. With the program `isograph`, the editor would report ``This compiler has no plugin `flags`.``

- In VS Code, set `isograph.pathToIsograph` in the settings of the workspace to the absolute path of `target/debug/isograph-flags`. After a new build, run `Developer: Reload Window`. [The development workflow](../development-workflow.md#the-vs-code-extension) explains how to run the extension.
- In Zed, set `lsp.isograph.binary.path` to the same path and `lsp.isograph.binary.arguments` to `["lsp"]`. [The README of the extension](https://github.com/isographlabs/isograph/blob/i2/zed-extension/README.md) has an example.

Hover on `environment` now shows its description, and completion in `Root` contains it.

## Step 2: a type from a file

From here on, the page shows only the code that is new. A function of the trait goes into the `impl` block, and the others stand next to it. [The end of the page](#the-whole-plugin) has the whole file with its imports.

The next version reads the flags of the app from a JSON file:

```json title="demos/flags-app/flags.json"
{
  "newCheckout": true,
  "darkMode": false
}
```

The path of the file is in the config:

```json title="demos/flags-app/isograph.config.json"
{
  "source_files": ["src/**/*.iso", "src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "flags": { "environment": "production", "file": "flags.json" }
  }
}
```

`FlagsConfig` gets the key, and the function `files` tells the compiler about the file. The compiler reads it, and reads it again after each change. A plugin does not open files itself.

```rust
#[derive(Deserialize)]
pub struct FlagsConfig {
    environment: String,
    file: PathBuf,
}
```

```rust
fn files(config: &FlagsConfig) -> DiagnosticResult<Vec<PathBuf>> {
    config.file.clone().wrap_vec().wrap_ok()
}
```

A function with `#[memo]` parses the text. [Pico](../design-docs/pico.md) keeps its result, so all functions that need the flags share one parse of the file.

```rust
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
```

If the file is not valid, `flags` returns an error with a location. Each function that uses it passes this error on with `?`. The compiler reports it once.

`entity` and `entity_names` define the type `Flags`, a struct with one member for each key of the file:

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

fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    _: &IsographDb<TProfile>,
    _: ClientId,
    _: &FlagsConfig,
) -> DiagnosticResult<Vec<EntityName>> {
    "Flags".intern().to::<EntityName>().wrap_vec().wrap_ok()
}
```

```rust
fn entity_type(name: &str) -> IsoType {
    IsoType::Entity(EntityType::new(name.intern().to(), Vec::new()))
}
```

The app can now declare its own fields on `Flags`:

```ts title="demos/flags-app/src/checkoutUrl.ts"
import { iso } from './__isograph/iso';

export const checkoutUrl = iso(`
  field Flags.checkoutUrl {
    newCheckout
  }
`)(({ data }) => {
  const { newCheckout } = data.getUnsafe();
  return newCheckout ? '/new-checkout' : '/checkout';
});
```

The compiler writes the type into `types.ts`. A struct needs no file of the plugin.

```ts title="demos/flags-app/src/__isograph/types.ts"
export type Flags = {
  readonly darkMode: boolean;
  readonly newCheckout: boolean;
} & {
  readonly [nominal]: readonly ['Flags'];
};
```

With `"newCheckout": "yes"` in the file, `isograph-flags errors` prints this:

```text
demos/flags-app/flags.json:1:1: invalid type: string "yes", expected a boolean at line 2 column 22
{
^
  "newCheckout": "yes",
^^^^^^^^^^^^^^^^^^^^^^^
  "darkMode": false
^^^^^^^^^^^^^^^^^^^
}
^

1 error
```

If the file does not exist, the compiler reports that itself. This is why `flags` returns an empty map in this case, and no error.

## Step 3: a field that leads to the type

Nothing leads to a record of the type `Flags` yet. This step adds `field Root.flags to Flags`. The match in `field` gets one more line. `field` now uses `db` and `client`, so their parameters get names.

```rust
("Root", "flags") => flags_field(db, client, config)?.wrap_some(),
```

The list in `field_names` gets the name too:

```rust
FieldOwner::Entity(entity) if entity.lookup() == "Root" => &["environment", "flags"],
```

`flags_field` returns the field with two files:

```rust
fn flags_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &FlagsConfig,
) -> DiagnosticResult<WithFiles<Field, TypeScriptHostLanguage>> {
    let path = plugin_file(db, config.file.as_path());
    let values = serde_json::json!(flags(db, client, path).clone_err()?);
    let text = format!("export const values = {values:#};\n");
    let values_file = PluginFile::named("values", TypeScriptArtifact(text));
    let file = PluginFile::hashed("flags", TypeScriptArtifact(FLAGS.to_owned()));
    let field = Field {
        description: None,
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: entity_type("Flags").wrap_some(),
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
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
```

- `target` is the type after `to`.
- The function of a field with `to` returns what the function of such a field in a literal returns. Here that is [`applyDirectly(value)`](../fields.md#fields-with-to), because the record exists already. The function of a field that has to wait for its records returns something else, as in [Fetching data](../external-data-sources.md#a-field-that-leads-to-a-record).
- `PluginFile::named` makes a file without a hash in its name. The other file imports it, so its path must not change with its content.

These are the two generated files:

```ts title="demos/flags-app/src/__isograph/plugins/flags/flags_f5bc174b14ffa1cb.ts"
import { applyDirectly } from '@isograph/runtime';
import { values } from './values';

export const flags = () => applyDirectly(values);
```

<!-- prettier-ignore -->
```ts title="demos/flags-app/src/__isograph/plugins/flags/values.ts"
export const values = {
  "darkMode": false,
  "newCheckout": true
};
```

The app selects the field with a selection set. `checkoutUrl` is the field that the app declares on the type of the plugin:

```ts title="demos/flags-app/src/page.ts"
import { iso } from './__isograph/iso';

export const banner = iso(`
  field Root.banner {
    environment
    flags {
      checkoutUrl
    }
  }
`)(({ data }) => {
  const { environment, flags } = data.getUnsafe();
  return `This is ${environment}. The checkout is at ${flags.checkoutUrl}.`;
});

export const loadBanner = iso(`fn() => banner`);
```

The text is now `This is production. The checkout is at /new-checkout.`

## Step 4: an added step

A `fn` runs a [plan](../how-isograph-works/generated-artifacts.md#record-plans), which is a list of steps. Most steps construct one field. A plugin can read this list and add steps of its own. This plugin adds a step that writes a line to the console after each step that constructs `Root.flags`:

```rust
fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &FlagsConfig,
    root: &LoadablePlanKey,
) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
    let flags = SelectableKey::bare("Root".intern().to(), "flags".intern().to());
    let file = PluginFile::hashed("log_read", TypeScriptArtifact(LOG_READ.to_owned()));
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
```

```rust
fn log_read_step(config: &FlagsConfig, file: &PluginFile<TypeScriptHostLanguage>) -> PluginStep {
    let environment = ArgumentValue::String(config.environment.as_str().intern().to());
    PluginStep {
        function: file.export("logRead"),
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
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
```

- The compiler calls `additions` for each plan of a `fn`. `root` is the key of this plan.
- `reached_plans` returns the plan of the `fn` and every plan below it, such as the one for the records of `Root.flags`. `steps` returns the steps of one plan.
- An `Addition` says where the new step goes. `plan` is a position in the list of `reached_plans`. The new step runs before the step at `index`, so `index + 1` is the place after the step that was found.
- `arguments` are values that the function receives in `parameters`.

The app does not change. Its plan has one more step, between `Root.flags` and `Root.banner`:

```ts title="demos/flags-app/src/__isograph/loadables/0f9ce83b41071232/loadable.ts"
// …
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
    [
      'environment',
      {
        kind: 'Literal',
        value: 'production',
      },
    ],
  ],
  data: null,
},
// …
```

A call of `loadBanner({})` writes `read the flags of production` to the console.

An added step can also return a cleanup, and it can need a [global](../parameters.md#globals) that the app passes. [The reference](./plugin-api.md#pluginstep) describes both. The plugin `graphql` uses such a step to send one request for each `fn`.

## How a plugin stays fast

After each edit, the compiler runs only the functions whose input has changed. A plugin takes part in this, because the compiler keeps the result of each of its functions for each name. Three rules follow:

- A function answers for one name. `entity` returns the entity that it was asked for, and does not make a list of all entities and pick one.
- Work that several answers need is in a function with `#[memo]`, such as `flags` above. Each memo returns as little as its callers need. In a plugin with a large file, a memo for each definition of the file is better than one memo with all of them, because an edit of one definition then leaves the results for the others as they are.
- A function of a plugin reads files only with `file_contents`. It does not read a clock or an environment variable, because the compiler does not notice when they change.

[Working with Pico](../design-docs/pico.md) has the reasons and more examples.

`field` and `field_names` must not ask the compiler for fields, and `entity` and `entity_names` must not ask it for entities or fields. The answer would depend on itself, and the compiler panics. [The reference](./plugin-api.md#what-a-function-can-read) has the exact rule.

## Find mistakes

- `isograph-flags compile` prints an error that occurs when the files are generated, such as an error that `additions` returns. `isograph-flags errors` and the editor do not show such an error.
- If the plugin panics, the command prints that the connection closed or that the daemon exited. `isograph-flags logs` prints the message of the panic.
- `tsc` checks the generated files. It reports a file without the export that a field points to, and a function that returns a value of the wrong form.

## The whole plugin

<details>
<summary>crates/flags_plugin/src/lib.rs</summary>

```rust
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
    Addition, ArgumentValue, BOOLEAN, ClientId, CompilationProfile, EmptyDirectiveSet, Entity,
    Field, FieldOwner, IsoType, IsographDb, LoadablePlanKey, PlanIndex, PlanStep, Plugin,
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
            .map(|name| (name.as_str().intern().to(), entity_type(BOOLEAN)))
            .collect();
        WithFiles {
            value: Entity::Struct(Struct { id: None, members }),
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
        let file = PluginFile::hashed("log_read", TypeScriptArtifact(LOG_READ.to_owned()));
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
    let file = PluginFile::hashed("environment", TypeScriptArtifact(text));
    let field = Field {
        description: "The environment that this app is built for."
            .intern()
            .to::<DescriptionValue>()
            .wrap_some(),
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: None,
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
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
    let values_file = PluginFile::named("values", TypeScriptArtifact(text));
    let file = PluginFile::hashed("flags", TypeScriptArtifact(FLAGS.to_owned()));
    let field = Field {
        description: None,
        parent: root_type(),
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        target: entity_type("Flags").wrap_some(),
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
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
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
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
```

</details>

The repository contains two larger plugins. [`graphql_plugin`](https://github.com/isographlabs/isograph/tree/i2/crates/graphql_plugin) is the plugin `graphql`. [`isograph_test_plugin`](https://github.com/isographlabs/isograph/tree/i2/crates/isograph_test_plugin) is a small one for the tests and [the presidents demo](../presidents-demo.md). It has an opaque type, an enum, a global, a field on every type and a step with a cleanup.
