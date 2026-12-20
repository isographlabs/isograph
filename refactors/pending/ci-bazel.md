# CI builds and tests with Bazel and a shared remote cache

CI runs `bazel test` on every push. Bazel computes a key for every compile, link, bundle and test action from the action's command line, its input file hashes, its environment and its toolchain. A shared remote cache stores the outputs and test results under those keys. A push rebuilds and reruns only the actions whose keys no earlier run on any branch has produced. The branch name is not part of any key, so every branch of a stack reads what every other branch and `i2` wrote.

Developers keep cargo, pnpm, turbo, bacon and prek. Bazel runs in CI. A developer may run `bazel test //...` locally, and nothing requires it.

What a contributor sees after the migration:

- A push starts one Linux `Bazel` job. It runs `bazel test //...`, which covers every Rust crate in the root workspace, clippy, rustfmt, the SWC plugin under `@swc/core`, every JS package's build, typecheck and tests, the presidents demo and the website. Targets whose inputs are unchanged print `(cached) PASSED`.
- After that job passes, one Bazel job per other platform (`linux-arm64`, `macos-x64`, `macos-arm64`, `win-x64`) runs `bazel test -c opt //crates/ts_graphql_react_isograph_cli:cli_test`. That builds the release `isograph` binary and runs the end-to-end tests against it. Third-party crates always come from the cache. Workspace crates rebuild only downstream of a changed file.
- `prettier`, `lint`, `vscode-extension` and `zed-extension` stay plain jobs. `all-checks-passed`, the website deploys and the extension publish keep their gates.

## Rules

Every module comes from the Bazel Central Registry. Each `bazel_dep` takes the newest BCR release on the day step 2 lands and is pinned exactly. Bazel itself is the newest LTS release on that day, pinned in `.bazelversion` and run through Bazelisk.

```python
# from MODULE.bazel
module(name = "isograph")

bazel_dep(name = "platforms", version = "...")
bazel_dep(name = "rules_rust", version = "...")
bazel_dep(name = "aspect_rules_js", version = "...")
bazel_dep(name = "aspect_bazel_lib", version = "...")
bazel_dep(name = "rules_nodejs", version = "...")
bazel_dep(name = "toolchains_llvm", version = "...")
bazel_dep(name = "apple_support", version = "...")
bazel_dep(name = "with_cfg.bzl", version = "...")

rust = use_extension("@rules_rust//rust:extensions.bzl", "rust")
rust.toolchain(
    edition = "2024",
    extra_target_triples = ["wasm32-wasip1"],
    versions = [RUST_VERSION],
)
use_repo(rust, "rust_toolchains")
register_toolchains("@rust_toolchains//:all")

crate = use_extension("@rules_rust//crate_universe:extensions.bzl", "crate")
crate.from_cargo(
    name = "crates",
    cargo_lockfile = "//:Cargo.lock",
    manifests = [
        "//:Cargo.toml",
        "//crates/common_lang_types:Cargo.toml",
        "//crates/graphql_schema_parser:Cargo.toml",
        "//crates/isograph_cli:Cargo.toml",
        "//crates/isograph_compiler:Cargo.toml",
        "//crates/isograph_config:Cargo.toml",
        "//crates/isograph_extract_typescript:Cargo.toml",
        "//crates/isograph_lsp:Cargo.toml",
        "//crates/isograph_parser:Cargo.toml",
        "//crates/pico:Cargo.toml",
        "//crates/pico_macros:Cargo.toml",
        "//crates/prelude:Cargo.toml",
        "//crates/resolve_position:Cargo.toml",
        "//crates/resolve_position_macros:Cargo.toml",
        "//crates/safe_peekable:Cargo.toml",
        "//crates/scoped_stack:Cargo.toml",
        "//crates/span:Cargo.toml",
        "//crates/string_key_newtype:Cargo.toml",
        "//crates/tests:Cargo.toml",
        "//crates/ts_graphql_react_isograph_cli:Cargo.toml",
        "//crates/typescript_artifacts:Cargo.toml",
        "//crates/u64_newtypes:Cargo.toml",
        "//relay-crates/intern:Cargo.toml",
    ],
)
crate.from_cargo(
    name = "swc_crates",
    cargo_lockfile = "//crates/swc_isograph_plugin:Cargo.lock",
    manifests = ["//crates/swc_isograph_plugin:Cargo.toml"],
)
use_repo(crate, "crates", "swc_crates")

llvm = use_extension("@toolchains_llvm//toolchain/extensions:llvm.bzl", "llvm")
llvm.toolchain(llvm_version = "...")
use_repo(llvm, "llvm_toolchain")
register_toolchains("@llvm_toolchain//:all")

node = use_extension("@rules_nodejs//nodejs:extensions.bzl", "node")
node.toolchain(node_version_from_nvmrc = "//:.node-version")

npm = use_extension("@aspect_rules_js//npm:extensions.bzl", "npm")
npm.npm_translate_lock(
    name = "npm",
    lifecycle_hooks = {"*": []},
    pnpm_lock = "//:pnpm-lock.yaml",
    verify_node_modules_ignored = "//:.bazelignore",
)
use_repo(npm, "npm")
```

`RUST_VERSION` is the exact stable version that `rust-toolchain.toml` names. Today CI installs the floating `stable`. A remote cache needs one compiler version across every runner and every branch, so both cargo and Bazel move to the pinned version, and a toolchain bump edits `rust-toolchain.toml` and `MODULE.bazel` in one commit.

```toml
# from rust-toolchain.toml
[toolchain]
channel = "1.NN.0"
components = ["clippy", "rustfmt"]
targets = ["wasm32-wasip1", "wasm32-wasip2"]
```

`.bazelrc` holds the shared flags. `--config=ci` adds the cache, clippy and rustfmt.

```python
# from .bazelrc
common --enable_platform_specific_config
build --incompatible_strict_action_env
build --@rules_rust//rust/settings:pipelined_compilation=True
build --@rules_rust//rust/settings:clippy.toml=//:clippy.toml
build --@rules_rust//rust/settings:rustfmt.toml=//:rustfmt.toml
build --@rules_rust//rust/settings:clippy_flag=-Dwarnings
test --test_output=errors

build:ci --aspects=@rules_rust//rust:defs.bzl%rust_clippy_aspect
build:ci --aspects=@rules_rust//rust:defs.bzl%rustfmt_aspect
build:ci --output_groups=+clippy_checks,+rustfmt_checks
common:ci --remote_cache=grpcs://bazel-cache.isograph.dev
common:ci --experimental_remote_downloader=grpcs://bazel-cache.isograph.dev
common:ci --remote_download_minimal
common:ci --lockfile_mode=error

startup:windows --output_user_root=C:/b
startup:windows --windows_enable_symlinks
build:windows --enable_runfiles
```

