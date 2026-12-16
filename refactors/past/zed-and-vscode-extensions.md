# Zed and VS Code extensions

Requires `refactors/past/vscode-extension.md` and `refactors/past/lsp-proxy.md` (both landed). Both editors start `isograph lsp`, the stdio proxy to the per-config daemon (`docs-website/docs/design-docs/event-model.md`). This file is the Zed extension, how the two extensions differ, and the Zed CI job.

Upstream isograph has no Zed extension. Its VS Code extension has the settings `isograph.pathToIsograph` and `isograph.pathToConfig` (`../isograph/vscode-extension/src/config.ts:6`) and passes `--config` when `pathToConfig` is set (`../isograph/vscode-extension/src/languageClient.ts:25`). i2's VS Code extension keeps both (`vscode-extension/src/config.ts:7`, `vscode-extension/src/languageClient.ts:20`). The Zed extension keeps `pathToConfig`. Zed's own `lsp.isograph.binary` setting takes the place of `pathToIsograph`.

## What the user does

The user runs `zed: install dev extension`, picks the `zed-extension` folder, and opens a project that has an isograph config. Zed starts `isograph lsp` when the first JavaScript, TypeScript or TSX file opens. Hover, completion, go to definition, references, formatting and diagnostics need no setting.

`iso` literals are colored after the user sets `semantic_tokens` to `combined` or `full` for those languages. Without that setting, Zed does not request semantic tokens and the `iso` literal stays a string.

`isograph` is found on the `PATH` of the project's shell environment. A user whose binary is elsewhere names it under Zed's standard `lsp.<server>.binary` setting:

```jsonc
// from zed-extension/README.md
{
  "lsp": {
    "isograph": {
      "binary": {
        "path": "/absolute/path/to/i2/target/debug/isograph",
        "arguments": ["lsp"]
      }
    }
  }
}
```

A project with no isograph config gets a server that fails to start. `isograph lsp` exits with status 1 and writes `no isograph.config.json, isograph.config.js, or isograph.config.ts at or above <folder>` to stderr. The VS Code extension behaves the same way once it has a binary.

## The extension

A Zed extension is a folder with an `extension.toml`. Its code is Rust compiled to `wasm32-wasip2`. Zed loads that wasm and calls `language_server_command` on it. The language server is a native process that Zed starts from the returned command. The extension registers one language server, `isograph`, on Zed's built-in languages. It defines no language and no grammar.

```
zed-extension/
  .gitignore
  Cargo.lock
  Cargo.toml
  README.md
  extension.toml
  src/lib.rs
```

```toml
# from zed-extension/extension.toml
id = "isograph"
name = "Isograph"
version = "0.0.1"
schema_version = 1
authors = ["Isograph"]
description = "Starts the Isograph language server for JavaScript and TypeScript files"
repository = "https://github.com/isographlabs/isograph"

[language_servers.isograph]
languages = ["JavaScript", "TypeScript", "TSX"]
```

The `languages` values are the `name` fields of Zed's built-in languages. Zed has no JSX language. Its JavaScript language owns `.js`, `.jsx`, `.mjs` and `.cjs` (`crates/grammars/src/javascript/config.toml:3` in Zed). The entry has no `name` key, because `LanguageServerManifestEntry` has no such field (`crates/extension/src/extension_manifest.rs:250` in Zed) and Zed shows the table key, `isograph`. The entry has no `language_ids` table, because the daemon does not read `languageId` from `textDocument/didOpen` (`crates/isograph_cli/src/adapter.rs:245`). Zed sends the lowercased language name, which is `javascript`, `typescript` or `tsx`.

```toml
# from zed-extension/Cargo.toml
[package]
name = "isograph"
version = "0.0.1"
edition = "2024"
license = "MIT"

# This crate is its own workspace. It compiles to wasm32-wasip2 only, and Zed
# builds it by running cargo in this directory.
[workspace]

[lib]
crate-type = ["cdylib"]

[dependencies]
prelude = { path = "../crates/prelude" }
serde = { version = "1.0", features = ["derive"] }
zed_extension_api = "0.7.0"
```

The crate is not a member of the i2 workspace. The empty `[workspace]` table makes it its own workspace root, which cargo requires for a package that sits under the i2 workspace root and is not one of its members. `Cargo.lock` is committed, as it is in Zed's own extension repositories (`zed-extensions/deno`, `zed-extensions/ruby`). `prelude` has no dependencies and compiles for `wasm32-wasip2`, so the crate uses `prelude::Postfix` like every other crate. The root `clippy.toml` applies, because clippy reads the nearest `clippy.toml` at or above the crate.

