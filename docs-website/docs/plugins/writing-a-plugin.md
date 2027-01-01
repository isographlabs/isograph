# Writing a plugin

In this guide, we'll write a compiler plugin that reads feature flags from a JSON file. If you're not sure what you'd use a plugin for, read [the introduction](./introduction.md) first.

By the end, an app will be able to select `flags { newCheckout }` on `Root` without declaring any of it, and TypeScript will know that `newCheckout` is a boolean. Plugins are written in Rust and generate TypeScript, so you should be comfortable reading both.

We'll only cover what you need for a first plugin. [The plugin API](./plugin-api.md) is the complete reference.

## Set up your own compiler

The compiler can't load plugins at run time. To use your own, you have to build a version of the compiler that contains it. That takes two small crates in the Isograph repository: one for the plugin, and one for the program that runs it. Your app also has to be in that repository for now, because the npm packages for this version of Isograph aren't published yet.

If you haven't already, install the tools listed in [the quickstart](../quickstart.md#get-the-repository) and clone the repository:

```sh
git clone --branch i2 https://github.com/isographlabs/isograph.git
cd isograph
pnpm install
```

Start with the crate for the plugin. Cargo picks up every folder in `crates`, so you don't have to register it anywhere.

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

We won't use all of these dependencies right away. You'll never import `pico` and `tracing` yourself, but the code that the `#[memo]` macro generates needs them.

The second crate is the program. Its `main` function passes the list of plugins to `isograph_cli::run`, which does the rest:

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

If your app uses GraphQL too, add a dependency on `graphql_plugin` and pass `&[&GraphQLPlugin, &FlagsPlugin]`.

## Step 1: a field