### Rust: rules_rust and crate_universe

`crate.from_cargo` reads the root `Cargo.toml`, every member manifest and `Cargo.lock`, and generates `@crates` with one target per third-party crate, with the features that cargo's resolver unifies. The git dependencies (`freddie_cli`, `freddie_single_instance`, `freddie_timer` at a fixed `rev`) resolve the same way. `relay-crates/intern` is a path dependency inside the workspace directory, so cargo treats it as a member, and it is listed with the others.

Each crate has a `BUILD.bazel` next to its `Cargo.toml`. Third-party dependencies come from `all_crate_deps()`, which reads that package's `Cargo.toml` through `@crates`. Dependencies on other workspace crates are labels. `cargo_toml_env_vars` sets `CARGO_PKG_*` from `Cargo.toml`, which clap's `#[command(version)]` reads. `extract_cargo_lints` turns `[lints] workspace = true` into the `[workspace.lints.clippy]` table for clippy.

```python
# from crates/isograph_parser/BUILD.bazel
load("@crates//:defs.bzl", "aliases", "all_crate_deps")
load("@rules_rust//cargo:defs.bzl", "cargo_toml_env_vars", "extract_cargo_lints")
load("@rules_rust//rust:defs.bzl", "rust_library", "rust_test")

cargo_toml_env_vars(
    name = "cargo_toml_env_vars",
    src = "Cargo.toml",
    workspace = "//:Cargo.toml",
)

extract_cargo_lints(
    name = "lints",
    manifest = "Cargo.toml",
    workspace = "//:Cargo.toml",
)

filegroup(
    name = "rust_srcs",
    srcs = glob(["**/*.rs"]),
    visibility = ["//crates/prelude:__pkg__"],
)

rust_library(
    name = "isograph_parser",
    srcs = glob(["src/**/*.rs"]),
    aliases = aliases(),
    crate_root = "src/lib.rs",
    edition = "2024",
    lint_config = ":lints",
    proc_macro_deps = all_crate_deps(proc_macro = True) + [
        "//crates/resolve_position_macros",
    ],
    rustc_env_files = [":cargo_toml_env_vars"],
    visibility = ["//visibility:public"],
    deps = all_crate_deps(normal = True) + [
        "//crates/common_lang_types",
        "//crates/prelude",
        "//crates/resolve_position",
        "//crates/safe_peekable",
        "//crates/scoped_stack",
        "//crates/span",
        "//relay-crates/intern",
    ],
)

rust_test(
    name = "isograph_parser_test",
    aliases = aliases(normal_dev = True, proc_macro_dev = True),
    crate = ":isograph_parser",
    lint_config = ":lints",
    proc_macro_deps = all_crate_deps(proc_macro_dev = True),
    rustc_env_files = [":cargo_toml_env_vars"],
    deps = all_crate_deps(normal_dev = True),
)
```

`pico_macros` and `resolve_position_macros` are `rust_proc_macro`. Integration tests under `tests/` (`pico`, `typescript_artifacts`, `resolve_position_macros`) are one `rust_test` per test crate: `rust_test_suite(srcs = glob(["tests/*.rs"]))` for the single-file ones and one `rust_test` per `tests/<dir>/main.rs`. `graphql_schema_parser` reads its fixtures through `include_str!`, so its library lists `compile_data = glob(["tests/fixtures/**"])`. `isograph_cli` reads the presidents demo sources and two `.js` files through `include_str!`:

```python
# from crates/isograph_cli/BUILD.bazel
rust_library(
    name = "isograph_cli",
    srcs = glob(["src/**/*.rs"]),
    compile_data = [
        "src/deno_export_to_json.js",
        "src/export_to_json.js",
        "//demos/presidents:iso_sources",
    ],
    # The rest of the attributes follow crates/isograph_parser/BUILD.bazel.
)
```

```python
# from demos/presidents/BUILD.bazel
filegroup(
    name = "iso_sources",
    srcs = glob(["src/**/*.ts", "src/**/*.tsx"]),
    visibility = ["//crates/isograph_cli:__pkg__"],
)
```

The CLI binary and its end-to-end test:

```python
# from crates/ts_graphql_react_isograph_cli/BUILD.bazel
rust_binary(
    name = "isograph",
    srcs = glob(["src/**/*.rs"]),
    crate_root = "src/main.rs",
    edition = "2024",
    lint_config = ":lints",
    rustc_env_files = [":cargo_toml_env_vars"],
    visibility = ["//visibility:public"],
    deps = all_crate_deps(normal = True) + [
        "//crates/isograph_cli",
        "//crates/isograph_compiler",
        "//crates/isograph_extract_typescript",
    ],
)

rust_test(
    name = "cli_test",
    srcs = ["tests/cli.rs"],
    crate_root = "tests/cli.rs",
    data = [":isograph"],
    edition = "2024",
    lint_config = ":lints",
    rustc_env = {"CARGO_BIN_EXE_isograph": "$(rootpath :isograph)"},
    rustc_env_files = [":cargo_toml_env_vars"],
    deps = all_crate_deps(normal_dev = True) + ["//crates/prelude"],
)
```

`$(rootpath)` is relative to the test's working directory, the runfiles root. Each test runs `Command::new(isograph_bin()).current_dir(tempdir)`, and std leaves a relative program path with a `current_dir` unspecified across platforms. `isograph_bin` makes the path absolute. Under cargo, `CARGO_BIN_EXE_isograph` and `ISOGRAPH_BIN` are already absolute, and `std::path::absolute` returns them unchanged.

Before:

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
fn isograph_bin() -> PathBuf {
    match std::env::var_os("ISOGRAPH_BIN") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_BIN_EXE_isograph")),
    }
}
```

After:

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
fn isograph_bin() -> PathBuf {
    let path = match std::env::var_os("ISOGRAPH_BIN") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_BIN_EXE_isograph")),
    };
    std::path::absolute(path).expect("a test runs in an existing directory")
}
```

`ISOGRAPH_BIN` stays for a cargo run against a downloaded binary. Bazel does not set it.

The postfix-constructor lint in `crates/prelude/src/postfix_constructors.rs` walks the sources of 17 crates and `refactors/pending`. It finds them from `env!("CARGO_MANIFEST_DIR")`. rules_rust sets that variable to an absolute path inside the compile sandbox, which no longer exists when the test runs. The test target sets the relative path instead, so `workspace_root()` resolves to the runfiles root, where `data` places every walked file. The test reruns when any walked file changes and is cached otherwise.