`zed_extension_api` 0.7.0 is the newest release on crates.io. Zed's main branch has 0.8.0, which is not published and which only Dev and Nightly builds of Zed accept. Zed 1.32.0 on the Stable channel accepts 0.0.1 through 0.7.0 (`crates/extension_host/src/wasm_host/wit.rs:66` and `crates/extension_host/src/wasm_host/wit/since_v0_6_0.rs:12` in Zed at tag `v1.32.0`). Zed 0.205.x is the oldest Zed that accepts 0.7.0.

```rust
// from zed-extension/src/lib.rs
use prelude::Postfix;
use serde::Deserialize;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree, serde_json};

struct IsographExtension;

impl zed::Extension for IsographExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let command = worktree.which("isograph").ok_or_else(|| {
            "`isograph` is not on the PATH of this project's shell environment. \
             Put it there, or set `lsp.isograph.binary.path` and \
             `lsp.isograph.binary.arguments` ([\"lsp\"]) in the Zed settings."
                .to_owned()
        })?;
        let config_arguments = path_to_config(language_server_id, worktree)?
            .into_iter()
            .flat_map(|path| ["--config".to_owned(), path]);
        zed::Command {
            command,
            args: std::iter::once("lsp".to_owned())
                .chain(config_arguments)
                .collect(),
            env: Vec::new(),
        }
        .wrap_ok()
    }
}

/// The value of `lsp.isograph.settings` in the Zed settings.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IsographSettings {
    path_to_config: Option<String>,
}

fn path_to_config(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<Option<String>> {
    LspSettings::for_worktree(language_server_id.as_ref(), worktree)?
        .settings
        .map(serde_json::from_value::<IsographSettings>)
        .transpose()
        .map_err(|error| format!("`lsp.isograph.settings` in the Zed settings: {error}"))?
        .and_then(|settings| settings.path_to_config)
        .wrap_ok()
}

zed::register_extension!(IsographExtension);
```

`fn new() -> Self` is required by `zed::Extension`. `language_server_command` is called by Zed each time it starts the server for a worktree. It returns `Err(String)` when no binary is found or when `lsp.isograph.settings` does not deserialize, and Zed logs that string. `path_to_config` returns `None` when the user has no `lsp.isograph.settings`, or has one without `pathToConfig`.

`IsographSettings` is a named-field struct with one field because serde reads the key `pathToConfig` from the field name.

## What Zed does around the extension

Each statement holds for Zed at tag `v1.32.0`, and the paths are in the Zed repository.

- When `lsp.isograph.binary.path` is set, Zed starts that path with `lsp.isograph.binary.arguments` (empty when unset) and does not call `language_server_command` (`crates/project/src/lsp_store.rs:787`). Zed 0.205.x has the same branch. The extension therefore does not read `binary.path`, because that code would never run. The user writes `"arguments": ["lsp"]` next to `path`, and writes `--config` there too. `isograph` with no subcommand is `isograph start`, which starts the daemon and exits.
- When `binary.path` is unset, Zed calls `language_server_command`, then replaces the returned arguments with `binary.arguments` if the user set them (`crates/project/src/lsp_store.rs:938`). The extension does not read `binary.arguments`.
- Zed builds the server's environment from the worktree's shell environment and adds the variables the extension returned (`crates/project/src/lsp_store.rs:934`). The extension returns no variables. The server needs that shell environment. To load an `isograph.config.js` or `isograph.config.ts`, the daemon runs `bun`, `deno`, `node` or another JavaScript runtime that it finds on `PATH` (`crates/isograph_cli/src/discover.rs:227`).
- Zed starts the server with the worktree root as its working directory, or the parent folder when the worktree is a single file (`crates/project/src/lsp_store.rs:608`, `crates/lsp/src/lsp.rs:525`). `isograph lsp` without `--config` finds the nearest config at or above that folder. A relative `pathToConfig` is relative to that folder.
- `worktree.which("isograph")` searches the `PATH` of the worktree's shell environment and returns an absolute path.
- Zed requests `textDocument/semanticTokens/full` from every server of the buffer that advertises it (`crates/project/src/lsp_store/semantic_tokens.rs:346`), so the `isograph` server is asked alongside the TypeScript server.
- `zed: install dev extension` runs `cargo build --target wasm32-wasip2 --release --target-dir <folder>/target` in the extension folder and writes `<folder>/extension.wasm` (`crates/extension/src/extension_builder.rs:215`). `zed-extension/.gitignore` lists `extension.wasm`. The root `.gitignore` already covers `target`.