Before we get to the flags, let's define a single field, `Root.environment`, and take its value from the config.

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
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
        function: file.export("environment"),
    };
    WithFiles {
        value: field,
        files: file.wrap_vec(),
    }
}
```

When a literal selects `environment` on `Root`, the compiler calls `field` with that type and that name, and the plugin returns either a definition or `None`. The compiler also needs to know which fields exist before anybody selects them, for example to complete their names in the editor. That's what `field_names` is for. Whenever you add a field, you'll have to change both functions.

Like any other field, `environment` needs a TypeScript function that returns its value, and `environment_field` generates one. It puts the source code into a `PluginFile`, sets `function` to an export of that file, and returns the field and the file together. The compiler doesn't check the code that you generate, so if you misspell the export, the error will come from `tsc`.

`NAME` is the key that turns the plugin on in the config of a project. The value under that key is deserialized into `FlagsConfig`.

Two conventions of the codebase may be unfamiliar. Names are interned, so you create one with `"environment".intern().to()` and get its text back with `name.lookup()`. And `x.wrap_some()` is another way to write `Some(x)`, as `wrap_ok()` is for `Ok(x)`.

### Try it out

Build the compiler:

```sh
cargo build --bin isograph-flags
```

You can now run `target/debug/isograph-flags` wherever you'd normally run `isograph`.

Next, you need an app. [The quickstart](../quickstart.md#start-a-project-of-your-own) shows which files to copy from the presidents demo into a new folder, which we'll call `demos/flags-app`. You can skip the source files that it adds after that, because we'll write our own. In `package.json`, change the `name` and set the script `iso` to `../../target/debug/isograph-flags`. Then run `pnpm install` again, and replace the config with one that turns the plugin on:

```json title="demos/flags-app/isograph.config.json"
{
  "source_files": ["src/**/*.iso", "src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "flags": { "environment": "production" }
  }
}
```

The app can now select `environment` as if it had declared the field itself:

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

Compile it from the root of the repository:

```sh
target/debug/isograph-flags compile --config demos/flags-app/isograph.config.json
```

One of the generated files contains the function from the plugin:

<!-- prettier-ignore -->
```ts title="demos/flags-app/src/__isograph/plugins/flags/environment_e61a9b5c6faf72bc.ts"
export const environment = () => "production";
```

If you call `loadBanner({})`, you get back a pair of the text `This is production.` and a cleanup function.

The compiler keeps running in the background after the command finishes, and it doesn't pick up a new build by itself. After each change to the plugin, build and restart:

```sh
cargo build --bin isograph-flags
target/debug/isograph-flags restart --config demos/flags-app/isograph.config.json
```

Your editor has to run this compiler too. In VS Code, set `isograph.pathToIsograph` in the workspace settings to the absolute path of `target/debug/isograph-flags`. For Zed, [the README of the extension](https://github.com/isographlabs/isograph/blob/i2/zed-extension/README.md#the-isograph-binary) shows the equivalent setting. When you hover over `environment`, you should then get the description that we wrote in `environment_field`. If you don't have the VS Code extension yet, [the development workflow](../development-workflow.md#the-vs-code-extension) explains how to run it.

## Step 2: a type from a file

Now for the flags. They're in a JSON file next to the config, and the config contains its path:

```json title="demos/flags-app/flags.json"
{
  "newCheckout": true,
  "darkMode": false
}
```

```json title="demos/flags-app/isograph.config.json"
{
  "source_files": ["src/**/*.iso", "src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src",
  "plugins": {
    "flags": { "environment": "production", "file": "flags.json" }
  }
}
```

From here on, we'll only show the code that's new. Functions of the trait go into the `impl` block and everything else goes below it. You can copy the imports from [the whole plugin](#the-whole-plugin).

First, add the path to `FlagsConfig` and return it from `files`. The compiler reads the files in this list and compiles again when one of them changes. If the plugin opened the file on its own, the compiler wouldn't notice a change.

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

More than one function is going to need the flags, so we parse them in a function with `#[memo]`. The compiler stores its result and only calls it again after `flags.json` has changed.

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

The compiler already reports a missing file, so in that case we return an empty map. If the JSON is invalid, we return a `Diagnostic` with a location in `flags.json`.

Now we can define the type `Flags`, a struct with a boolean for each key in the file. This works like defining a field: `entity` returns the definition for a name, and `entity_names` lists the names.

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

A type can have the same parts as one that you declare in a literal. A description, for example, is what the editor shows when you hover over the name, but our JSON file doesn't have any. `EntityBody` also has the other kinds of types, such as an enum.

Once you've built and restarted, the app can declare fields of its own on `Flags`:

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

To try out the error, change `true` to `"yes"` in `flags.json` and run `target/debug/isograph-flags errors --config demos/flags-app/isograph.config.json`:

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

Change it back before you go on, because the compiler doesn't write any files while the project has an error.

## Step 3: the field `Root.flags`

The app has no way to select the flags yet, because no field on `Root` has the type `Flags`. In a literal, we'd declare `field Root.flags to Flags`. In the plugin, we add a line to the `match` in `field`. That line uses `db` and `client`, so you also have to name the first two parameters of `field`, which were `_` until now.

```rust
("Root", "flags") => flags_field(db, client, config)?.wrap_some(),
```

The new field also goes into `field_names`:

```rust
FieldOwner::Entity(entity) if entity.lookup() == "Root" => &["environment", "flags"],
```

And this is the function that creates it:

```rust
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

The `target` is what you'd write after `to` in a literal. When a field has one, its function has to tell Isograph how to construct what's selected under it. We already have the flags, so [`applyDirectly`](../fields.md#fields-with-to) is enough. For a plugin that fetches its data, [Fetching data](../external-data-sources.md#a-field-that-leads-to-a-record) shows what to return.

The values are in a file of their own, which `PluginFile::named` creates. We can't use `PluginFile::hashed` for it, because that adds a hash of the content to the file name. The name would change with every edit of `flags.json`, and the import of `./values` would break.

Now `banner` can select the flags, including the `checkoutUrl` that the app declared in the last step:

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

Build and restart again, and the text becomes `This is production. The checkout is at /new-checkout.`

## Step 4: an added step

A plugin can also run code of its own when the app calls a `fn`. The GraphQL plugin sends its requests this way. We'll do something simpler and log a message whenever the flags are read.

For each `fn`, the compiler generates a [plan](../how-isograph-works/generated-artifacts.md#record-plans), which is the list of steps that the runtime executes. Most steps construct a field. We want to add one right after the step that constructs `Root.flags`. `log_reads` does that for one `fn`, whose plan is `root`:

```rust
/// Adds a step after each step that constructs `Root.flags`.
fn log_reads<TProfile: CompilationProfile>(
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
```

The fields selected under `flags` have a plan of their own, so one `fn` usually has several plans. `reached_plans` returns all of them, and we search each one for the step that constructs `Root.flags`. An added step runs before the step at its `index`, which is why we use `index + 1`.

The compiler calls the function `additions` with all the entrypoints of the app, which are the `fn`s that the app calls, such as `fn() => banner`. We call `log_reads` for each of their plans:

```rust
fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &FlagsConfig,
    entrypoints: &[LoadableText],
) -> Additions<TypeScriptHostLanguage> {
    let plans = entrypoints
        .iter()
        .flat_map(|entrypoint| plans_of_entrypoint(db, client, *entrypoint))
        .flatten()
        .map(|plan| (plan.clone(), log_reads(db, client, config, plan)))
        .collect();
    Additions {
        plans,
        files: Vec::new().wrap_ok(),
    }
}
```

A component can contain [a `fn` that the app calls later](../loadable-fields.md), for example to load more items. Such a `fn` has a plan too, so `plans_of_entrypoint` returns a list. Two pages can contain the same component. Its plan is then in the list of both, but only once in `plans`, which is a map.

The `files` in `Additions` are for files that belong to the whole app, such as a list of all its pages. We don't have any.

The last part is the step itself, which consists of a function and its arguments. As before, we generate the function:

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

The app stays the same. Build and restart, and `loadBanner({})` will log `read the flags of production`. If you're curious, search for `logRead` in `src/__isograph/loadables` to find the new step in the plan.

## The whole plugin

<details>
<summary>crates/flags_plugin/src/lib.rs</summary>

```rust
use std::collections::BTreeMap;
use std::path::PathBuf;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, LoadableText, Location,
    RelativePathToSourceFile, SelectableName, TextSource,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::EntityType;
use isograph_compiler::{
    Addition, Additions, ArgumentValue, BOOLEAN, ClientId, CompilationProfile, EmptyDirectiveSet,
    Entity, EntityBody, Field, FieldOwner, IsoType, IsographDb, LoadablePlanKey, Member, PlanIndex,
    PlanStep, Plugin, PluginFile, PluginStep, SelectableDeclarationDirectiveSet, SelectableKey,
    StepIndex, Struct, WithFiles, file_contents, plans_of_entrypoint, plugin_file, reached_plans,
    root_type,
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
        entrypoints: &[LoadableText],
    ) -> Additions<TypeScriptHostLanguage> {
        let plans = entrypoints
            .iter()
            .flat_map(|entrypoint| plans_of_entrypoint(db, client, *entrypoint))
            .flatten()
            .map(|plan| (plan.clone(), log_reads(db, client, config, plan)))
            .collect();
        Additions {
            plans,
            files: Vec::new().wrap_ok(),
        }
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
    let values_file = PluginFile::named("values", TypeScriptArtifact(text.into()));
    let file = PluginFile::hashed("flags", TypeScriptArtifact(FLAGS.into()));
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

/// Adds a step after each step that constructs `Root.flags`.
fn log_reads<TProfile: CompilationProfile>(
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

## Where to go from here

If your plugin will read a large file, such as a schema, read [Working with Pico](../design-docs/pico.md) first. It explains how to divide the work into memos, so that a small edit doesn't cause the compiler to do everything again.

There are two more plugins in the repository. [`isograph_test_plugin`](https://github.com/isographlabs/isograph/tree/i2/crates/isograph_test_plugin), which [the presidents demo](../presidents-demo.md) uses, is small and shows a few things that we skipped, such as an enum and a step with a cleanup. [`graphql_plugin`](https://github.com/isographlabs/isograph/tree/i2/crates/graphql_plugin) is a lot bigger, and it's the one to read if you want to generate requests.