```python
# from crates/prelude/BUILD.bazel
rust_test(
    name = "prelude_test",
    crate = ":prelude",
    data = [
        "//crates/common_lang_types:rust_srcs",
        "//crates/graphql_schema_parser:rust_srcs",
        "//crates/isograph_cli:rust_srcs",
        "//crates/isograph_config:rust_srcs",
        "//crates/isograph_lsp:rust_srcs",
        "//crates/isograph_parser:rust_srcs",
        "//crates/pico:rust_srcs",
        "//crates/prelude:rust_srcs",
        "//crates/resolve_position:rust_srcs",
        "//crates/resolve_position_macros:rust_srcs",
        "//crates/safe_peekable:rust_srcs",
        "//crates/scoped_stack:rust_srcs",
        "//crates/span:rust_srcs",
        "//crates/string_key_newtype:rust_srcs",
        "//crates/swc_isograph_plugin:rust_srcs",
        "//crates/tests:rust_srcs",
        "//crates/u64_newtypes:rust_srcs",
        "//refactors/pending:docs",
    ],
    lint_config = ":lints",
    rustc_env = {"CARGO_MANIFEST_DIR": "crates/prelude"},
    deps = all_crate_deps(normal_dev = True),
)
```

```python
# from refactors/pending/BUILD.bazel
filegroup(
    name = "docs",
    srcs = glob(["**/*.md"]),
    visibility = ["//crates/prelude:__pkg__"],
)
```

clippy and rustfmt run as rules_rust aspects (`rust_clippy_aspect`, `rustfmt_aspect`) over every Rust target under `--config=ci`. Each check is its own action, so a crate whose sources did not change is not checked again. The aspects cover test targets, which matches `cargo clippy --all-targets`. `cargo-clippy-cli` disappears: the CLI crate is a target like every other.

### SWC plugin: second crate_universe repository and a wasm transition

`crates/swc_isograph_plugin` keeps its own `Cargo.lock`, so it gets its own repository, `@swc_crates`. It depends on `prelude` and `isograph_config` through paths. cargo resolves their `serde` from the plugin's lockfile. Bazel needs the same: a `rust_library` built from `//crates/isograph_config` sources against `@swc_crates//:serde` would otherwise meet the plugin's `serde_json` from a different crate graph, and the `Deserialize` impls would not match. The plugin's `BUILD.bazel` compiles both crates a second time against `@swc_crates`:

```python
# from crates/swc_isograph_plugin/BUILD.bazel
load("@swc_crates//:defs.bzl", swc_all_crate_deps = "all_crate_deps")
load("@with_cfg.bzl", "with_cfg")
load("@rules_rust//rust:defs.bzl", "rust_library", "rust_shared_library", "rust_test", "rust_test_suite")

wasm_shared_library, _wasm_reset = with_cfg(rust_shared_library).set(
    "platforms",
    [Label("//platforms:wasm32_wasip1")],
).set(
    "compilation_mode",
    "opt",
).extend(
    Label("@rules_rust//rust/settings:extra_rustc_flag"),
    ["--cfg=swc_ast_unknown"],
).build()

rust_library(
    name = "prelude_for_swc",
    srcs = ["//crates/prelude:rust_srcs"],
    crate_name = "prelude",
    crate_root = "//crates/prelude:src/lib.rs",
    edition = "2024",
)

rust_library(
    name = "isograph_config_for_swc",
    srcs = ["//crates/isograph_config:rust_srcs"],
    crate_name = "isograph_config",
    crate_root = "//crates/isograph_config:src/lib.rs",
    edition = "2024",
    deps = ["@swc_crates//:serde"],
)

rust_library(
    name = "swc_isograph_plugin_lib",
    srcs = glob(["src/**/*.rs"]),
    crate_name = "swc_isograph_plugin",
    crate_root = "src/lib.rs",
    edition = "2024",
    lint_config = ":lints",
    deps = swc_all_crate_deps(normal = True) + [
        ":isograph_config_for_swc",
        ":prelude_for_swc",
    ],
)

rust_test(
    name = "swc_isograph_plugin_test",
    crate = ":swc_isograph_plugin_lib",
    deps = swc_all_crate_deps(normal_dev = True),
)

rust_test_suite(
    name = "integration",
    srcs = glob(["tests/*.rs"]),
    deps = swc_all_crate_deps(normal_dev = True) + [":swc_isograph_plugin_lib"],
)

wasm_shared_library(
    name = "swc_isograph_plugin_wasm",
    srcs = glob(["src/**/*.rs"]),
    crate_name = "swc_isograph_plugin",
    crate_root = "src/lib.rs",
    edition = "2024",
    rustc_flags = ["-Clink-arg=--allow-undefined"],
    visibility = ["//libs/isograph-swc-plugin:__pkg__"],
    deps = swc_all_crate_deps(normal = True) + [
        ":isograph_config_for_swc",
        ":prelude_for_swc",
    ],
)
```

The transition applies the two settings that `.cargo/config.toml` applies to `wasm32-wasip1`: the target platform, and `--cfg=swc_ast_unknown` on every non-exec crate in the wasm build, third-party swc crates included. Proc macros build in the exec configuration without the cfg, as cargo builds host crates without target rustflags. The native unit and integration tests build without the cfg, as `cargo test --manifest-path crates/swc_isograph_plugin/Cargo.toml` does today. The transition also sets `compilation_mode` to `opt`, so the wasm file is an optimized build in every invocation. The `[profile.release]` table in the plugin's `Cargo.toml` (`opt-level = "s"`, `strip`, `codegen-units = 1`) applies only to cargo. No test checks the wasm file's size, and the `@swc/core` test loads either build.

`//crates/prelude` and `//crates/isograph_config` export `src/lib.rs` (`exports_files(["src/lib.rs"])`) and make `rust_srcs` visible to `//crates/swc_isograph_plugin`. The plugin's `BUILD.bazel` defines `lints` with `extract_cargo_lints(manifest = "Cargo.toml", workspace = "Cargo.toml")`, because the plugin's manifest is its own workspace root.

```python
# from platforms/BUILD.bazel
platform(
    name = "wasm32_wasip1",
    constraint_values = [
        "@platforms//cpu:wasm32",
        "@platforms//os:wasi",
    ],
)
```

`libs/isograph-swc-plugin` copies the wasm file to the path its test reads (`swc_isograph_plugin.wasm` next to `package.json`) and runs the test under `@swc/core`:

```python
# from libs/isograph-swc-plugin/BUILD.bazel
load("@aspect_bazel_lib//lib:copy_file.bzl", "copy_file")
load("@npm//:defs.bzl", "npm_link_all_packages")
load("@npm//:vitest/package_json.bzl", vitest_bin = "bin")

npm_link_all_packages(name = "node_modules")

copy_file(
    name = "wasm",
    src = "//crates/swc_isograph_plugin:swc_isograph_plugin_wasm",
    out = "swc_isograph_plugin.wasm",
)

vitest_bin.vitest_test(
    name = "test",
    args = ["run"],
    chdir = package_name(),
    data = glob(["__test__/**"]) + [
        "package.json",
        ":node_modules",
        ":wasm",
    ],
)
```

### JavaScript: rules_js

`npm_translate_lock` reads `pnpm-lock.yaml`. Each workspace package calls `npm_link_all_packages(name = "node_modules")`, which links exactly the dependencies in that package's `package.json`, and `":node_modules"` is the target that holds all of them. `workspace:*` dependencies link the depended-on package's `npm_package` target. `lifecycle_hooks = {"*": []}` matches CI's `pnpm install --ignore-scripts`. `.bazelignore` lists every `node_modules` directory, which rules_js verifies.

Every tool runs through the `bin` macros that rules_js generates from each npm package's `bin` field. rules_ts is not used: no package compiles through `tsc`. tsdown emits JavaScript and declarations, and `tsc` only typechecks, so `tsc_test` is the direct translation of `tsc --noEmit`. Vitest runs as `vitest_test` from the same generated macros. The third-party `fremtind_rules_vitest` is not needed.

```python
# from libs/isograph-runtime/BUILD.bazel
load("@aspect_rules_js//npm:defs.bzl", "npm_package")
load("@npm//:defs.bzl", "npm_link_all_packages")
load("@npm//:tsdown/package_json.bzl", tsdown_bin = "bin")
load("@npm//:typescript/package_json.bzl", typescript_bin = "bin")
load("@npm//:vitest/package_json.bzl", vitest_bin = "bin")

npm_link_all_packages(name = "node_modules")

SRCS = glob(["src/**"]) + [
    "package.json",
    "tsconfig.json",
    "//:tsconfig.build.json",
    "//:tsdown.config.ts",
    "//:vitest.config.ts",
]

tsdown_bin.tsdown(
    name = "dist",
    srcs = SRCS + [":node_modules"],
    args = ["--no-exports"],
    chdir = package_name(),
    out_dirs = ["dist"],
)

npm_package(
    name = "pkg",
    srcs = ["package.json", ":dist"],
    package = "@isograph/runtime",
    visibility = ["//visibility:public"],
)

typescript_bin.tsc_test(
    name = "typecheck",
    args = ["-b"],
    chdir = package_name(),
    data = SRCS + [":node_modules"],
)

vitest_bin.vitest_test(
    name = "test",
    args = ["run"],
    chdir = package_name(),
    data = SRCS + [":node_modules"],
)
```

The other packages follow the same shape:

- `libs/isograph-disposable-types`: `dist`, `pkg`, `typecheck` (`tsc`), `test`.
- `libs/isograph-babel-plugin`: `typecheck` (`tsc --noEmit`) and `test`. It has no build step.
- `libs/pico-js`: `dist` with its own `tsdown.config.ts`, and nine vitest targets: `test`, `test_random`, `test_exhaustive`, each for `PICO_TARGET` unset, `development` and `default` (`env = {"PICO_TARGET": ...}`, `args = ["run", "--config", "vitest.random.config.ts"]` and so on). `test_random*` set `PICO_JS_RANDOM_SEEDS=2000` as `pico-js.yml` does. The `development` and `default` targets list `:dist` in `data`, because their tests import the package through its own `exports`. The nine targets run in parallel on the runner's cores; `pico-js.yml` runs them one after another.
- `libs/puchi`: `dist`, `pkg`, and two vitest targets (`PICO_TARGET=development`, `PICO_TARGET=default`) with `//libs/pico-js:pkg` linked.
- `demos/presidents`: `typecheck` (`tsc --noEmit`) and `dist` (`vite build`) via the `vite` bin macro.
- `docs-website`: `site` and `site_i2`, below.

Vitest writes its cache under `node_modules/.vite`, which is read-only inside a Bazel action. `vitest.config.ts` and `libs/pico-js/vitest.config.ts` set `cacheDir` to `process.env['TEST_TMPDIR']` when that variable is set, and to Vite's default otherwise.

`tsdown.config.ts` sets `exports: true`, which rewrites `package.json`. In a Bazel action `package.json` is an input and cannot be written, so the action passes `--no-exports`. The committed `exports` fields stay authoritative, as they are today: no CI job checks them against tsdown's output now, and none does after the migration. `pnpm compile-libs` still rewrites them locally.

The website builds twice from the same sources, once per site URL, so the i2 URL is an attribute of one target and not a flag that would change the configuration of every action in the build:

```python
# from docs-website/BUILD.bazel
load("@aspect_bazel_lib//lib:copy_to_directory.bzl", "copy_to_directory")
load("@npm//:defs.bzl", "npm_link_all_packages")
load("@npm//docs-website:@docusaurus/core/package_json.bzl", docusaurus_bin = "bin")

npm_link_all_packages(name = "node_modules")

SITE_SRCS = glob(
    ["**"],
    exclude = ["node_modules/**", "build/**", ".docusaurus/**"],
) + [
    "//libs/pico-js:docs_markdown",
    "//libs/puchi:readme",
    ":node_modules",
]

[
    docusaurus_bin.docusaurus(
        name = name + "_docusaurus",
        srcs = SITE_SRCS,
        args = ["build", "--out-dir", name + "_docusaurus"],
        chdir = package_name(),
        env = {"DOCS_SITE_URL": url},
        out_dirs = [name + "_docusaurus"],
    )
    for name, url in [("site", ""), ("site_i2", "https://i2.isograph.dev/")]
]

[
    copy_to_directory(
        name = name,
        srcs = [name + "_docusaurus", "//demos/presidents:dist_for_site"],
        replace_prefixes = {
            name + "_docusaurus": "",
            "demos/presidents/dist_for_site": "demos/presidents",
        },
        visibility = ["//visibility:public"],
    )
    for name in ["site", "site_i2"]
]
```