## Comparison

Starting the server:

- VS Code: Node `LanguageClient` with `command`, `args` and `cwd`.
- Zed: `language_server_command` returns `zed::Command { command, args, env }`, and Zed starts that process on stdio. The process is the same `isograph lsp`.

Finding the binary:

- VS Code: `isograph.pathToIsograph`, or a walk up from the root folder for `node_modules/@isograph/compiler/artifacts/<platform>/isograph_cli`.
- Zed: `lsp.isograph.binary.path`, which Zed handles, or `worktree.which("isograph")`. The extension has no `node_modules/@isograph/compiler` lookup, because nothing in i2 produces that package.

The config:

- VS Code: `isograph.pathToConfig`, passed as `--config`. `isograph.rootDirectory` moves the working directory.
- Zed: `lsp.isograph.settings.pathToConfig`, passed as `--config`, when the extension builds the command. With `binary.path` set, the user writes `--config` in `binary.arguments`. The working directory is always the worktree root.

Which files:

- VS Code: `documentSelector` with four language ids.
- Zed: `languages = ["JavaScript", "TypeScript", "TSX"]` on the language server. Zed already has those languages and a TypeScript server for them. Isograph is one more server on them. A user who lists `language_servers` for a language without `"..."` does not get it.

Highlighting:

- VS Code: `editor.semanticHighlighting.enabled` defaults to on, and the client requests `textDocument/semanticTokens/full`.
- Zed: `semantic_tokens` defaults to `off`. The user sets `combined` or `full` per language, or Zed never asks. No extension API changes that setting. An extension can ship `semantic_token_rules.json` only next to a language it defines.

Settings:

- VS Code: `contributes.configuration` in `package.json`, read with `workspace.getConfiguration('isograph')`.
- Zed: `lsp.isograph` in the user's `settings.json` or in the project's `.zed/settings.json`, read with `LspSettings::for_worktree`.

Distribution:

- VS Code: vsce and Open VSX, `publish-isograph-extension.yml`.
- Zed: `zed: install dev extension` from this folder. Publishing to `zed-industries/extensions` is not part of this work.

## Highlighting mechanism

The tokens are `isograph_parser::IsographSemanticToken`, encoded as LSP semantic tokens and served on `textDocument/semanticTokens/full`. VS Code applies them by default. Zed applies them when `semantic_tokens` is not `off`.

The extension does not color anything. A TextMate grammar for VS Code or a tree-sitter grammar for Zed that parses iso literals inside template strings would be a second highlighter that diverges from the parser, and the repository has no tree-sitter grammar.

```jsonc
// from zed-extension/README.md
{
  "languages": {
    "JavaScript": { "semantic_tokens": "combined" },
    "TypeScript": { "semantic_tokens": "combined" },
    "TSX": { "semantic_tokens": "combined" }
  }
}
```

The setting applies to every server of the language, so the TypeScript server's semantic tokens are drawn too.

## README

`zed-extension/README.md` is for the user. Its sections are: what the extension does, installing it with `zed: install dev extension`, the `binary` block above with the reason `arguments` is required, the config (`pathToConfig`, and `--config` in `arguments` when `binary.path` is set), the `semantic_tokens` block above, the logs, and what to run after rebuilding the binary.

```jsonc
// from zed-extension/README.md
{
  "lsp": {
    "isograph": {
      "settings": {
        "pathToConfig": "packages/app/isograph.config.json"
      }
    }
  }
}
```

`dev: open language server logs` shows the LSP messages and the stderr of `isograph lsp`. `zed: open log` shows a failure to compile the extension and the `Err` of `language_server_command`. `isograph logs` in the project folder follows the daemon's log.

## CI

What CI asserts without an editor:

- The tests in `crates/isograph_cli/src/lsp_socket.rs` (`initialize_legend_token_type_15_is_keyword`, `semantic_tokens_after_did_open_read_the_buffer_over_disk`) and in `crates/ts_graphql_react_isograph_cli/tests/cli.rs` assert the daemon's LSP behavior.
- The test in Change 2 asserts that the messages an editor sends reach the daemon through the stdio proxy and that the answer comes back.
- The job in Change 1 asserts that the Zed crate is formatted, passes clippy for `wasm32-wasip2`, and links to a wasm file. Clippy performs the type check that `cargo check` performs. The release build is the command Zed runs on install.

What CI does not assert:

- CI does not run Zed or VS Code. No job asserts that Zed loads the wasm, calls `language_server_command`, or draws a token in the keyword color.

## Ordered changes

### Change 1: the Zed extension and its CI job

This change adds `zed-extension/` as above and this job, in one PR.

```yaml
# from .github/workflows/ci.yml
  zed-extension:
    name: zed-extension wasm
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      # The key hashes every input of the job. An exact hit means these inputs
      # already passed, and the remaining steps are skipped.
      - name: Check for a previous pass
        id: passed
        uses: actions/cache@v4
        with:
          path: .ci-passed
          key: passed-zed-extension-${{ hashFiles('zed-extension/**', 'crates/prelude/**', 'Cargo.toml', 'clippy.toml', 'rustfmt.toml', '.github/workflows/ci.yml') }}
      - name: Install Rust
        if: steps.passed.outputs.cache-hit != 'true'
        uses: actions-rust-lang/setup-rust-toolchain@v1
        with:
          toolchain: stable
          target: wasm32-wasip2
          components: rustfmt, clippy
      - name: Run cargo fmt --check
        if: steps.passed.outputs.cache-hit != 'true'
        run: cargo fmt --manifest-path zed-extension/Cargo.toml -- --check
      - name: Run cargo clippy
        if: steps.passed.outputs.cache-hit != 'true'
        run: cargo clippy --manifest-path zed-extension/Cargo.toml --target wasm32-wasip2 -- -D warnings
      - name: Build the wasm extension
        if: steps.passed.outputs.cache-hit != 'true'
        run: cargo build --manifest-path zed-extension/Cargo.toml --target wasm32-wasip2 --release
      - name: Record pass
        if: steps.passed.outputs.cache-hit != 'true'
        run: mkdir -p .ci-passed && touch .ci-passed/passed
```

`all-checks-passed.needs` appends `zed-extension`. The cache key hashes `crates/prelude/**` and the root `Cargo.toml` because the crate depends on `prelude`, which inherits its version, edition and lints from the i2 workspace.

### Change 2: an LSP test over stdio

No existing test sends `textDocument/didOpen` or a semantic token request through `isograph lsp`. `lsp_with_the_daemon_stopped_starts_it` sends only `initialize` through the proxy, and the semantic token tests in `cli.rs` connect to the daemon's TCP port. This test sends what an editor sends, through the binary an editor starts.

```rust
// from crates/ts_graphql_react_isograph_cli/tests/cli.rs
#[test]
fn lsp_on_stdio_returns_semantic_tokens_for_an_opened_document() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);
    write_message(
        &mut stdin,
        Message::Notification(lsp_server::Notification {
            method: Initialized::METHOD.to_owned(),
            params: serde_json::json!({}),
        }),
    );
    let uri = file_uri(source_path(daemon.reference(), "src/Home.ts").reference());
    write_message(
        &mut stdin,
        Message::Notification(lsp_server::Notification {
            method: DidOpenTextDocument::METHOD.to_owned(),
            params: serde_json::json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": "typescript",
                    "version": 1,
                    "text": CONTENTS
                }
            }),
        }),
    );
    let id = RequestId::from(2);
    write_message(
        &mut stdin,
        Message::Request(Request {
            id: id.clone(),
            method: SemanticTokensFullRequest::METHOD.to_owned(),
            params: serde_json::json!({ "textDocument": { "uri": uri } }),
        }),
    );
    let tokens = tokens_from_response(read_response(&mut stdout, id.reference()))
        .expect("the test opened this document");
    assert!(!tokens.is_empty());
    drop(stdin);
    child.wait().expect("the proxy exits");
}
```

The import `lsp_types::notification::{Initialized, Notification}` gains `DidOpenTextDocument`. `daemon_with_empty_source_files`, `write_initialize`, `read_initialize_result`, `write_message`, `read_response`, `tokens_from_response`, `source_path`, `file_uri` and `CONTENTS` exist in that file. The test does not poll: each read blocks on the proxy's stdout until the response arrives. `Daemon`'s `Drop` stops the daemon that `isograph lsp` started.

## Local iteration

The developer runs `zed: install dev extension` on `zed-extension/`, and `zed: rebuild dev extension` after a change to `src/lib.rs` or `extension.toml`. After a rebuild of the `isograph` binary, the developer runs `isograph restart` in the project folder, then `editor: restart language server`. `zed --foreground` prints Zed's log, and anything the extension prints, to the terminal.