`//demos/presidents:dist_for_site` is `vite build --base=/demos/presidents/` with `//libs/isograph-runtime:pkg` and `//libs/isograph-disposable-types:pkg` linked, which replaces `build-presidents-demo` in `docs-website/package.json`.

### What stays a plain job, and why

- `prettier` and `lint` (oxlint `--type-aware`). Each checks the whole tree in under 30 s of work, and oxlint's type-aware mode needs the whole TypeScript program at once, so a per-target cache saves nothing. rules_lint's formatter check in workspace mode is also uncached. `prettier` keeps `check-git-status.sh`.
- `vscode-extension`. It is an npm project with its own `package-lock.json`, outside the pnpm workspace, published by `vsce` from that directory. The job takes 47 s and keeps its pass key.
- `zed-extension`. It is its own Cargo workspace with its own lockfile, built for `wasm32-wasip2` with `zed_extension_api`. The job takes 58 s and keeps its pass key.
- `deploy-website`, `deploy-i2-website`, `publish-isograph-extension`. They publish to outside services. The deploy jobs download the website artifact that the `Bazel` job uploads from `bazel-bin/docs-website/site` (on `main` and tags) or `bazel-bin/docs-website/site_i2` (on `i2`).
- Releases. No workflow on `i2` publishes the CLI binaries today. When one returns, it publishes the `-c opt` binaries that the platform jobs built and tested, uploaded from `bazel-bin`, so the shipped binary is the tested binary.

### Hard parts and how standard setups handle them

- Two Cargo lockfiles. A second `crate.from_cargo` repository per lockfile, and path dependencies compiled once per repository. This is the plugin section above.
- A target-specific cfg on third-party crates (`swc_ast_unknown`). A configuration transition scoped to one target. `with_cfg.bzl` is the BCR module that builds such a rule from an existing one.
- `include_str!` across packages (the demo sources, fixtures). `compile_data` with a `filegroup` exported from the owning package.
- Tests that read the source tree (the postfix lint). `data` dependencies and a path relative to the runfiles root.
- Tests that spawn the binary under test (`cli.rs`). `data` on the binary and `$(rootpath)`, made absolute at runtime.
- `env!("CARGO_*")`. `cargo_toml_env_vars` for `CARGO_PKG_*`; `rustc_env` for the two values Cargo computes from the build (`CARGO_BIN_EXE_isograph`, `CARGO_MANIFEST_DIR`).
- Bundlers that write next to their inputs (tsdown `exports`, vitest's cache, docusaurus' `.docusaurus`). rules_js runs each tool in a copy of the package under `bazel-bin`. Declared outputs are kept and undeclared writes are discarded. A tool that writes into an input file is configured not to.
- A C toolchain that differs across runner images, which would give one action key two different outputs. `toolchains_llvm` gives Linux a hermetic clang and sysroot. `apple_support` puts the Xcode version into every macOS action key. On Windows the MSVC toolchain paths, which include the version, are in the keys.
- Windows paths and runfiles. A short output root (`C:/b`), symlinks enabled (GitHub's Windows runners run as an administrator), and a runfiles tree (`--enable_runfiles`).

## Remote cache

### Options and costs

Measured inputs: the repository's Actions cache already holds 10.6 GB in 140 entries, above the 10 GB default limit. CI ran 148 push runs and 119 pull-request runs in the 48 hours from 2026-12-18T02:30Z. A run that rebuilds the workspace crates downloads, at most, the third-party rlibs each link needs: the whole local `target/release` for the CLI is 697 MB. That puts transfer at roughly 1.5 to 3 GB per run across five platforms, and 2 to 6 TB per month at 1,500 to 2,000 runs. Step 1 measures the real figure from bazel-remote's metrics.

- GitHub Actions cache through `setup-bazel`'s `disk-cache`: free. A run restores caches only from its own branch and the default branch, which is `main`. A branch of an `i2` stack cannot read `i2`'s entries or its siblings', and the repository is already over its size limit. This option does not give cross-branch reuse.
- BuildBuddy: the free Personal plan includes 100 GB of transfer per month, about two days at the estimate above. The Team plan bills transfer per GB above 100 GB; the price page does not state the rate.
- EngFlow: the free tier is self-hosted on one Linux machine. Hosted is a quote.
- Depot Cache: $20 per month with 25 GB of storage, $200 per month with 250 GB, and $0.20 per GB-month beyond. The pricing page does not bill cache transfer. It speaks the Bazel HTTP cache protocol at `cache.depot.dev`.
- An S3 or GCS bucket behind bazel-remote: storage is cheap, and egress to GitHub's runners is $0.09 per GB on AWS, about $180 to $540 per month at the estimate above.
- bazel-remote on a Hetzner VM: a CPX21 (3 vCPU, 4 GB, 80 GB NVMe, 2 TB traffic) in Hillsboro costs €32.49 per month, plus €1 per TB beyond 2 TB, so €33 to €37 per month. A CPX22 in Helsinki costs €16.99 with 20 TB of traffic, but every cache round trip crosses the Atlantic.

### Held option

bazel-remote on a Hetzner CPX21 in Hillsboro. The cost is fixed and does not depend on transfer, which is the estimate with the widest error. bazel-remote is the standard open-source Bazel cache server. Hillsboro is close to `westus`, where the measured macOS runners ran, and macOS is the slot-limited platform.

- bazel-remote runs from its official container with `--max_size 60` (GB, LRU eviction on the 80 GB disk), gRPC on 9092 behind TLS from Caddy, `--htpasswd_file` for basic auth, and `--experimental_remote_asset_api` so that Bazel's downloads of crates and npm tarballs go through the cache (`--experimental_remote_downloader`) and are fetched from the internet once.
- DNS: `bazel-cache.isograph.dev` points at the VM.
- GitHub secret `BAZEL_REMOTE_CACHE_AUTH` holds `base64(user:password)`. Only push runs from collaborators receive it. Forks get no runs (CI is push-only), so no untrusted code writes to the cache.
- Laptops do not use the cache.

### How branches share entries

The cache is content-addressed. An action key is the hash of the action's command line, input file digests, environment variables and execution platform properties. Neither the branch nor the commit is an input. So:

- Third-party crates, npm packages, toolchains and every workspace target whose transitive inputs match an earlier run anywhere are hits on every branch.
- A test target whose inputs match an earlier passing run is reported `(cached) PASSED` without running. A branch that changes only `libs/` reruns no Rust test, and a branch that changes only `crates/` reruns no JS test.
- In a stack, branch k contains the changes of branches 1 to k. A target that branch k's changes do not reach has the same key as on branch k-1 and on `i2`. When the stack is rebased and pushed again, every branch whose tree did not change is a full hit.
- Two runs that compute the same action at the same moment both compute it. Bazel without remote execution does not wait for another client's in-flight action. A stack pushed all at once therefore reuses `i2`'s results and earlier pushes', and siblings share only what one of them finished first.

## Local development and keeping BUILD files current

Bazel runs only in CI. cargo, pnpm, turbo, bacon, rust-analyzer and the prek hooks are unchanged. Bazel everywhere would replace bacon's watch jobs, rust-analyzer's cargo project, turbo's `compile-libs` and `cargo-affected.sh` in the hooks, for no CI benefit: the cache is shared by CI runs, not by laptops.

The cost of CI-only Bazel is that a BUILD file can disagree with a manifest, and the developer learns it in CI. Each source of truth and its check:

- Third-party Rust dependencies: `Cargo.toml` and `Cargo.lock`. crate_universe regenerates `@crates` from them on every build, and `all_crate_deps()` reads them. A BUILD file never names a third-party crate, so the two cannot disagree.
- Workspace members: crate_universe fails the build when a workspace member's `Cargo.toml` is missing from `manifests` in `MODULE.bazel`, and names the label to add.
- Dependencies between workspace crates: written in BUILD files. A dependency missing from BUILD fails the Bazel compile with `unresolved import` naming the crate. An extra one costs only rebuilds.
- npm dependencies: `package.json` and `pnpm-lock.yaml`. `npm_link_all_packages` and `":node_modules"` read them, so a BUILD file never names an npm package except a tool whose `bin` it runs.
- Packages without a BUILD file: `scripts/check-bazel-packages.sh` fails when a directory with a `Cargo.toml` (outside `zed-extension`) or a pnpm workspace package has no `BUILD.bazel`. The `Bazel` job runs it first.
- `MODULE.bazel.lock` is committed. CI runs with `--lockfile_mode=error`. Only an edit to `MODULE.bazel` changes it, and whoever edits `MODULE.bazel` runs Bazel.

The script excludes `zed-extension` and `vscode-extension`, which stay plain jobs, and every crate under `relay-crates` except `intern`. No workspace includes those other relay crates and no job builds them today.

```bash
# from scripts/check-bazel-packages.sh
#!/usr/bin/env bash
# Fails when a Cargo or npm package that CI builds has no BUILD.bazel.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
missing=$(
  {
    git ls-files -- \
      ':(glob)**/Cargo.toml' ':(glob)**/package.json' \
      ':!:zed-extension/**' ':!:vscode-extension/**' ':!:relay-crates/**'
    git ls-files -- relay-crates/intern/Cargo.toml
  } | xargs -n1 dirname | sort -u | while read -r dir; do
    [[ -f "$dir/BUILD.bazel" ]] || echo "$dir"
  done
)
if [[ -n "$missing" ]]; then
  echo "These packages have no BUILD.bazel:"
  echo "$missing"
  exit 1
fi
```

Gazelle is not used. gazelle_rust is at 0.1.0 with no tagged releases, generates one target per source file by default, and does not support sources in subdirectories, which every crate here has (`src/**`). Its `generate_from_cargo` mode would produce the same `all_crate_deps()` BUILD files written above, with the workspace dependencies that the compile already checks. The JS Gazelle extension generates `ts_project` targets from imports, and no package here builds through `ts_project`.

## CI after the migration

```yaml
# from .github/workflows/ci.yml
  bazel:
    name: Bazel
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: bazel-contrib/setup-bazel@<sha> # pinned to a release commit
        with:
          bazelisk-cache: true
          bazelrc: |
            common:ci --remote_header=authorization=Basic ${{ secrets.BAZEL_REMOTE_CACHE_AUTH }}
      - run: ./scripts/check-bazel-packages.sh
      - run: bazel test --config=ci //...
      - run: bazel test --config=ci -c opt //crates/ts_graphql_react_isograph_cli:cli_test
      - run: cp -rL bazel-bin/docs-website/${{ github.ref == 'refs/heads/i2' && 'site_i2' || 'site' }} site
      - uses: actions/upload-artifact@v4
        with:
          name: docusaurus-build
          path: site/
          retention-days: 1
          if-no-files-found: error

  cli-linux-arm64:
    needs: [bazel]
    uses: ./.github/workflows/bazel-cli.yml
    with:
      os: ubuntu-24.04-arm
    secrets: inherit

  cli-macos-x64:
    needs: [bazel]
    uses: ./.github/workflows/bazel-cli.yml
    with:
      os: macos-15-intel
    secrets: inherit

  cli-macos-arm64:
    needs: [bazel]
    uses: ./.github/workflows/bazel-cli.yml
    with:
      os: macos-latest
    secrets: inherit

  cli-win-x64:
    needs: [bazel]
    uses: ./.github/workflows/bazel-cli.yml
    with:
      os: windows-latest
    secrets: inherit
```

```yaml
# from .github/workflows/bazel-cli.yml
on:
  workflow_call:
    inputs:
      os:
        required: true
        type: string

jobs:
  test:
    name: Test the isograph binary on ${{ inputs.os }}
    timeout-minutes: 30
    runs-on: ${{ inputs.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: bazel-contrib/setup-bazel@<sha> # the same commit as ci.yml
        with:
          bazelisk-cache: true
          bazelrc: |
            common:ci --remote_header=authorization=Basic ${{ secrets.BAZEL_REMOTE_CACHE_AUTH }}
      - run: bazel test --config=ci -c opt //crates/ts_graphql_react_isograph_cli:cli_test
        shell: bash
```

`rust.yml`, `js.yml`'s `babel-plugin` job, `pico-js.yml`, `build-website.yml` and `build-cli.yml` are deleted. `js.yml` keeps `prettier` and `lint`. `all-checks-passed` needs `bazel`, the four `cli-*` jobs, `prettier`, `lint`, `vscode-extension` and `zed-extension`. `deploy-website` and `deploy-i2-website` need `bazel` instead of `build-website`. The concurrency group and `on: push` are unchanged.

## Expected CI time

### Measured inputs

From `/private/tmp/claude-501/s/353310280937/scratchpad/ci/` (jobs from 2026-12-18 to 2026-12-20, before the rework in 3500f6711), medians over jobs that did work (longer than 25 s):

- macOS x64: build 395 s, test 219 s. macOS arm64: build 207 s, test 116 s. Windows: build 281 s, test 151 s. Linux x64: build 135 s, test 70 s. Linux arm64: build 113 s, test 59 s.
- The `cargo build --release` step alone: macOS x64 335.5 s, macOS arm64 167 s, Windows 226 s, Linux x64 110 s, Linux arm64 101 s. Every macOS build compiled the third-party crates: rust-cache saves only on `i2` and `main`, and a branch restores only its own and `main`'s entries.
- Per-test-job setup (checkout, toolchain, cache restore): macOS x64 16.5 s, macOS arm64 10.4 s, Windows 19.1 s, Linux 8.2 s.
- The end-to-end tests themselves run in 1 to 3 s once compiled.
- Other Linux jobs: cargo test 108 s, SWC plugin 136 s, clippy 60 s, clippy-cli 55 s, cargo fmt 29 s, prettier 26 s, lint 30 s, babel plugin 34 s, pico-js 393 s, website 55 s, vscode-extension 47 s, zed-extension 58 s.
- The 20-branch stack push at 2026-12-19T22:55Z created 47 runs (21 push, 26 pull-request). It took 150.4 min from the first run to the last job. Its macOS jobs ran 716 job-minutes. The org is on the Team plan: 5 concurrent macOS jobs, 60 jobs in total. 716 / 5 = 143 min, so macOS set the wall clock.

From a local build on an 18-core M5 Pro in the worktree, script at `/private/tmp/claude-501/s/353310280937/scratchpad/bazel/measure.sh`:

- Cold `cargo build --release` of the CLI: 27.2 s.
- Release rebuild after editing one file in `prelude`: 6.8 s; in `isograph_parser`: 6.4 s; in `isograph_compiler`: 6.2 s; in `isograph_cli`: 5.1 s. Third-party crates stay built, as the remote cache supplies them.
- The CLI end-to-end test binary rebuild after editing `isograph_parser`: 1.7 s. `cargo test --workspace --no-run` after the same edit: 2.3 s.

CI over local for the cold release build gives a per-platform scale factor: macOS x64 335.5 / 27.2 = 12.3, macOS arm64 167 / 27.2 = 6.1, Windows 226 / 27.2 = 8.3, Linux x64 110 / 27.2 = 4.0, Linux arm64 101 / 27.2 = 3.7. Applying it to an incremental rebuild overstates the CI time, because a cold build parallelizes over 18 local cores and a chain of workspace crates does not.

The time Bazel spends per job on startup, loading, analysis and fetching (`T_start`) is not measured. The estimates use 60 s for a job that builds only `cli_test`, 90 s for Windows, and 120 s for the Linux job that analyzes `//...`, including the npm packages. Step 2 measures it.

### After the rework, without Bazel

macOS per run, build and test in one job, one setup:

- x64: 395 + 219 - 16.5 = 597.5 s
- arm64: 207 + 116 - 10.4 = 312.6 s
- total: 910.1 s = 15.2 min

20-branch stack, 20 push runs: 20 × 15.2 = 304 macOS job-minutes, / 5 slots = 60.8 min. macOS starts after a run's Rust jobs, about 3 min in. Wall clock: about 64 min.

One push: Rust jobs (SWC plugin 136 s plus setup, about 2.5 min), then macOS x64 597.5 s = 10 min. About 12.5 min.

### With Bazel

Worst case for one run: every branch edits `prelude`, which every workspace crate depends on, including the end-to-end test binary.

- macOS x64: setup 16.5 + `T_start` 60 + release rebuild 6.8 × 12.3 = 84 + test binary 1.7 × 12.3 = 21 + tests 3 + result upload 5 = 189.5 s = 3.2 min
- macOS arm64: 10.4 + 60 + 6.8 × 6.1 = 41 + 1.7 × 6.1 = 10 + 3 + 5 = 129.4 s = 2.2 min
- macOS per run: 5.4 min. A run that changes no input of `cli_test`: 16.5 + 60 + 5 + 10.4 + 60 + 5 = 156.9 s = 2.6 min.
- Linux `Bazel` job: setup 8 + `T_start` 120 + fastbuild workspace rebuild 2.3 × 4.0 = 9 + clippy on the rebuilt crates, taken as twice the fastbuild rebuild, 18 + release CLI rebuild 6.8 × 4.0 = 27 + Rust tests, taken as 30 + the SWC plugin rebuild and its `@swc/core` test, taken as 40 = 252 s = 4.2 min. A branch that edits `libs/pico-js` adds the nine pico targets: 393 s of serial work today, at least 393 / 4 = 98 s on the runner's 4 vCPUs.
- Linux arm64: 8 + 60 + 6.8 × 3.7 = 25 + 1.7 × 3.7 = 6 + 3 + 5 = 107 s = 1.8 min.
- Windows: 19.1 + 90 + 6.8 × 8.3 = 56 + 1.7 × 8.3 = 14 + 3 + 5 = 187 s = 3.1 min. Windows does not exhaust its slots.

20-branch stack: 20 × 5.4 = 108 macOS job-minutes, / 5 slots = 21.6 min. The Linux pool carries, per run, 4.2 + 1.8 + 3.1 min of Bazel jobs plus 2.7 min of plain jobs (prettier 26 s, lint 30 s, vscode-extension 47 s, zed-extension 58 s): 11.8 min, × 20 = 236 job-minutes on 55 non-macOS slots = 4.3 min, which overlaps the first Linux jobs. macOS for a run starts after its 4.2 min `Bazel` job. Wall clock: 4.2 + 21.6 = about 26 min.

The same stack pushed again after a rebase that changes no tree: 20 × 2.6 = 52 / 5 = 10.4 min of macOS after a `Bazel` job of about 2.5 min (`T_start` plus hits): about 13 min.

One push: `Bazel` 4.2 min, then macOS x64 3.2 min. About 7.5 min.

A push that changes `Cargo.lock` or the Rust version invalidates the third-party crates. The first run on each platform pays the cold build, about what one run costs today. Every later run reads the new entries.

## Migration

Each step is one PR. Each leaves every existing job running until a later step deletes the jobs that Bazel replaced, so CI stays green throughout.

### Step 1: the cache server

No repository change. Provision the CPX21 in Hillsboro, run bazel-remote and Caddy, point `bazel-cache.isograph.dev` at it, and add the `BAZEL_REMOTE_CACHE_AUTH` secret. Done when `bazel build --remote_cache=grpcs://bazel-cache.isograph.dev --remote_header=...` of an empty workspace from a GitHub runner records a write in bazel-remote's metrics.

### Step 2: the root Cargo workspace on Linux x64

- `.bazelversion`, `MODULE.bazel` (rules_rust, crate_universe for `@crates`, toolchains_llvm), `MODULE.bazel.lock`, `.bazelrc`, `.bazelignore`, `rust-toolchain.toml`, `BUILD.bazel` at the root and in every root-workspace crate and `relay-crates/intern`, `refactors/pending/BUILD.bazel`.
- The `cli.rs` change to `isograph_bin`.
- `scripts/check-bazel-packages.sh`, checking only Cargo packages in this step.
- A `Bazel` job running `bazel test --config=ci //crates/... //relay-crates/...` and the `-c opt` `cli_test`. `all-checks-passed` needs it.
- The existing Rust jobs keep running.
- Done when the `Bazel` job passes, a second push of the same tree reports every test `(cached) PASSED`, a commit that changes only `Cargo.lock` passes `--lockfile_mode=error`, and `T_start` is recorded from the job log.

### Step 3: macOS under Bazel

- `apple_support` in `MODULE.bazel`. `bazel-cli.yml`. `cli-macos-x64` and `cli-macos-arm64` call it with `needs: [bazel]`.
- `build-cli.yml` remains for Linux arm64 and Windows.
- Done when both macOS jobs pass and a push that changes only `libs/` completes them with `cli_test` cached.

### Step 4: delete the replaced Rust jobs

- `rust.yml` loses `cargo-fmt`, `cargo-clippy`, `cargo-clippy-cli` and `cargo-test`. `cli-linux-x64` is deleted: the `Bazel` job's `-c opt` `cli_test` covers it.
- Done when `all-checks-passed` no longer names them and passes.

### Step 5: Linux arm64 and Windows under Bazel

- `cli-linux-arm64` and `cli-win-x64` call `bazel-cli.yml`. The Windows `startup` and `build` lines in `.bazelrc` take effect.
- `build-cli.yml` is deleted.
- Done when both pass and a second push reports `cli_test` cached on both.

### Step 6: JavaScript packages under Bazel

- rules_js, rules_nodejs and `npm_translate_lock` in `MODULE.bazel`. `BUILD.bazel` in the root and in `libs/isograph-disposable-types`, `libs/isograph-runtime`, `libs/isograph-babel-plugin`, `libs/pico-js`, `libs/puchi`, `demos/presidents`. The `cacheDir` change in both vitest configs. `check-bazel-packages.sh` checks pnpm packages too.
- The `Bazel` job runs `//...` minus `//crates/swc_isograph_plugin/...`, `//libs/isograph-swc-plugin/...` and `//docs-website/...`.
- `js.yml`'s `babel-plugin` job and `pico-js.yml` are deleted.
- Done when the nine pico targets, both puchi targets, the runtime, disposable-types and babel-plugin tests, every typecheck and the demo build pass, and a push that changes only `crates/` reports all of them cached.

### Step 7: the SWC plugin under Bazel

- `@swc_crates`, `with_cfg.bzl`, `platforms/BUILD.bazel`, `crates/swc_isograph_plugin/BUILD.bazel`, `libs/isograph-swc-plugin/BUILD.bazel`.
- `rust.yml` is deleted.
- Done when the native tests and the `@swc/core` wasm test pass, and the `rustc` command lines of `swc_ecma_ast` in the wasm configuration (`bazel aquery`) contain `--cfg=swc_ast_unknown`.

### Step 8: the website under Bazel

- `docs-website/BUILD.bazel`, `//demos/presidents:dist_for_site`, `//libs/pico-js:docs_markdown`, `//libs/puchi:readme`. The `Bazel` job runs `//...` and uploads `docusaurus-build`.
- `build-website.yml` is deleted. The deploy jobs need `bazel`.
- Done when `deploy-i2-website` deploys from an `i2` push and the site at `i2.isograph.dev` serves the presidents demo.

## Risks and their cost

- Flaky end-to-end tests. `cli.rs` sleeps to let the daemon settle and allows 10 s deadlines, and Bazel caches a pass. A flaky failure on one branch reruns only that target on the next push. Cost: none beyond today. `flaky = True` is not set, because it would hide the failure that `no-poll-in-tests.md` targets.
- `T_start` is larger than estimated. Analysis of `//...` with about 1,500 npm packages and 321 crates could take minutes on a 4 vCPU runner. Every estimate above moves by the difference, once per job. Cost: step 2 measures it. If it is above 3 min, the Linux job switches to `setup-bazel`'s `repository-cache` keyed on `MODULE.bazel.lock`, a half-day change.
- Transfer above the estimate. bazel-remote on a fixed-price VM absorbs it up to the €1 per TB overage. Cost: €1 per TB.
- The cache server is down. Bazel treats remote cache errors as cache misses and builds locally, so CI turns into cold builds: slow, not red. Cost: the VM is a single machine to patch and watch, about an hour a month.
- rules_rust APIs. `cargo_toml_env_vars` and `extract_cargo_lints` are recent additions. If the pinned rules_rust lacks either, `CARGO_PKG_VERSION` goes in `rustc_env` from a value in `//:version.bzl`, and the workspace clippy lints go in `.bazelrc` as `clippy_flag=-D...`, each a copy that a version bump or lint change edits in two places. Cost: half a day, and that duplication.
- `rustc_env` not overriding rules_rust's own `CARGO_MANIFEST_DIR`. Step 2 shows it: `prelude_test` fails to find the crates. The alternative is `workspace_root()` reading `TEST_SRCDIR` when it is set. Cost: one function and a review.
- Bazel on Windows. Long paths, symlinks and MSVC detection are the usual failures. Cost: step 5 can take days. Windows is not slot-limited, so `cli-win-x64` keeps `build-cli.yml` until step 5 passes.
- Two compilers. Developers now build with the pinned version too, through `rust-toolchain.toml`. A toolchain bump invalidates the whole Rust cache once. Cost: one cold run per platform per bump.
- Maintenance. rules_rust, rules_js and Bazel releases need upgrades, and a contributor who adds a crate edits `MODULE.bazel` and writes a `BUILD.bazel`. Cost: about 25 BUILD files of 20 to 60 lines each, and an upgrade PR a few times a year.

## Owner decisions

- Paying for the cache host: held option is bazel-remote on a Hetzner CPX21 in Hillsboro at about €35 per month, over Depot ($20 per month, 25 GB) and BuildBuddy (free tier too small, Team rate unpublished).
- The `bazel-cache.isograph.dev` DNS record and the `BAZEL_REMOTE_CACHE_AUTH` secret: held option is that the owner creates both, as the holder of the DNS and GitHub org accounts.
- Pinning Rust for local development through `rust-toolchain.toml`: held option is yes, at the version CI uses.
