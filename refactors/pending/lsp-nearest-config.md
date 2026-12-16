# The language server finds the nearest config for each document

Supersedes `refactors/pending/vscode-config-discovery.md`.

## Requirement

The owner wrote "I think in both cases, we should automatically detect the nearest isograph config, so we shouldn't need to load it with the config in the root." and "both i.e. zed and vscode".

A user opens any folder in VS Code or Zed, for example the root of a monorepo. Every JavaScript or TypeScript file that has an isograph config at or above it gets hover, completion, go to definition, references, formatting, diagnostics and semantic tokens from the daemon of the nearest such config. The user sets nothing.

## What happens today

`isograph lsp` chooses one config when it starts. The config is `--config`, or the nearest config at or above the working directory of the process. `isograph lsp` starts that config's daemon, connects to it, and copies bytes between stdio and the socket. It does not parse LSP.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
use std::io::{self, Write, copy};
use std::net::TcpStream;
use std::process::{Command, ExitCode, ExitStatus, Stdio};
use std::thread;

use prelude::Postfix;

use crate::LspArgs;
use crate::discover::DiscoverError;

#[derive(Debug, thiserror::Error)]
enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn isograph start: {0}")]
    Spawn(io::Error),
    #[error("{0}")]
    Port(#[from] crate::discover::PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
}

struct FlushStdout(io::Stdout);

impl Write for FlushStdout {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.0.write(buf)?;
        self.0.flush()?;
        n.wrap_ok()
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[expect(clippy::print_stderr)]
pub fn run(args: &LspArgs) -> ExitCode {
    match start_daemon(args) {
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
        Ok(status) if !status.success() => exit_from_status(status),
        Ok(_) => match connect_pair(args) {
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
            Ok((to_daemon, from_daemon)) => copy_stdio(to_daemon, from_daemon),
        },
    }
}

fn start_daemon(args: &LspArgs) -> Result<ExitStatus, LspError> {
    let _ = crate::discover::instance_for_config_path(args.id.config.as_deref())?;
    let exe = std::env::current_exe().map_err(LspError::CurrentExe)?;
    let mut command = Command::new(exe);
    command
        .arg("start")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    if let Some(config) = args.id.config.as_deref() {
        command.arg("--config").arg(config);
    }
    command.status().map_err(LspError::Spawn)
}

fn connect_pair(args: &LspArgs) -> Result<(TcpStream, TcpStream), LspError> {
    let (_, instance) = crate::discover::instance_for_config_path(args.id.config.as_deref())?;
    let stream =
        crate::discover::connect_to_daemon(&crate::discover::port_file(instance.lock_file()))?;
    let to_daemon = stream.try_clone().map_err(LspError::Clone)?;
    (to_daemon, stream).wrap_ok()
}

fn exit_from_status(status: ExitStatus) -> ExitCode {
    match status.code() {
        Some(code) => u8::try_from(code)
            .map(ExitCode::from)
            .unwrap_or(ExitCode::FAILURE),
        None => ExitCode::FAILURE,
    }
}

fn copy_stdio(mut to_daemon: TcpStream, mut from_daemon: TcpStream) -> ! {
    thread::spawn(move || {
        let _ = copy(&mut io::stdin(), &mut to_daemon);
        std::process::exit(0);
    });
    let _ = copy(&mut from_daemon, &mut FlushStdout(io::stdout()));
    std::process::exit(0);
}
```

```rust
// from crates/isograph_cli/src/discover.rs
/// Returns the canonical path of the config that `flag` names, or of the
/// nearest isograph config at or above the current directory. The path is
/// canonical so that two paths to one file select the same daemon.
pub fn config_path(flag: Option<&Path>) -> Result<PathBuf, DiscoverError> {
    let named = match flag {
        Some(path) => path.to_owned(),
        None => {
            let start = std::env::current_dir()
                .map_err(|source| DiscoverError::NoCurrentDir(NoCurrentDir { source }))?;
            match nearest_config(start.reference()) {
                Some(found) => found,
                None => return DiscoverError::NotFound(ConfigNotFound { start }).wrap_err(),
            }
        }
    };
    named.canonicalize().map_err(|source| {
        DiscoverError::ConfigNotReadable(ConfigNotReadable {
            path: named,
            source,
        })
    })
}

fn nearest_config(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|dir| {
        CONFIG_FILE_NAMES
            .iter()
            .map(|name| dir.join(name))
            .find(|candidate| candidate.is_file())
    })
}
```

Both editors start the server in the folder that the user opened. VS Code uses the first workspace folder, joined with `isograph.rootDirectory` when that setting is present.

```ts
// from vscode-extension/src/extension.ts
  let rootPath = workspaceRoot();
  if (config.rootDirectory != null) {
    rootPath = path.join(rootPath, config.rootDirectory);
  }
```

```ts
// from vscode-extension/src/languageClient.ts
  const args = ['lsp'];

  if (config.pathToConfig != null) {
    args.push('--config');
    args.push(config.pathToConfig);
  }

  const serverOptions: ServerOptions = {
    options: {
      cwd: context.isographBinaryExecutionOptions.rootPath,
    },
    command: path.resolve(
      context.isographBinaryExecutionOptions.rootPath,
      context.isographBinaryExecutionOptions.binaryPath,
    ),
    args,
  };
```

Zed starts the command that the extension returns in the worktree root (Zed `crates/project/src/lsp_store.rs:608`, `crates/lsp/src/lsp.rs:525`, both at tag `v1.32.0`).

```rust
// from zed-extension/src/lib.rs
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
```

The consequences are these.

- A user who opens the root of this repository gets no language features in `demos/construction`, because no config exists at or above the root. The owner was told to open `demos/construction` as the Zed project. The VS Code form of the same workaround is checked in.
- A repository with two configs gets one of them at most.
- In a folder with no config, `isograph lsp` writes `no isograph.config.json, isograph.config.js, or isograph.config.ts at or above <folder>` to stderr and exits with status 1. Zed starts the server for every project that has a JavaScript or TypeScript file when `isograph` is on the `PATH`, so every such project without a config has an `isograph` server that fails to start.

```jsonc
// from .vscode/settings.json
  "isograph.rootDirectory": "./demos/construction",
  "isograph.pathToIsograph": "../../target/debug/isograph"
```

## Upstream isograph

Upstream is `../isograph`.

- Upstream `isograph lsp` reads `--config`, or `./isograph.config.json` in the working directory. It does not search parent folders (`crates/isograph_cli/src/main.rs:68-72`). A missing config is a panic (`crates/isograph_config/src/compilation_options.rs:140-153`).
- Upstream runs one language server process on stdio for one config (`crates/isograph_lsp/src/lib.rs:33-35`, `crates/isograph_lsp/src/server.rs:104-117`). It has no daemon and no proxy.
- Upstream answers `initialize` with a fixed `ServerCapabilities` value (`crates/isograph_lsp/src/server.rs:58-98`).
- Upstream sends one kind of request to the client, `window/showDocument`, with the constant id `"lsp-default-id"` (`crates/isograph_lsp/src/commands.rs:73-75`). It writes a response from the client to stderr and does nothing else with it (`crates/isograph_lsp/src/server.rs:160-162`).
- Upstream publishes diagnostics from its one process (`crates/isograph_lsp/src/server.rs:208-222`).
- Upstream ends the server loop when the config file changes, with the message "Shutting down language server. This is not currently supported" (`crates/isograph_lsp/src/server.rs:174-194`).
- Upstream ends the server loop when the connection breaks (`crates/isograph_lsp/src/server.rs:167-170`). No file under `crates/isograph_lsp/src` handles `shutdown`.
- The upstream VS Code extension has the settings `isograph.pathToConfig` and `isograph.rootDirectory` (`vscode-extension/package.json:41-58`). It starts one client in `workspace.rootPath` joined with `rootDirectory` (`vscode-extension/src/extension.ts:38-41`) and passes `--config` when `pathToConfig` is present (`vscode-extension/src/languageClient.ts:25-28`).
- Upstream has no Zed extension.

Upstream offers no pattern for several configs in one editor window. Each decision below states the upstream behavior that applies to it.

## Options

### (A) `isograph lsp` routes by document

The editor starts one `isograph lsp` per window, as today. The proxy parses LSP messages. For each opened document it finds the nearest config at or above the document, connects to that config's daemon, and sends every message about the document to that daemon. The daemons do not change.

This option meets the requirement in both editors with no extension code, because each editor already starts exactly one `isograph lsp` and sends it every JavaScript and TypeScript document. It also serves every other LSP client that starts `isograph lsp`. Its cost is that the proxy stops copying bytes. The proxy answers `initialize` itself, keeps the `didOpen` and the last `didChange` of each open document, and runs an event loop. The sections under "Design" trace each consequence.

### (B) The extension discovers configs and starts one server per config

In this option the extension finds every config under the opened folder and starts one `isograph lsp --config <path>` for each.

This option cannot meet the requirement in Zed. The facts are from Zed at tag `v1.32.0` and from `zed_extension_api` 0.7.0, which `zed-extension/Cargo.toml` uses.

- The extension's one hook is `language-server-command: func(language-server-id: string, worktree: borrow<worktree>) -> result<command, string>` (`crates/extension_api/wit/since_v0.6.0/extension.wit:92`). The hook receives no document path, so the extension cannot choose a config for a document.
- The `worktree` resource has `id`, `root-path`, `read-text-file`, `which` and `shell-env` (`extension.wit:66-77`). It has no function that lists a directory, so the extension cannot enumerate configs. An extension could run `find` through `process.wit:28`, which needs the `process:exec` capability in the manifest (`crates/extension/src/extension_manifest.rs:174`), and it would still return one command.
- Zed keys a running server by worktree, root path and adapter name (`crates/project/src/manifest_tree/server_tree.rs:180-185`). The root path of a document is the worktree root unless the document's language has a manifest name (`crates/project/src/manifest_tree.rs:178`). JavaScript, TypeScript and TSX have none (`crates/languages/src/lib.rs:167-185`). Only `pyproject.toml` and `Cargo.toml` have manifest providers (`crates/languages/src/lib.rs:308`), and a language that an extension defines gets `manifest_name: None` (`crates/extension_host/src/extension_host.rs:2410`). No export of the extension API registers a manifest provider.

Zed therefore runs exactly one `isograph` server per worktree, started in the worktree root, and an extension cannot change that.

In VS Code this option works, and `refactors/pending/vscode-config-discovery.md` describes it. Its costs are these.

- The walk for the nearest config exists a second time, in TypeScript, next to `nearest_config` in `crates/isograph_cli/src/discover.rs`.
- The extension runs one `LanguageClient` and one proxy process per config, and it needs a document selector per config. With nested configs the selectors overlap, and the extension has to exclude the inner folder from the outer client.
- A config that appears later needs a new client, so the extension watches the workspace and starts and stops clients.
- Zed and every other editor stay unserved, so option (A) is needed anyway.

### (C1) The server reads `workspaceFolders`

In this option the proxy reads `workspaceFolders` from `initialize`, searches those folders for configs, and starts their daemons at startup.

`workspaceFolders` names the folders that are open. It does not name the config that serves a document, so the nearest-config search for each document is still needed. The eager search walks `node_modules` and every build folder, and it starts daemons for configs whose files the user never opens. A document outside every workspace folder gets nothing. This option adds cost to (A) and removes none.

### (C2) One daemon serves several configs

In this option the daemon of the opened folder loads every config under it.

`docs-website/docs/design-docs/event-model.md:21` states "There is one isograph process per config file." The lock file, the port file and the verbs `start`, `stop`, `restart`, `status` and `logs` are per config. `CurrentWorkingDirectory` is one singleton in `IsographDb`, and every relative path in the database is relative to it. A daemon for several configs changes all of these, and `isograph start` in one project would have to find a daemon that another folder owns. The requirement does not need any of it.

### (C3) The proxy chooses the config of the first opened document

In this option the proxy waits for the first `didOpen`, connects to the daemon of that document's config, and then copies bytes as today.

A window with two configs gets the config of whichever document the editor happened to open first. A document under the other config is sent to the wrong daemon. The proxy has to parse messages until the first `didOpen` and has to replay `initialize`, so it pays most of the cost of (A).

### Held option

This doc holds (A). (B) cannot work in Zed. (C1) and (C3) do not select the right config for each document. (C2) breaks the rule of one process per config.

## What the user does and sees

The examples use this repository layout.

```text
repo/
  package.json
  apps/web/isograph.config.json
  apps/web/src/Home.tsx
  apps/admin/isograph.config.json
  apps/admin/src/Users.tsx
  scripts/build.ts
```

In every case the editor runs one `isograph lsp` process per window. In VS Code the extension starts it when it finds a binary (`isograph.pathToIsograph`, or `node_modules/@isograph/compiler` at or above the workspace folder). In Zed the extension starts it when `isograph` is on the `PATH` of the project's shell environment, or when `lsp.isograph.binary.path` is set.

### A repository with one config at its root

The user opens the repository folder. The user sets nothing. When the user opens the first JavaScript or TypeScript file, the proxy starts the daemon of the root config if it is not running, and the file gets every language feature. This is what the user sees today. The one difference is that the daemon starts when the first document opens. Today it starts when the editor starts the server.

### A monorepo root with two nested configs

The user opens `repo/`. The user sets nothing.

- The user opens `apps/web/src/Home.tsx`. The proxy starts the daemon of `apps/web/isograph.config.json`. Hover, completion, go to definition, references, formatting, diagnostics and semantic tokens for that file come from that daemon.
- The user opens `apps/admin/src/Users.tsx`. The proxy starts the daemon of `apps/admin/isograph.config.json`. The file is served by that daemon. `Home.tsx` is still served by the first daemon.
- `isograph status`, run in `apps/web` or in `apps/admin`, reports the daemon of that folder as running. The two daemons are the same processes that `isograph start` in each folder would start, and a terminal `isograph` command in either folder talks to the same daemon as the editor.
- Diagnostics appear for each open file from its own daemon.

Today the user sees no language features in either file, because `isograph lsp` exits with status 1.

When one config is at or above another, a document is served by the nearest one. With `repo/isograph.config.json` and `repo/apps/web/isograph.config.json`, `apps/web/src/Home.tsx` is served by the daemon of `apps/web/isograph.config.json` and `scripts/build.ts` by the daemon of `repo/isograph.config.json`.

### A file under no config

The user opens `scripts/build.ts` in the monorepo above. No config is at or above it. The file gets no isograph features. Every request about it is answered with `null`, which is a valid result of every request that the server advertises and means that there is no result. The editor shows no error and no message, and the proxy starts no daemon for it. Files under a config in the same window are not affected.

### A JavaScript project that does not use isograph

In Zed, with `isograph` on the `PATH`, Zed starts `isograph lsp` for every project with a JavaScript or TypeScript file. Today the process exits with status 1, so the server fails to start. With this design the process stays up, answers `initialize`, answers every request with `null`, starts no daemon, writes nothing to disk, and exits when Zed closes the project. The user sees a running `isograph` server in the language server list and nothing else. Without `isograph` on the `PATH`, the extension returns its existing error and Zed starts nothing, as today.

In VS Code the extension starts nothing when it finds no binary, as today. A user who has set `isograph.pathToIsograph` for the project gets the same idle server as in Zed.

### A config that appears, disappears or moves

The user creates `apps/docs/isograph.config.json` while `apps/docs/src/Page.tsx` is open. The editor reports the new file to the proxy, the proxy finds that `Page.tsx` now has a config, starts that config's daemon and opens the document in it. Language features appear without a restart of the language server. Deleting the config removes the features and clears the file's isograph diagnostics. Moving a config is a delete and a create. Both VS Code and Zed report these file changes. In an editor that does not, the document keeps the config that it had when it was opened, and closing and opening the document finds the new config.

### A config that cannot start a daemon

The user opens a file under a config that `isograph start` rejects, for example a config with a missing field. The editor shows one error message, "isograph could not start the daemon for /repo/apps/web/isograph.config.json: " followed by what `isograph start` wrote to stderr. Requests about files under that config are answered with `null`. Files under other configs are not affected. After the user fixes the config, the next file opened under that config starts the daemon, and so does any created or deleted config file that the editor reports. Editing the content of the broken config file is not such an event, so the user who fixes the file in place opens or reopens a document.

### `--config`

`isograph lsp --config <path>` sends every document to the daemon of that config, whatever folder the document is in. A user needs it for a config whose file name is not one of the three names that the search knows, or to force one config in a repository with several. An unreadable `--config` path is still an error on stderr and exit status 1 at startup.

## Design

`isograph lsp` becomes an event loop in `crates/isograph_cli/src/lsp_stdio.rs` with the same shape as the daemon's loop. `handle` is a pure function of `ProxyState` and a `ProxyEvent`, and it returns `Vec<ProxyEffect>`. `perform` runs one effect. `run_event_loop` receives an event, calls `handle`, and performs the returned effects. The loop does not match on the event or on the effect.

The design adds no `bool` field, parameter or return type, no `Arc`, `Mutex`, `Cell`, atomic, `static` or `thread_local!`, no custom trait, and no `panic!`, `unwrap`, `expect`, `unreachable!` or `todo!`. Threads communicate only through crossbeam channels. `thread::spawn` panics when the operating system refuses a thread, as it does in `crates/isograph_cli/src/lsp_socket.rs` today.

### The proxy parses messages

Upstream has one process that parses LSP. i2's proxy copies bytes, and `refactors/past/lsp-proxy.md` chose that because one connection needed no routing. Routing by document needs the method and the document URI of each message, so the proxy parses each message from stdin and from each daemon into `lsp_server::Message`. The proxy reads stdin with `read_message` from `crates/isograph_cli/src/lsp_socket.rs`, which the daemon uses for its sockets, and writes stdout with `Message::write`, which flushes. The proxy does not deserialize the params of a message into `lsp_types` structs. It reads `/textDocument/uri` from them as JSON. It also reads two capability fields from the `initialize` params, the `capabilities` of each daemon's `initialize` result, and the `uri` of `textDocument/publishDiagnostics`.

A frame on stdin that is not an LSP message ends the proxy with the read error on stderr and exit status 1.

### `initialize` and capabilities

Upstream answers `initialize` from a fixed `ServerCapabilities` value. The daemon does the same in `start_session`, and the value does not depend on the config.

At `initialize` no document is open, so no daemon is known. The proxy answers `initialize` itself with `server_capabilities()`, a function that change 1 extracts from `start_session`. The proxy and every daemon that the same binary starts therefore advertise the same capabilities. Capabilities are a function of the binary. A config cannot change them, and a design that makes them depend on a config would need dynamic registration for every feature.

The proxy keeps the editor's `initialize` request. When it connects to a daemon, it sends that request to the daemon unchanged, with the same id and the same params, waits for the response, and sends `initialized`. The daemon therefore receives the editor's real client capabilities, which `crates/isograph_cli/src/diagnostics.rs` reads before it publishes diagnostics. The editor's own `initialized` notification is not forwarded.

A daemon that an older or newer build started can advertise other capabilities than the proxy did. The proxy compares the `capabilities` of the daemon's response with its own value. When they differ it sends `window/showMessage` with type Warning and the text "The isograph daemon for <config> was started by another build of isograph. Run `isograph restart --config <config>`.", and it continues.

A request that arrives before `initialize` gets `ServerNotInitialized`, with the message format that `initialize_request` in `lsp_socket.rs` uses.

### The config of a document

Upstream uses one config for the process. Here `handle` cannot find a config, because the search reads the file system and `handle` is pure. The files on disk are state that the operating system owns, so the answer arrives as an event. `handle` returns the effect `FindConfig(uri)` at `didOpen`. `perform` runs the search and sends `ConfigFoundEvent { uri, config }` to the loop.

The search is `discover::config_for_document`. It converts the URI to a path, takes the folder that holds the document, and applies the existing `nearest_config` to it. At one folder the order is `isograph.config.json`, then `.js`, then `.ts`, as for every other verb. The result is canonical, so two paths to one file are one `ConfigPath` and one daemon. A URI that is not a `file:` URI has no config. A config file that passes `is_file()` and then fails `canonicalize()` also counts as no config.

The proxy does not check that the document is inside the config's source globs. The daemon decides what a document outside its globs gets, as it does today.

### Messages about a document

`OpenDocument` holds the `didOpen` notification as the editor sent it, the last `didChange` notification, and a `DocumentRoute`. The server advertises full document sync, so the last `didChange` carries the whole current text. `didOpen` followed by the last `didChange` gives a daemon the document and its current text at any later time. The proxy does not parse the text or the content changes. A `didChange` that is not one full-text change is still rejected by the daemon, as today.

A document is in one of three routes.

- `Finding` means that `FindConfig` has not answered. Requests and notifications about the document wait in the route.
- `NoConfig` means that no config serves the document.
- `Config(config)` means that the daemon of `config` serves the document.

A daemon is absent from `Session::daemons`, or `Connecting` with a queue of waiting messages, or `Connected` with the sender of its socket.

The list below states what the proxy does with each message from the editor.

- `initialize` is answered by the proxy.
- `exit` ends the proxy with status 0.
- `initialized` is consumed. With change 4 it makes the proxy register the config file watchers.
- `workspace/didChangeWatchedFiles` is consumed. With change 4 it makes the proxy search again for the config of every open document.
- `textDocument/didOpen` stores the document with route `Finding` and returns `FindConfig`.
- `textDocument/didChange` replaces the stored `didChange`. The proxy forwards it when the document's daemon is connected. Otherwise the daemon receives it after `didOpen` when it connects.
- `textDocument/didClose` removes the document. The proxy sends `didClose` to the daemon that has the document open, and answers the requests that wait in a `Finding` route with `null`.
- Any other request or notification whose params have a `textDocument.uri` string goes to the daemon of that document. It is forwarded when the daemon is connected, and it waits when the route is `Finding` or the daemon is `Connecting`. When the document is not open, has no config, or has a config whose daemon could not be started, a request is answered with `null` and a notification is dropped. Every request that the server advertises has `null` as a valid result. The requests are `textDocument/hover`, `textDocument/completion`, `textDocument/definition`, `textDocument/references`, `textDocument/documentHighlight`, `textDocument/formatting`, `textDocument/willSaveWaitUntil` and `textDocument/semanticTokens/full`.
- A request with no `textDocument.uri` is answered with `MethodNotFound` and the message "No handler registered for method '<method>'", which is the daemon's answer today (`method_not_found` in `crates/isograph_cli/src/state.rs`). `shutdown` is such a request.
- A notification with no `textDocument.uri` is dropped. `$/cancelRequest`, `$/setTrace`, `$/progress` and `workspace/didChangeConfiguration` are such notifications, and the daemon has no handler for any of them today.
- A response from the editor is dropped. The proxy's one request is the watcher registration, and neither outcome of it changes what the proxy does. Upstream logs a client response and does nothing else.

When `ConfigFoundEvent` arrives for a document in `Finding`, the proxy sets the route. With a config, it sends `didOpen`, the last `didChange` and the waiting messages to the config's daemon when that daemon is connected. When the daemon is absent, the proxy returns `ConnectDaemon` and the waiting messages move to the daemon's queue. When `DaemonConnectedEvent` arrives, the proxy sends `didOpen` and the last `didChange` of every document whose route is that config, and then the queue. With no config, the waiting requests are answered with `null`.

### Request ids

Upstream has one connection, so ids need no translation.

The proxy forwards each editor request with the editor's id, and forwards each daemon response to the editor unchanged. Each daemon connection carries requests from one editor only, so the editor's ids are unique on it. The daemon tracks outstanding requests per client (`LiveSession::outstanding`), and each connection is its own client.

The daemon sends no request to a client today. The proxy answers a request from a daemon with `MethodNotFound`, on that daemon's connection, and does not forward it. Forwarding such requests later needs a table in `Session` from an id that the proxy mints to the daemon and the daemon's id, because two daemons can use the same id. This doc does not build that table, because nothing would read it.

The proxy sends one request of its own, `client/registerCapability`, with the constant id `"isograph/watch-config-files"`. Upstream uses a constant id for its one server request.

### Diagnostics

Upstream publishes from one process. A daemon publishes diagnostics only for the documents that its client has open (`client_diagnostics` in `crates/isograph_cli/src/diagnostics.rs` walks `editor_buffer_paths_of_client`), and it publishes an empty list for a document that leaves that set. Each open document is open in at most one daemon, so two daemons do not publish for one URI while both serve it.

The proxy forwards a `textDocument/publishDiagnostics` notification unless its `uri` is an open document that the sending daemon does not serve. That case occurs after a document moves from one config to another, when the old daemon's last publications can arrive after the move. Every other notification from a daemon is forwarded unchanged.

When a document leaves a config's daemon, the proxy sends that daemon `didClose`. The proxy also sends the editor an empty `publishDiagnostics` for the document when the editor's `initialize` params have `capabilities.textDocument.publishDiagnostics`, because the rule above drops the old daemon's own empty publication.

### A config appears, disappears or moves

Upstream ends the language server when the config file changes.

Routes can become stale in three ways. A config is created at or below the folder of a document's current config. A document's config is deleted or renamed. A config is created above a document with no config. All three are creations or deletions of a file with one of the three config names.

The proxy does not watch the file system. After `initialized`, when the editor's `initialize` params have `capabilities.workspace.didChangeWatchedFiles.dynamicRegistration` equal to `true`, the proxy sends `client/registerCapability` with one watcher for each name in `CONFIG_FILE_NAMES`, with the glob `**/<name>`. VS Code (`vscode-languageclient` 9.0.1, `lib/common/fileSystemWatcher.js:24-25`) and Zed (`crates/lsp/src/lsp.rs:897-900`, `crates/project/src/lsp_store/dynamic_registration.rs:502`) both advertise and implement that registration. The editor then sends `workspace/didChangeWatchedFiles` when such a file is created, changed or deleted. The proxy is parked on its event channel, and that notification wakes it as an `EditorEvent`. Nothing polls.

On `workspace/didChangeWatchedFiles` the proxy returns `FindConfig` for every open document. It does not read the list of changes. Each `ConfigFoundEvent` is then compared with the document's route.

- The same config, with its daemon connected or connecting, changes nothing.
- The same config, with no daemon, returns `ConnectDaemon`. This is the retry after a failed start.
- Another config sends `didClose` to the old daemon, clears the diagnostics, and opens the document in the new daemon.
- No config, after a config, sends `didClose` to the old daemon and clears the diagnostics.
- A config, after no config, opens the document in that config's daemon.

The editor watches its workspace folders. A config that is created above the opened folder is therefore not reported, and the documents under it keep their route until they are closed and opened. The daemon ignores a change to the content of its config file today (`ChangedFileKind::Config => {}` in `crates/isograph_cli/src/watch.rs`). This doc does not change that.

### `--config`

`ProxyIo` holds a `Routing` value. `Routing::Nearest` is the search above. `Routing::Flag(config)` holds the canonical path of `--config`, and `perform` answers every `FindConfig` with it. `handle` is the same in both modes, and so are the lazy start, the queues and the failure handling.

`LspArgs` stops flattening `ConfigFlag`, because the help text of `ConfigFlag` describes a search from the current directory, which `isograph lsp` no longer performs.

### `ClientId` and editor buffers

The daemon does not change. `handle_client_connection` in `crates/isograph_cli/src/state.rs` mints one `ClientId` per connection. One editor window now has one connection, and so one `ClientId`, in each daemon that serves one of its documents. `EditorBufferKey { client, path }` is unchanged, and `path` stays relative to that daemon's config folder. A document's buffer exists only in the daemon of its nearest config. With nested configs, the outer daemon reads an inner document from disk when its own globs include it, as it does today for any file that no client has open.

When the proxy exits, every connection closes, and each daemon handles `ClientConnectionEvent::Gone` and removes that client's buffers, as today.

### `shutdown` and `exit`

Upstream handles neither. The daemon answers `shutdown` with `MethodNotFound` today (the test `shutdown_is_method_not_found_and_does_not_quit` in `lsp_socket.rs`), and the proxy exits when stdin ends.

The proxy keeps both behaviors. It answers `shutdown` with `MethodNotFound` itself, because `shutdown` names no document. It exits with status 0 on the `exit` notification and when stdin ends. It also exits with status 0 when a write to stdout fails. The daemons stay up.

### A daemon that cannot be started

`perform(ConnectDaemon)` starts a thread. The thread runs `isograph start --config <canonical path>` with the proxy's own executable, as today, and captures the child's stderr. The daemon itself does not inherit that pipe, because freddie starts the daemon with stdin, stdout and stderr set to null (`freddie/crates/freddie_cli/src/client.rs:237-239`). The thread then connects to the port, runs the `initialize` exchange, and sends `DaemonConnectedEvent`. Any failure before that is `DaemonConnectFailedEvent { config, error }`.

On that event the proxy removes the daemon entry, sends `window/showMessage` with type Error and the text "isograph could not start the daemon for <config>: <error>", and answers the queued requests with `null`. The documents keep the route `Config(config)`. A later `didOpen` under the same config, or a later `ConfigFoundEvent` for one of the documents, finds no daemon entry and connects again. The proxy does not retry on a timer.

Today a config that cannot start makes `isograph lsp` exit with the status of `isograph start`. With several configs in one window, one broken config must not end the server for the others.

### A daemon that closes its connection

Upstream ends its loop when the connection breaks. Today the proxy exits with status 0 when the daemon closes the socket, for example after `isograph stop` or `isograph restart`.

The connection thread sends `DaemonEvent::Closed(config)` when the daemon's side of the socket ends. The proxy removes the daemon entry. When an open document has that config as its route, the proxy exits with status 0. The editor then applies its own policy. `vscode-languageclient` starts a closed server again up to four times in three minutes (`lib/common/client.js:147-159`), and the new proxy starts the daemon again at the first `didOpen`. For Zed, `zed-extension/README.md` already tells the user to run `editor: restart language server` after `isograph restart`. When no open document has that config, the proxy continues, and a later `didOpen` under the config connects again.

A request that is in flight to a daemon that closes while no document under it is open gets no response.

### Threads and channels

- The main thread runs `run_event_loop`. It is parked in `recv` on the one unbounded `ProxyEvent` channel. It writes to stdout.
- One thread reads stdin and sends `EditorEvent`s. Its last event is `Closed` or `Unreadable`.
- Each daemon connection has one thread that starts and connects, and then forwards the daemon's messages as `DaemonEvent`s. Its last event is `ConnectFailed` or `Closed`. `socket_transport` adds a reader thread and a writer thread for the socket, as on the daemon's side.

`ProxyEffect::SendToDaemon` carries a clone of the sender of that daemon's writer thread. The channel has capacity 0, so `perform` returns when the writer thread has taken the message. The daemon's reader thread reads its socket without waiting for the daemon's event loop, so the writer does not stay blocked.

When the loop ends, `run` returns and the process exits. The other threads end with the process.

## Code

### `crates/isograph_cli/src/lsp_socket.rs`

Change 1 extracts `server_capabilities`. The body is the value that `start_session` builds today, unchanged.

#### Before

```rust
// from crates/isograph_cli/src/lsp_socket.rs
/// Runs the initialize handshake, sends `Started` to the event loop, and
/// returns the `ClientId` that `handle` assigns.
fn start_session(
    connection: &lsp_server::Connection,
    event_tx: &tokio::sync::mpsc::UnboundedSender<crate::event::IsographEvent>,
) -> Result<isograph_compiler::ClientId, StartSessionError> {
    let capabilities = serde_json::to_value(lsp_types::ServerCapabilities {
        semantic_tokens_provider:
            lsp_types::SemanticTokensServerCapabilities::SemanticTokensOptions(
                lsp_types::SemanticTokensOptions {
                    work_done_progress_options: lsp_types::WorkDoneProgressOptions::default(),
                    legend: isograph_lsp::semantic_token_legend(),
                    range: None,
                    full: lsp_types::SemanticTokensFullOptions::Bool(true).wrap_some(),
                },
            )
            .wrap_some(),
        document_formatting_provider: lsp_types::OneOf::Left(true).wrap_some(),
        hover_provider: lsp_types::HoverProviderCapability::Simple(true).wrap_some(),
        definition_provider: lsp_types::OneOf::Left(true).wrap_some(),
        document_highlight_provider: lsp_types::OneOf::Left(true).wrap_some(),
        completion_provider: lsp_types::CompletionOptions {
            trigger_characters: ('a'..='z')
                .chain('A'..='Z')
                .chain(std::iter::once('_'))
                .map(String::from)
                .collect::<Vec<_>>()
                .wrap_some(),
            ..Default::default()
        }
        .wrap_some(),
        references_provider: lsp_types::OneOf::Left(true).wrap_some(),
        text_document_sync: lsp_types::TextDocumentSyncCapability::Options(
            lsp_types::TextDocumentSyncOptions {
                open_close: true.wrap_some(),
                change: lsp_types::TextDocumentSyncKind::FULL.wrap_some(),
                will_save_wait_until: true.wrap_some(),
                ..Default::default()
            },
        )
        .wrap_some(),
        ..Default::default()
    })
    .map_err(StartSessionError::SerializeCapabilities)?;
    let params = initialize(connection, capabilities)?;
```

#### After

```rust
// from crates/isograph_cli/src/lsp_socket.rs
/// The capabilities that `initialize` advertises. They do not depend on the
/// config.
pub(crate) fn server_capabilities() -> lsp_types::ServerCapabilities {
    lsp_types::ServerCapabilities {
        semantic_tokens_provider:
            lsp_types::SemanticTokensServerCapabilities::SemanticTokensOptions(
                lsp_types::SemanticTokensOptions {
                    work_done_progress_options: lsp_types::WorkDoneProgressOptions::default(),
                    legend: isograph_lsp::semantic_token_legend(),
                    range: None,
                    full: lsp_types::SemanticTokensFullOptions::Bool(true).wrap_some(),
                },
            )
            .wrap_some(),
        document_formatting_provider: lsp_types::OneOf::Left(true).wrap_some(),
        hover_provider: lsp_types::HoverProviderCapability::Simple(true).wrap_some(),
        definition_provider: lsp_types::OneOf::Left(true).wrap_some(),
        document_highlight_provider: lsp_types::OneOf::Left(true).wrap_some(),
        completion_provider: lsp_types::CompletionOptions {
            trigger_characters: ('a'..='z')
                .chain('A'..='Z')
                .chain(std::iter::once('_'))
                .map(String::from)
                .collect::<Vec<_>>()
                .wrap_some(),
            ..Default::default()
        }
        .wrap_some(),
        references_provider: lsp_types::OneOf::Left(true).wrap_some(),
        text_document_sync: lsp_types::TextDocumentSyncCapability::Options(
            lsp_types::TextDocumentSyncOptions {
                open_close: true.wrap_some(),
                change: lsp_types::TextDocumentSyncKind::FULL.wrap_some(),
                will_save_wait_until: true.wrap_some(),
                ..Default::default()
            },
        )
        .wrap_some(),
        ..Default::default()
    }
}

/// Runs the initialize handshake, sends `Started` to the event loop, and
/// returns the `ClientId` that `handle` assigns.
fn start_session(
    connection: &lsp_server::Connection,
    event_tx: &tokio::sync::mpsc::UnboundedSender<crate::event::IsographEvent>,
) -> Result<isograph_compiler::ClientId, StartSessionError> {
    let capabilities = serde_json::to_value(server_capabilities())
        .map_err(StartSessionError::SerializeCapabilities)?;
    let params = initialize(connection, capabilities)?;
```

The rest of `start_session` is unchanged.

Change 3 makes four items of this file visible to the crate, with no other change. `socket_transport`, `IoThreads`, `ReadMessageError` and `read_message` each gain `pub(crate)`.

#### Before

```rust
// from crates/isograph_cli/src/lsp_socket.rs
fn socket_transport(
    stream: TcpStream,
) -> io::Result<(Sender<Message>, Receiver<Message>, IoThreads)> {
```

```rust
// from crates/isograph_cli/src/lsp_socket.rs
/// Returns `None` at the end of the stream.
fn read_message(reader: &mut impl BufRead) -> Result<Option<Message>, ReadMessageError> {
```

#### After

```rust
// from crates/isograph_cli/src/lsp_socket.rs
pub(crate) fn socket_transport(
    stream: TcpStream,
) -> io::Result<(Sender<Message>, Receiver<Message>, IoThreads)> {
```

```rust
// from crates/isograph_cli/src/lsp_socket.rs
/// Returns `None` at the end of the stream.
pub(crate) fn read_message(
    reader: &mut impl BufRead,
) -> Result<Option<Message>, ReadMessageError> {
```

### `crates/isograph_cli/src/adapter.rs`

Change 3 makes `file_path` visible to the crate. Its body is unchanged.

#### Before

```rust
// from crates/isograph_cli/src/adapter.rs
fn file_path(uri: &lsp_types::Uri) -> Result<PathBuf, UriPathError> {
    url::Url::parse(uri.as_str())?
        .to_file_path()
        .map_err(|()| UriPathError::NotAFileUri)
}
```

#### After

```rust
// from crates/isograph_cli/src/adapter.rs
pub(crate) fn file_path(uri: &lsp_types::Uri) -> Result<PathBuf, UriPathError> {
    url::Url::parse(uri.as_str())?
        .to_file_path()
        .map_err(|()| UriPathError::NotAFileUri)
}
```

### `crates/isograph_cli/src/discover.rs`

Change 2 adds `ConfigPath`, `canonical_config_path` and `named_instance`, and `config_path` and `instance_for_config_path` call them. Their signatures and results are unchanged. Change 3 adds `config_for_document` and `instance`, which `lsp_stdio.rs` calls. `nearest_config` is unchanged.

`canonical_config_path` returns `ConfigNotReadable`, the payload of the one `DiscoverError` variant that it can produce. `instance` takes a `ConfigPath`, so a caller cannot ask for the daemon of a path that is not canonical. Neither new function takes an `Option`.

#### Before

```rust
// from crates/isograph_cli/src/discover.rs
/// Returns the canonical path of the config that `flag` names, or of the
/// nearest isograph config at or above the current directory. The path is
/// canonical so that two paths to one file select the same daemon.
pub fn config_path(flag: Option<&Path>) -> Result<PathBuf, DiscoverError> {
    let named = match flag {
        Some(path) => path.to_owned(),
        None => {
            let start = std::env::current_dir()
                .map_err(|source| DiscoverError::NoCurrentDir(NoCurrentDir { source }))?;
            match nearest_config(start.reference()) {
                Some(found) => found,
                None => return DiscoverError::NotFound(ConfigNotFound { start }).wrap_err(),
            }
        }
    };
    named.canonicalize().map_err(|source| {
        DiscoverError::ConfigNotReadable(ConfigNotReadable {
            path: named,
            source,
        })
    })
}
```

```rust
// from crates/isograph_cli/src/discover.rs
pub fn instance_for_config_path(flag: Option<&Path>) -> Result<(PathBuf, Instance), DiscoverError> {
    let config_path = config_path(flag)?;
    let instance = Instance::named(
        "isograph",
        slug(config_path.reference()),
        config_path.display().to_string(),
    )?;
    (config_path, instance).wrap_ok()
}
```

#### After

```rust
// from crates/isograph_cli/src/discover.rs
/// The canonical path of an isograph config file. Two paths to one file are
/// one `ConfigPath`, so they select the same daemon.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ConfigPath(pub PathBuf);

/// Returns the canonical path of the config that `flag` names, or of the
/// nearest isograph config at or above the current directory. The path is
/// canonical so that two paths to one file select the same daemon.
pub fn config_path(flag: Option<&Path>) -> Result<PathBuf, DiscoverError> {
    let named = match flag {
        Some(path) => path.to_owned(),
        None => {
            let start = std::env::current_dir()
                .map_err(|source| DiscoverError::NoCurrentDir(NoCurrentDir { source }))?;
            match nearest_config(start.reference()) {
                Some(found) => found,
                None => return DiscoverError::NotFound(ConfigNotFound { start }).wrap_err(),
            }
        }
    };
    canonical_config_path(named.reference())
        .map(|config| config.0)
        .map_err(DiscoverError::ConfigNotReadable)
}

/// Returns the canonical path of the config file at `named`.
pub(crate) fn canonical_config_path(named: &Path) -> Result<ConfigPath, ConfigNotReadable> {
    named
        .canonicalize()
        .map(ConfigPath)
        .map_err(|source| ConfigNotReadable {
            path: named.to_owned(),
            source,
        })
}

/// Returns the nearest isograph config at or above the directory that holds
/// `document`. The document itself does not have to exist.
pub(crate) fn config_for_document(document: &Path) -> Option<ConfigPath> {
    let found = nearest_config(document.parent()?)?;
    canonical_config_path(found.reference()).ok()
}

pub fn instance_for_config_path(flag: Option<&Path>) -> Result<(PathBuf, Instance), DiscoverError> {
    let config_path = config_path(flag)?;
    let instance = named_instance(config_path.reference())?;
    (config_path, instance).wrap_ok()
}

/// Returns the daemon instance of `config`.
pub(crate) fn instance(config: &ConfigPath) -> Result<Instance, freddie_cli::NoUserDir> {
    named_instance(config.0.reference())
}

fn named_instance(config_path: &Path) -> Result<Instance, freddie_cli::NoUserDir> {
    Instance::named(
        "isograph",
        slug(config_path),
        config_path.display().to_string(),
    )
}
```

### `crates/isograph_cli/src/lib.rs`

#### Before

```rust
// from crates/isograph_cli/src/lib.rs
    /// Speak LSP on stdio with the daemon for this config.
    Lsp(LspArgs),
}

#[derive(clap::Args, Debug)]
struct LspArgs {
    #[command(flatten)]
    pub id: ConfigFlag,

    /// Ignored. vscode-languageclient appends this when the transport is stdio.
    #[arg(long, hide = true)]
    pub stdio: bool,
}
```

#### After

```rust
// from crates/isograph_cli/src/lib.rs
    /// Speak LSP on stdio. Each document is served by the daemon of its
    /// nearest config.
    Lsp(LspArgs),
}

#[derive(clap::Args, Debug)]
struct LspArgs {
    /// Path to the isograph config that serves every document. When absent,
    /// each document is served by the nearest isograph.config.json, .js, or
    /// .ts at or above it.
    #[arg(long)]
    pub config: Option<std::path::PathBuf>,

    /// Ignored. vscode-languageclient appends this when the transport is stdio.
    #[arg(long, hide = true)]
    pub stdio: bool,
}
```

`stdio` is an existing clap flag. `lsp_stdio::run(args.reference())` in the dispatch is unchanged.

### `crates/isograph_cli/src/lsp_stdio.rs`

Change 3 replaces the whole file, which "What happens today" quotes. `FlushStdout`, `connect_pair`, `exit_from_status` and `copy_stdio` are removed. `LspError` loses `CurrentExe`, `Spawn`, `Port` and `Clone`, which move to `ConnectError` with the same messages. `start_daemon` keeps its nested `isograph start`, always passes the canonical `--config`, and captures stderr. `run` keeps its signature. The new file follows in file order. The functions `watch_config_files` and `find_configs`, the constant `WATCH_CONFIG_FILES`, and the two arms of `on_notification` that call those functions belong to change 4. In change 3 the methods `initialized` and `workspace/didChangeWatchedFiles` have no arm of their own, so both notifications are dropped by the last arm.

The events and the effects come first.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
use std::collections::BTreeMap;
use std::collections::btree_map::{Entry, VacantEntry};
use std::io;
use std::ops::ControlFlow;
use std::process::{Command, ExitCode, Stdio};
use std::thread;

use crossbeam::channel::{Receiver, Sender, unbounded};
use lsp_server::{ErrorCode, Message, RequestId, Response, ResponseError};
use lsp_types::notification::{
    DidChangeTextDocument, DidChangeWatchedFiles, DidCloseTextDocument, DidOpenTextDocument, Exit,
    Initialized, Notification, PublishDiagnostics, ShowMessage,
};
use lsp_types::request::{Initialize, RegisterCapability, Request};
use prelude::Postfix;

use crate::LspArgs;
use crate::discover::{ConfigPath, DiscoverError, PortError};
use crate::lsp_socket::ReadMessageError;

/// The id of the proxy's one request to the editor, and of the registration
/// that the request makes.
const WATCH_CONFIG_FILES: &str = "isograph/watch-config-files";

/// A document URI as the editor wrote it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct DocumentUri(pub String);

#[derive(Debug, derive_more::From)]
pub(crate) enum ProxyEvent {
    #[from]
    Editor(EditorEvent),
    #[from]
    Daemon(DaemonEvent),
    #[from]
    ConfigFound(ConfigFoundEvent),
}

#[derive(Debug)]
pub(crate) enum EditorEvent {
    Message(Message),
    /// Stdin reached its end.
    Closed,
    /// A frame on stdin was not an LSP message.
    Unreadable(ReadMessageError),
}

#[derive(Debug)]
pub(crate) enum DaemonEvent {
    Connected(DaemonConnectedEvent),
    ConnectFailed(DaemonConnectFailedEvent),
    Message(DaemonMessageEvent),
    /// The daemon of this config closed the connection.
    Closed(ConfigPath),
}

#[derive(Debug)]
pub(crate) struct DaemonConnectedEvent {
    pub config: ConfigPath,
    pub sender: Sender<Message>,
    /// The `capabilities` of the daemon's answer to `initialize`.
    pub capabilities: serde_json::Value,
}

#[derive(Debug)]
pub(crate) struct DaemonConnectFailedEvent {
    pub config: ConfigPath,
    pub error: String,
}

#[derive(Debug)]
pub(crate) struct DaemonMessageEvent {
    pub config: ConfigPath,
    pub message: Message,
}

#[derive(Debug)]
pub(crate) struct ConfigFoundEvent {
    pub uri: DocumentUri,
    /// `None` when no config serves the document.
    pub config: Option<ConfigPath>,
}

#[derive(Debug)]
pub(crate) enum ProxyEffect {
    SendToEditor(Message),
    SendToDaemon(SendToDaemonEffect),
    FindConfig(DocumentUri),
    ConnectDaemon(ConnectDaemonEffect),
    Exit(ExitEffect),
}

#[derive(Debug)]
pub(crate) enum ExitEffect {
    /// The process exits with code 0.
    Finished,
    /// The process writes the error to stderr and exits with code 1.
    UnreadableStdin(ReadMessageError),
}

#[derive(Debug)]
pub(crate) struct SendToDaemonEffect {
    pub sender: Sender<Message>,
    pub message: Message,
}

#[derive(Debug)]
pub(crate) struct ConnectDaemonEffect {
    pub config: ConfigPath,
    /// The editor's `initialize` request.
    pub initialize: lsp_server::Request,
}
```

`DaemonConnectFailedEvent::error` is a `String` because `handle` only shows it to the user. The typed `ConnectError` is rendered once, on the thread that produced it.

The state follows. `ProxyState::capabilities` is the JSON that the proxy advertised, kept for the comparison with each daemon. `Phase` makes a document or a daemon before `initialize` unrepresentable.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
pub(crate) struct ProxyState {
    /// The JSON of `server_capabilities()`.
    capabilities: serde_json::Value,
    phase: Phase,
}

impl ProxyState {
    pub(crate) fn new(capabilities: serde_json::Value) -> Self {
        Self {
            capabilities,
            phase: Phase::AwaitingInitialize,
        }
    }
}

enum Phase {
    AwaitingInitialize,
    Running(Session),
}

struct Session {
    /// The editor's `initialize` request. Each daemon receives a copy.
    initialize: lsp_server::Request,
    documents: BTreeMap<DocumentUri, OpenDocument>,
    daemons: BTreeMap<ConfigPath, DaemonConnection>,
}

struct OpenDocument {
    did_open: lsp_server::Notification,
    /// The last `didChange`. Full document sync puts the whole text in it.
    did_change: Option<lsp_server::Notification>,
    route: DocumentRoute,
}

enum DocumentRoute {
    /// `FindConfig` has not answered. The messages wait for the answer.
    Finding(Vec<DocumentMessage>),
    NoConfig,
    Config(ConfigPath),
}

enum DaemonConnection {
    /// `ConnectDaemon` has not answered. The messages wait for the connection.
    Connecting(Vec<DocumentMessage>),
    Connected(Sender<Message>),
}

/// A request or a notification whose params name a document.
#[derive(Debug, derive_more::From)]
enum DocumentMessage {
    #[from]
    Request(lsp_server::Request),
    #[from]
    Notification(lsp_server::Notification),
}

impl DocumentMessage {
    fn into_message(self) -> Message {
        match self {
            DocumentMessage::Request(request) => request.to(),
            DocumentMessage::Notification(notification) => notification.to(),
        }
    }
}
```

`handle` and the functions for messages from the editor follow. `handle` is the only caller of `on_editor`, `on_daemon` and `on_config_found`.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
fn no_effects() -> Vec<ProxyEffect> {
    Vec::new()
}

pub(crate) fn handle(state: &mut ProxyState, event: ProxyEvent) -> Vec<ProxyEffect> {
    match event {
        ProxyEvent::Editor(editor) => on_editor(state, editor),
        ProxyEvent::Daemon(daemon) => on_daemon(state, daemon),
        ProxyEvent::ConfigFound(found) => on_config_found(state, found),
    }
}

fn on_editor(state: &mut ProxyState, event: EditorEvent) -> Vec<ProxyEffect> {
    match event {
        EditorEvent::Closed => ProxyEffect::Exit(ExitEffect::Finished).wrap_vec(),
        EditorEvent::Unreadable(error) => {
            ProxyEffect::Exit(ExitEffect::UnreadableStdin(error)).wrap_vec()
        }
        EditorEvent::Message(message) => match &mut state.phase {
            Phase::AwaitingInitialize => before_initialize(state, message),
            Phase::Running(session) => after_initialize(session, message),
        },
    }
}

fn before_initialize(state: &mut ProxyState, message: Message) -> Vec<ProxyEffect> {
    match message {
        Message::Request(request) if request.method == Initialize::METHOD => {
            let response = Response {
                id: request.id.clone(),
                result: serde_json::json!({ "capabilities": state.capabilities }).wrap_some(),
                error: None,
            };
            state.phase = Phase::Running(Session {
                initialize: request,
                documents: BTreeMap::new(),
                daemons: BTreeMap::new(),
            });
            ProxyEffect::SendToEditor(response.to()).wrap_vec()
        }
        Message::Request(request) => ProxyEffect::SendToEditor(error_response(
            request.id.clone(),
            ErrorCode::ServerNotInitialized,
            format!("expected initialize request, got {request:?}"),
        ))
        .wrap_vec(),
        Message::Notification(notification) if notification.method == Exit::METHOD => {
            ProxyEffect::Exit(ExitEffect::Finished).wrap_vec()
        }
        Message::Notification(_) | Message::Response(_) => no_effects(),
    }
}

fn after_initialize(session: &mut Session, message: Message) -> Vec<ProxyEffect> {
    match message {
        Message::Request(request) => on_request(session, request),
        Message::Notification(notification) => on_notification(session, notification),
        Message::Response(_) => no_effects(),
    }
}

fn on_request(session: &mut Session, request: lsp_server::Request) -> Vec<ProxyEffect> {
    match document_uri(request.params.reference()) {
        Some(uri) => route(session, uri.reference(), request.to()),
        None => ProxyEffect::SendToEditor(method_not_found(request)).wrap_vec(),
    }
}

fn on_notification(
    session: &mut Session,
    notification: lsp_server::Notification,
) -> Vec<ProxyEffect> {
    match notification.method.as_str() {
        Exit::METHOD => ProxyEffect::Exit(ExitEffect::Finished).wrap_vec(),
        Initialized::METHOD => watch_config_files(session),
        DidChangeWatchedFiles::METHOD => find_configs(session),
        DidOpenTextDocument::METHOD => did_open(session, notification),
        DidChangeTextDocument::METHOD => did_change(session, notification),
        DidCloseTextDocument::METHOD => did_close(session, notification),
        _ => match document_uri(notification.params.reference()) {
            Some(uri) => route(session, uri.reference(), notification.to()),
            None => no_effects(),
        },
    }
}

fn document_uri(params: &serde_json::Value) -> Option<DocumentUri> {
    params
        .pointer("/textDocument/uri")?
        .as_str()
        .map(|uri| DocumentUri(uri.to_owned()))
}

/// Asks the editor to send `workspace/didChangeWatchedFiles` for the config
/// file names, when the editor accepts that registration.
fn watch_config_files(session: &Session) -> Vec<ProxyEffect> {
    let dynamic_registration = session
        .initialize
        .params
        .pointer("/capabilities/workspace/didChangeWatchedFiles/dynamicRegistration");
    if !matches!(dynamic_registration, Some(serde_json::Value::Bool(true))) {
        return no_effects();
    }
    let watchers = crate::discover::CONFIG_FILE_NAMES
        .iter()
        .map(|name| serde_json::json!({ "globPattern": format!("**/{name}") }))
        .collect::<Vec<_>>();
    ProxyEffect::SendToEditor(
        lsp_server::Request {
            id: RequestId::from(WATCH_CONFIG_FILES.to_owned()),
            method: RegisterCapability::METHOD.to_owned(),
            params: serde_json::json!({
                "registrations": [{
                    "id": WATCH_CONFIG_FILES,
                    "method": DidChangeWatchedFiles::METHOD,
                    "registerOptions": { "watchers": watchers },
                }],
            }),
        }
        .to(),
    )
    .wrap_vec()
}

fn find_configs(session: &Session) -> Vec<ProxyEffect> {
    session
        .documents
        .keys()
        .cloned()
        .map(ProxyEffect::FindConfig)
        .collect()
}

fn did_open(session: &mut Session, notification: lsp_server::Notification) -> Vec<ProxyEffect> {
    let Some(uri) = document_uri(notification.params.reference()) else {
        return no_effects();
    };
    let mut effects = close(session, uri.reference());
    session.documents.insert(
        uri.clone(),
        OpenDocument {
            did_open: notification,
            did_change: None,
            route: DocumentRoute::Finding(Vec::new()),
        },
    );
    effects.push(ProxyEffect::FindConfig(uri));
    effects
}

fn did_change(session: &mut Session, notification: lsp_server::Notification) -> Vec<ProxyEffect> {
    let Some(document) = document_uri(notification.params.reference())
        .and_then(|uri| session.documents.get_mut(&uri))
    else {
        return no_effects();
    };
    document.did_change = notification.clone().wrap_some();
    serving_config(document)
        .and_then(|config| connected(session.daemons.reference(), config))
        .map(|sender| send_to_daemon(sender, notification.to()))
        .into_iter()
        .collect()
}

fn did_close(session: &mut Session, notification: lsp_server::Notification) -> Vec<ProxyEffect> {
    match document_uri(notification.params.reference()) {
        Some(uri) => close(session, uri.reference()),
        None => no_effects(),
    }
}

/// Removes the document. The daemon that has it open receives `didClose`, and
/// each request that waits for the document's config is answered with `null`.
fn close(session: &mut Session, uri: &DocumentUri) -> Vec<ProxyEffect> {
    let Some(document) = session.documents.remove(uri) else {
        return no_effects();
    };
    match document.route {
        DocumentRoute::Finding(waiting) => waiting.into_iter().filter_map(without_daemon).collect(),
        DocumentRoute::NoConfig => no_effects(),
        DocumentRoute::Config(config) => connected(session.daemons.reference(), config.reference())
            .map(|sender| send_to_daemon(sender, did_close_notification(uri)))
            .into_iter()
            .collect(),
    }
}

/// Returns the config whose daemon serves the document.
fn serving_config(document: &OpenDocument) -> Option<&ConfigPath> {
    match document.route.reference() {
        DocumentRoute::Config(config) => config.wrap_some(),
        DocumentRoute::Finding(_) | DocumentRoute::NoConfig => None,
    }
}

/// Returns the sender of the daemon of `config` when that daemon is connected.
fn connected<'daemons>(
    daemons: &'daemons BTreeMap<ConfigPath, DaemonConnection>,
    config: &ConfigPath,
) -> Option<&'daemons Sender<Message>> {
    match daemons.get(config)? {
        DaemonConnection::Connected(sender) => sender.wrap_some(),
        DaemonConnection::Connecting(_) => None,
    }
}

/// Sends `message` to the daemon of the document, or keeps it until that
/// daemon is known and connected. A document with no daemon gets the answer
/// of `without_daemon`.
fn route(session: &mut Session, uri: &DocumentUri, message: DocumentMessage) -> Vec<ProxyEffect> {
    match session
        .documents
        .get_mut(uri)
        .map(|document| &mut document.route)
    {
        Some(DocumentRoute::Finding(waiting)) => {
            waiting.push(message);
            no_effects()
        }
        Some(DocumentRoute::Config(config)) => match session.daemons.get_mut(config) {
            Some(DaemonConnection::Connected(sender)) => {
                send_to_daemon(sender, message.into_message()).wrap_vec()
            }
            Some(DaemonConnection::Connecting(waiting)) => {
                waiting.push(message);
                no_effects()
            }
            None => without_daemon(message).into_iter().collect(),
        },
        Some(DocumentRoute::NoConfig) | None => without_daemon(message).into_iter().collect(),
    }
}

/// A request is answered with `null`. A notification is dropped.
fn without_daemon(message: DocumentMessage) -> Option<ProxyEffect> {
    match message {
        DocumentMessage::Request(request) => ProxyEffect::SendToEditor(
            Response {
                id: request.id,
                result: serde_json::Value::Null.wrap_some(),
                error: None,
            }
            .to(),
        )
        .wrap_some(),
        DocumentMessage::Notification(_) => None,
    }
}
```

The functions for `ConfigFoundEvent` follow. `open_in_daemon` matches the daemon's `Entry`, so the lookup and the insert of a `Connecting` daemon are one map operation.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
fn on_config_found(state: &mut ProxyState, found: ConfigFoundEvent) -> Vec<ProxyEffect> {
    let Phase::Running(Session {
        initialize,
        documents,
        daemons,
    }) = &mut state.phase
    else {
        return no_effects();
    };
    let ConfigFoundEvent { uri, config } = found;
    let Some(document) = documents.get_mut(&uri) else {
        return no_effects();
    };
    let route = match config.clone() {
        Some(config) => DocumentRoute::Config(config),
        None => DocumentRoute::NoConfig,
    };
    match (std::mem::replace(&mut document.route, route), config) {
        (DocumentRoute::Finding(waiting), Some(config)) => {
            open_in_daemon(daemons, initialize, config, document, waiting)
        }
        (DocumentRoute::Finding(waiting), None) => {
            waiting.into_iter().filter_map(without_daemon).collect()
        }
        (DocumentRoute::NoConfig, Some(config)) => {
            open_in_daemon(daemons, initialize, config, document, Vec::new())
        }
        (DocumentRoute::NoConfig, None) => no_effects(),
        (DocumentRoute::Config(previous), Some(config)) if previous == config => {
            match daemons.entry(config) {
                Entry::Vacant(entry) => connect(entry, initialize, Vec::new()).wrap_vec(),
                Entry::Occupied(_) => no_effects(),
            }
        }
        (DocumentRoute::Config(previous), Some(config)) => {
            leave(daemons, initialize, previous.reference(), uri.reference())
                .into_iter()
                .chain(open_in_daemon(
                    daemons,
                    initialize,
                    config,
                    document,
                    Vec::new(),
                ))
                .collect()
        }
        (DocumentRoute::Config(previous), None) => {
            leave(daemons, initialize, previous.reference(), uri.reference())
        }
    }
}

/// Starts a connection to the daemon of the vacant config. `waiting` is sent
/// when the daemon is connected.
fn connect(
    entry: VacantEntry<'_, ConfigPath, DaemonConnection>,
    initialize: &lsp_server::Request,
    waiting: Vec<DocumentMessage>,
) -> ProxyEffect {
    let connect = ProxyEffect::ConnectDaemon(ConnectDaemonEffect {
        config: entry.key().clone(),
        initialize: initialize.clone(),
    });
    entry.insert(DaemonConnection::Connecting(waiting));
    connect
}

/// Sends `opening(document)` and then `waiting` to the daemon of `config`. A
/// daemon that is not connected receives `opening` of each of its documents
/// when it connects, so only `waiting` is kept for it.
fn open_in_daemon(
    daemons: &mut BTreeMap<ConfigPath, DaemonConnection>,
    initialize: &lsp_server::Request,
    config: ConfigPath,
    document: &OpenDocument,
    waiting: Vec<DocumentMessage>,
) -> Vec<ProxyEffect> {
    match daemons.entry(config) {
        Entry::Vacant(entry) => connect(entry, initialize, waiting).wrap_vec(),
        Entry::Occupied(entry) => match entry.into_mut() {
            DaemonConnection::Connecting(queue) => {
                queue.extend(waiting);
                no_effects()
            }
            DaemonConnection::Connected(sender) => opening(document)
                .chain(waiting.into_iter().map(DocumentMessage::into_message))
                .map(|message| send_to_daemon(sender, message))
                .collect(),
        },
    }
}

/// The messages that give a daemon the document and its current text.
fn opening(document: &OpenDocument) -> impl Iterator<Item = Message> {
    std::iter::once(document.did_open.clone())
        .chain(document.did_change.clone())
        .map(Message::Notification)
}

/// The document stops being served by the daemon of `previous`. That daemon
/// receives `didClose`. An editor that accepts diagnostics receives an empty
/// list of diagnostics for the document.
fn leave(
    daemons: &BTreeMap<ConfigPath, DaemonConnection>,
    initialize: &lsp_server::Request,
    previous: &ConfigPath,
    uri: &DocumentUri,
) -> Vec<ProxyEffect> {
    let close = connected(daemons, previous)
        .map(|sender| send_to_daemon(sender, did_close_notification(uri)));
    let clear = initialize
        .params
        .pointer("/capabilities/textDocument/publishDiagnostics")
        .map(|_| ProxyEffect::SendToEditor(no_diagnostics(uri)));
    close.into_iter().chain(clear).collect()
}
```

The functions for `DaemonEvent` follow.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
fn on_daemon(state: &mut ProxyState, event: DaemonEvent) -> Vec<ProxyEffect> {
    let ProxyState {
        capabilities,
        phase: Phase::Running(session),
    } = state
    else {
        return no_effects();
    };
    match event {
        DaemonEvent::Connected(connected) => on_connected(capabilities, session, connected),
        DaemonEvent::ConnectFailed(failed) => on_connect_failed(session, failed),
        DaemonEvent::Message(message) => on_daemon_message(session, message),
        DaemonEvent::Closed(config) => on_closed(session, config.reference()),
    }
}

fn on_connected(
    capabilities: &serde_json::Value,
    session: &mut Session,
    connected: DaemonConnectedEvent,
) -> Vec<ProxyEffect> {
    let DaemonConnectedEvent {
        config,
        sender,
        capabilities: daemon_capabilities,
    } = connected;
    let waiting = match session
        .daemons
        .insert(config.clone(), DaemonConnection::Connected(sender.clone()))
    {
        Some(DaemonConnection::Connecting(waiting)) => waiting,
        Some(DaemonConnection::Connected(_)) | None => Vec::new(),
    };
    let warning = (daemon_capabilities != *capabilities)
        .to_option()
        .map(|()| {
            ProxyEffect::SendToEditor(show_message(
                lsp_types::MessageType::WARNING,
                format!(
                    "The isograph daemon for {config} was started by another build of isograph. \
                     Run `isograph restart --config {config}`.",
                    config = config.0.display()
                ),
            ))
        });
    let opens = session
        .documents
        .values()
        .filter(|document| serving_config(document) == config.reference().wrap_some())
        .flat_map(opening);
    warning
        .into_iter()
        .chain(
            opens
                .chain(waiting.into_iter().map(DocumentMessage::into_message))
                .map(|message| send_to_daemon(sender.reference(), message)),
        )
        .collect()
}

fn on_connect_failed(session: &mut Session, failed: DaemonConnectFailedEvent) -> Vec<ProxyEffect> {
    let waiting = match session.daemons.remove(&failed.config) {
        Some(DaemonConnection::Connecting(waiting)) => waiting,
        Some(DaemonConnection::Connected(_)) | None => Vec::new(),
    };
    std::iter::once(ProxyEffect::SendToEditor(show_message(
        lsp_types::MessageType::ERROR,
        format!(
            "isograph could not start the daemon for {}: {}",
            failed.config.0.display(),
            failed.error
        ),
    )))
    .chain(waiting.into_iter().filter_map(without_daemon))
    .collect()
}

fn on_daemon_message(session: &Session, event: DaemonMessageEvent) -> Vec<ProxyEffect> {
    let DaemonMessageEvent { config, message } = event;
    match message {
        Message::Response(response) => ProxyEffect::SendToEditor(response.to()).wrap_vec(),
        Message::Notification(notification) => {
            match published_document(session, notification.reference()) {
                Some(document) if serving_config(document) != config.reference().wrap_some() => {
                    no_effects()
                }
                Some(_) | None => ProxyEffect::SendToEditor(notification.to()).wrap_vec(),
            }
        }
        Message::Request(request) => connected(session.daemons.reference(), config.reference())
            .map(|sender| send_to_daemon(sender, method_not_found(request)))
            .into_iter()
            .collect(),
    }
}

/// Returns the open document that `notification` publishes diagnostics for.
fn published_document<'session>(
    session: &'session Session,
    notification: &lsp_server::Notification,
) -> Option<&'session OpenDocument> {
    if notification.method != PublishDiagnostics::METHOD {
        return None;
    }
    let uri = notification.params.get("uri")?.as_str()?;
    session.documents.get(&DocumentUri(uri.to_owned()))
}

/// The proxy exits when the closed daemon serves an open document, and the
/// editor then decides whether to start the server again.
fn on_closed(session: &mut Session, config: &ConfigPath) -> Vec<ProxyEffect> {
    session.daemons.remove(config);
    if session
        .documents
        .values()
        .any(|document| serving_config(document) == config.wrap_some())
    {
        ProxyEffect::Exit(ExitEffect::Finished).wrap_vec()
    } else {
        no_effects()
    }
}
```

The functions that build messages follow.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
fn send_to_daemon(sender: &Sender<Message>, message: Message) -> ProxyEffect {
    ProxyEffect::SendToDaemon(SendToDaemonEffect {
        sender: sender.clone(),
        message,
    })
}

fn error_response(id: RequestId, code: ErrorCode, message: String) -> Message {
    Response {
        id,
        result: None,
        error: ResponseError {
            code: code as i32,
            message,
            data: None,
        }
        .wrap_some(),
    }
    .to()
}

fn method_not_found(request: lsp_server::Request) -> Message {
    error_response(
        request.id,
        ErrorCode::MethodNotFound,
        format!("No handler registered for method '{}'", request.method),
    )
}

fn show_message(typ: lsp_types::MessageType, message: String) -> Message {
    lsp_server::Notification {
        method: ShowMessage::METHOD.to_owned(),
        params: serde_json::json!({ "type": typ, "message": message }),
    }
    .to()
}

fn did_close_notification(uri: &DocumentUri) -> Message {
    lsp_server::Notification {
        method: DidCloseTextDocument::METHOD.to_owned(),
        params: serde_json::json!({ "textDocument": { "uri": uri.0 } }),
    }
    .to()
}

fn no_diagnostics(uri: &DocumentUri) -> Message {
    lsp_server::Notification {
        method: PublishDiagnostics::METHOD.to_owned(),
        params: serde_json::json!({ "uri": uri.0, "diagnostics": [] }),
    }
    .to()
}
```

The rest of the file performs effects and owns the threads. `run` is called by the `CliVerb::Lsp` arm in `crates/isograph_cli/src/lib.rs`, as today. `perform` is the only place that reads the file system, starts a process, opens a socket or writes to stdout.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
/// How `FindConfig` chooses the config of a document.
enum Routing {
    /// The nearest config at or above the document.
    Nearest,
    /// The config that `--config` names serves every document.
    Flag(ConfigPath),
}

struct ProxyIo {
    routing: Routing,
    stdout: io::Stdout,
    event_tx: Sender<ProxyEvent>,
}

#[derive(Debug, thiserror::Error)]
enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("serializing the server capabilities: {0}")]
    SerializeCapabilities(serde_json::Error),
    #[error("could not read a message from stdin: {0}")]
    UnreadableStdin(ReadMessageError),
}

#[derive(Debug, thiserror::Error)]
enum ConnectError {
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn isograph start: {0}")]
    Spawn(io::Error),
    #[error("{0}")]
    Start(String),
    #[error(transparent)]
    NoUserDir(#[from] freddie_cli::NoUserDir),
    #[error("{0}")]
    Port(#[from] PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
    #[error("the daemon closed the connection during initialize")]
    Closed,
    #[error("the daemon did not answer initialize with a result: {0:?}")]
    Initialize(Box<Message>),
}

#[expect(clippy::print_stderr)]
pub fn run(args: &LspArgs) -> ExitCode {
    match proxy(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn proxy(args: &LspArgs) -> Result<(), LspError> {
    let routing = match args.config.as_deref() {
        Some(flag) => Routing::Flag(
            crate::discover::canonical_config_path(flag)
                .map_err(DiscoverError::ConfigNotReadable)?,
        ),
        None => Routing::Nearest,
    };
    let capabilities = serde_json::to_value(crate::lsp_socket::server_capabilities())
        .map_err(LspError::SerializeCapabilities)?;
    let (event_tx, event_rx) = unbounded::<ProxyEvent>();
    let editor_tx = event_tx.clone();
    thread::spawn(move || read_stdin(editor_tx.reference()));
    let io = ProxyIo {
        routing,
        stdout: io::stdout(),
        event_tx,
    };
    match run_event_loop(ProxyState::new(capabilities), event_rx, io.reference()) {
        ExitEffect::Finished => ().wrap_ok(),
        ExitEffect::UnreadableStdin(error) => LspError::UnreadableStdin(error).wrap_err(),
    }
}

/// Sends each message on stdin, and then `Closed` or `Unreadable`.
fn read_stdin(event_tx: &Sender<ProxyEvent>) {
    let mut stdin = io::stdin().lock();
    let last = std::iter::from_fn(|| crate::lsp_socket::read_message(&mut stdin).transpose())
        .try_for_each(|read| {
            read.map(|message| {
                let _ = event_tx.send(EditorEvent::Message(message).to());
            })
        })
        .map_or_else(EditorEvent::Unreadable, |()| EditorEvent::Closed);
    let _ = event_tx.send(last.to());
}

fn run_event_loop(
    mut state: ProxyState,
    event_rx: Receiver<ProxyEvent>,
    io: &ProxyIo,
) -> ExitEffect {
    let flow = event_rx.iter().try_for_each(|event| {
        handle(&mut state, event)
            .into_iter()
            .try_for_each(|effect| perform(io, effect))
    });
    match flow {
        ControlFlow::Break(exit) => exit,
        ControlFlow::Continue(()) => ExitEffect::Finished,
    }
}

fn perform(io: &ProxyIo, effect: ProxyEffect) -> ControlFlow<ExitEffect> {
    match effect {
        ProxyEffect::SendToEditor(message) => match message.write(&mut io.stdout.lock()) {
            Ok(()) => ControlFlow::Continue(()),
            Err(_) => ControlFlow::Break(ExitEffect::Finished),
        },
        ProxyEffect::SendToDaemon(send) => {
            let _ = send.sender.send(send.message);
            ControlFlow::Continue(())
        }
        ProxyEffect::FindConfig(uri) => {
            let config = find_config(io.routing.reference(), uri.reference());
            let _ = io.event_tx.send(ConfigFoundEvent { uri, config }.to());
            ControlFlow::Continue(())
        }
        ProxyEffect::ConnectDaemon(connect) => {
            let event_tx = io.event_tx.clone();
            thread::spawn(move || daemon_connection(connect, event_tx.reference()));
            ControlFlow::Continue(())
        }
        ProxyEffect::Exit(exit) => ControlFlow::Break(exit),
    }
}

fn find_config(routing: &Routing, uri: &DocumentUri) -> Option<ConfigPath> {
    match routing {
        Routing::Flag(config) => config.clone().wrap_some(),
        Routing::Nearest => {
            let uri = uri.0.parse::<lsp_types::Uri>().ok()?;
            let document = crate::adapter::file_path(uri.reference()).ok()?;
            crate::discover::config_for_document(document.reference())
        }
    }
}

/// Runs on its own thread for the life of one daemon connection. Its last
/// event is `ConnectFailed` or `Closed`.
fn daemon_connection(connect: ConnectDaemonEffect, event_tx: &Sender<ProxyEvent>) {
    let ConnectDaemonEffect { config, initialize } = connect;
    let last = forward_daemon(config.reference(), initialize, event_tx).map_or_else(
        |error| {
            DaemonEvent::ConnectFailed(DaemonConnectFailedEvent {
                config: config.clone(),
                error: error.to_string(),
            })
        },
        |()| DaemonEvent::Closed(config.clone()),
    );
    let _ = event_tx.send(last.to());
}

/// Starts the daemon of `config` if it is not running, connects to it, sends
/// `Connected`, and sends each message of the daemon until the daemon closes
/// the connection.
fn forward_daemon(
    config: &ConfigPath,
    initialize: lsp_server::Request,
    event_tx: &Sender<ProxyEvent>,
) -> Result<(), ConnectError> {
    start_daemon(config)?;
    let instance = crate::discover::instance(config)?;
    let stream =
        crate::discover::connect_to_daemon(&crate::discover::port_file(instance.lock_file()))?;
    let (sender, receiver, _io_threads) =
        crate::lsp_socket::socket_transport(stream).map_err(ConnectError::Clone)?;
    let capabilities = initialize_daemon(sender.reference(), receiver.reference(), initialize)?;
    let connected = DaemonEvent::Connected(DaemonConnectedEvent {
        config: config.clone(),
        sender,
        capabilities,
    });
    let messages = receiver.into_iter().map(|message| {
        DaemonEvent::Message(DaemonMessageEvent {
            config: config.clone(),
            message,
        })
    });
    let _ = std::iter::once(connected)
        .chain(messages)
        .try_for_each(|event| event_tx.send(event.to()).ok());
    ().wrap_ok()
}

fn start_daemon(config: &ConfigPath) -> Result<(), ConnectError> {
    let exe = std::env::current_exe().map_err(ConnectError::CurrentExe)?;
    let output = Command::new(exe)
        .arg("start")
        .arg("--config")
        .arg(config.0.reference())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .map_err(ConnectError::Spawn)?;
    if output.status.success() {
        ().wrap_ok()
    } else {
        ConnectError::Start(
            String::from_utf8_lossy(output.stderr.reference())
                .trim()
                .to_owned(),
        )
        .wrap_err()
    }
}

/// Sends the editor's `initialize` request to the daemon, waits for the
/// answer, sends `initialized`, and returns the daemon's capabilities.
fn initialize_daemon(
    sender: &Sender<Message>,
    receiver: &Receiver<Message>,
    initialize: lsp_server::Request,
) -> Result<serde_json::Value, ConnectError> {
    let id = initialize.id.clone();
    sender
        .send(initialize.to())
        .map_err(|_| ConnectError::Closed)?;
    let capabilities = match receiver.recv().map_err(|_| ConnectError::Closed)? {
        Message::Response(Response {
            id: answered,
            result: Some(mut result),
            error: None,
        }) if answered == id => result["capabilities"].take(),
        message => return ConnectError::Initialize(message.boxed()).wrap_err(),
    };
    sender
        .send(
            lsp_server::Notification {
                method: Initialized::METHOD.to_owned(),
                params: serde_json::json!({}),
            }
            .to(),
        )
        .map_err(|_| ConnectError::Closed)?;
    capabilities.wrap_ok()
}
```

`run_event_loop` returns `ExitEffect::Finished` when the event channel closes. That cannot happen while `ProxyIo` holds a sender, and the arm exists because `try_for_each` returns a `ControlFlow`.

## The extensions

### VS Code

The extension keeps one `LanguageClient` and its TypeScript source does not change. `vscode-languageclient` already answers `client/registerCapability` for `workspace/didChangeWatchedFiles` and already shows `window/showMessage`.

`isograph.pathToConfig` stays, as the `--config` override described under "`--config`". Upstream has the setting. Without it, a VS Code user could not name a config that has another file name.

`isograph.rootDirectory` stays. It no longer selects the config. It remains the folder where the walk for `node_modules/@isograph/compiler` starts, the folder that a relative `isograph.pathToIsograph` and a relative `isograph.pathToConfig` are resolved against, and the working directory of `isograph lsp`. A monorepo whose root has no `node_modules/@isograph/compiler` needs it, or `isograph.pathToIsograph`, to find the binary. Open question 6 is the alternative that removes it.

Change 5 edits two descriptions in `vscode-extension/package.json`, the three settings bullets in `vscode-extension/README.md`, and the root `.vscode/settings.json`.

#### Before

```jsonc
// from vscode-extension/package.json
        "isograph.pathToConfig": {
          "scope": "workspace",
          "default": null,
          "type": [
            "string",
            "null"
          ],
          "description": "Path to an isograph config relative to rootDirectory. Without this, the compiler searches for your config."
        },
        "isograph.rootDirectory": {
          "scope": "workspace",
          "default": null,
          "type": [
            "string",
            "null"
          ],
          "description": "Path relative to the VS Code workspace. Default is the workspace root. Changes where the extension looks for @isograph/compiler and the cwd of isograph lsp (and therefore config walk-up)."
        },
```

#### After

```jsonc
// from vscode-extension/package.json
        "isograph.pathToConfig": {
          "scope": "workspace",
          "default": null,
          "type": [
            "string",
            "null"
          ],
          "description": "Path to an isograph config relative to rootDirectory. With this, every file is served by that config. Without this, each file is served by the nearest isograph config at or above it."
        },
        "isograph.rootDirectory": {
          "scope": "workspace",
          "default": null,
          "type": [
            "string",
            "null"
          ],
          "description": "Path relative to the VS Code workspace. Default is the workspace root. Changes where the extension looks for @isograph/compiler and the cwd of isograph lsp. It does not change which config serves a file."
        },
```

#### Before

```md
<!-- from vscode-extension/README.md -->
- `isograph.pathToIsograph`: absolute path to the `isograph` binary. For a local cargo build this is `.../i2/target/debug/isograph`. If unset, the extension walks from `rootDirectory` looking for `node_modules/@isograph/compiler` and the platform artifact under `artifacts/`.
- `isograph.pathToConfig`: config path relative to `rootDirectory`, passed as `--config`. If unset, `isograph lsp` walks up from cwd.
- `isograph.rootDirectory`: path relative to the VS Code workspace. Default is the workspace root. cwd of `isograph lsp`, and the start of the node_modules walk.
```

#### After

```md
<!-- from vscode-extension/README.md -->
- `isograph.pathToIsograph`: absolute path to the `isograph` binary. For a local cargo build this is `.../i2/target/debug/isograph`. If unset, the extension walks from `rootDirectory` looking for `node_modules/@isograph/compiler` and the platform artifact under `artifacts/`.
- `isograph.pathToConfig`: config path relative to `rootDirectory`, passed as `--config`. Every file is then served by that config. If unset, each file is served by the nearest `isograph.config.json`, `.js` or `.ts` at or above it.
- `isograph.rootDirectory`: path relative to the VS Code workspace. Default is the workspace root. cwd of `isograph lsp`, and the start of the node_modules walk. It does not change which config serves a file.
```

The root `.vscode/settings.json` drops the workaround. `languageClient.ts` resolves the binary path against the workspace root, so the path loses its `../../`.

#### Before

```jsonc
// from .vscode/settings.json
  "isograph.rootDirectory": "./demos/construction",
  "isograph.pathToIsograph": "../../target/debug/isograph"
```

#### After

```jsonc
// from .vscode/settings.json
  "isograph.pathToIsograph": "target/debug/isograph"
```

`demos/construction/.vscode/settings.json` is unchanged, so opening `demos/construction` alone still works.

### Zed

`zed-extension/src/lib.rs` and `zed-extension/extension.toml` do not change. The extension still returns `isograph lsp`, and Zed still starts it once per worktree in the worktree root. That is now enough, because the proxy no longer uses its working directory to choose a config.

`lsp.isograph.settings.pathToConfig` stays, as the `--config` override. The reason is the same as for VS Code, and a user who sets `binary.path` already writes `--config` in `binary.arguments`.

Change 6 edits `zed-extension/README.md`. The first paragraph of the section "The config" is replaced.

#### Before

```md
<!-- from zed-extension/README.md -->
Zed starts the server in the root folder of the project. `isograph lsp` uses the nearest `isograph.config.json`, `isograph.config.js` or `isograph.config.ts` at or above that folder.

To name another config when `isograph` comes from the `PATH`, set `pathToConfig`. A relative path is relative to the root folder of the project. The extension passes it as `--config`:
```

#### After

```md
<!-- from zed-extension/README.md -->
Each file is served by the nearest `isograph.config.json`, `isograph.config.js` or `isograph.config.ts` at or above it. A project with several configs needs no setting, and a file under no config gets no isograph features.

To make one config serve every file when `isograph` comes from the `PATH`, set `pathToConfig`. A relative path is relative to the root folder of the project. The extension passes it as `--config`:
```

In the same file, the sentence "`isograph logs`, run in the project folder, follows the log of the daemon that `isograph lsp` talks to." becomes "`isograph logs`, run in the folder of a config, follows the log of that config's daemon." The sentence "After a rebuild of `isograph`, run `isograph restart` in the project folder, then `editor: restart language server` in Zed." becomes "After a rebuild of `isograph`, run `isograph restart` in the folder of each config whose daemon is running, then `editor: restart language server` in Zed."

### Other docs

Change 3 also edits these files.

- In `docs-website/docs/design-docs/event-model.md`, the paragraph that begins "`isograph lsp` is a stdio proxy onto the port." is replaced by "`isograph lsp` is a stdio proxy. It answers `initialize` itself. For each opened document it finds the nearest config at or above the document, or uses `--config` for every document, starts that config's daemon if needed, dials its port, and sends the messages about the document to that daemon. Dropping the editor drops the proxy and its connections. The daemons stay up. Several editors share one process per config."
- In `refactors/pending/zed-and-vscode-extensions.md`, the paragraph that begins "A project with no isograph config gets a server that fails to start." and the two bullets that say `isograph lsp` finds the nearest config at or above the working directory are rewritten to state the behavior in "What the user does and sees".
- `refactors/pending/vscode-config-discovery.md` moves to `refactors/past/vscode-config-discovery.md`. It describes option (B) for VS Code only.

## Tests

Every wait in these tests is a blocking read of one framed message from a pipe or a channel, or a `wait` on a child process. No test sleeps or retries. A test that asserts that something did not happen first waits for a later message that must arrive, and then asserts.

The tests of `handle` are in `crates/isograph_cli/src/lsp_stdio.rs`. Each test builds a `ProxyState`, passes events, and asserts the returned effects. A `Connected` event carries the sender of an unbounded channel that the test owns, and the test reads what `SendToDaemon` effects carry.

- `initialize` is answered with `{ "capabilities": <the state's capabilities> }` and the request's id.
- A request before `initialize` is answered with `ServerNotInitialized`.
- `didOpen` returns `FindConfig` for the document's URI.
- A request for a document in `Finding` returns no effect, and `ConfigFound` with no config then answers it with `null`.
- A request for a document that is not open is answered with `null`.
- `ConfigFound` with a config that has no daemon returns `ConnectDaemon` with that config and the editor's `initialize` request.
- Two documents under two configs return two `ConnectDaemon` effects. After both `Connected` events, a request for each document is sent to its own daemon's sender and not to the other.
- `Connected` sends `didOpen` for the document and then the request that waited.
- A `didChange` that arrives while the daemon is `Connecting` is sent after `didOpen` at `Connected`. A `didChange` that arrives after `Connected` is forwarded.
- Two documents under one config return one `ConnectDaemon`.
- `didClose` sends `didClose` to the connected daemon, and a later request for the document is answered with `null`.
- `ConnectFailed` returns a `window/showMessage` of type Error that contains the config path and the error, and answers the waiting request with `null`. A later `didOpen` under the same config returns `ConnectDaemon` again.
- `Connected` with capabilities that differ from the state's returns a `window/showMessage` of type Warning. `Connected` with equal capabilities returns none.
- A response from a daemon is sent to the editor unchanged.
- A request from a daemon is answered with `MethodNotFound` on that daemon's sender, and nothing is sent to the editor.
- A request with no `textDocument.uri` (`shutdown`) is answered with `MethodNotFound`.
- A notification with no `textDocument.uri` returns no effect.
- `exit` returns `Exit(Finished)`, before and after `initialize`. `EditorEvent::Closed` returns `Exit(Finished)`. `EditorEvent::Unreadable` returns `Exit(UnreadableStdin)`.
- `Closed` for a config that serves an open document returns `Exit(Finished)`. `Closed` for a config that serves no open document returns no effect, and a later `didOpen` under it returns `ConnectDaemon`.
- With change 4, `initialized` returns a `client/registerCapability` request with one watcher per config file name when the `initialize` params have `dynamicRegistration` equal to `true`, and no effect when they do not.
- With change 4, `workspace/didChangeWatchedFiles` returns `FindConfig` for each open document, and for no document when none is open.
- `ConfigFound` with the document's current config and a connected daemon returns no effect.
- `ConfigFound` with another config sends `didClose` to the old daemon, sends the editor an empty `publishDiagnostics` when the editor accepts diagnostics, and returns `ConnectDaemon` for the new config. Without that client capability it sends no `publishDiagnostics`.
- `ConfigFound` with no config, for a document that had one, sends `didClose` to the old daemon.
- `ConfigFound` with a config, for a document that had none, returns `ConnectDaemon`.
- `publishDiagnostics` from a daemon for a document that another config serves returns no effect. `publishDiagnostics` from the daemon that serves the document, and for a URI that is not open, is sent to the editor.

The tests of `config_for_document` are in `crates/isograph_cli/src/discover.rs`. Each test creates its files in a temporary folder.

- `config_for_document` of a document in the config's folder, and of one three folders below it, is the canonical path of that config.
- With a config in a folder and another in a subfolder, a document in the subfolder gets the subfolder's config and a document beside the outer config gets the outer one.
- A document with no config at or above it gets `None`.
- A document path that does not exist, in a folder that does, gets that folder's nearest config.
- A path with no parent gets `None`.

The tests of the binary are in `crates/ts_graphql_react_isograph_cli/tests/cli.rs`. Each test starts `isograph lsp` with pipes, writes framed messages, and reads framed messages. The existing tests change as follows.

- `lsp_with_no_config_exits_1` is replaced. In a folder with no config, `isograph lsp` answers `initialize`, answers a `textDocument/hover` for an opened document with `null`, and exits with status 0 when stdin closes.
- `lsp_with_an_empty_object_config_exits_1` is replaced. With a config that is `{}`, `didOpen` of a document under it is followed by a `window/showMessage` of type Error that names the config and contains `source_files`, a hover for the document is answered with `null`, and the proxy then still answers a second hover.
- `lsp_with_the_daemon_stopped_starts_it` changes. It opens a document and reads the response to a semantic tokens request before it closes stdin. `isograph status` then reports the daemon as running.
- `lsp_with_empty_stdin_exits_0_and_leaves_the_daemon` is replaced. With empty stdin the proxy exits with status 0, and `isograph status` then reports that the daemon is not running.
- `lsp_with_the_daemon_already_running_dials_it` and `lsp_two_proxies_share_one_daemon` change. Each proxy opens a document and reads a response before it closes stdin, because the proxy no longer connects at startup. The assertions stay.
- `lsp_forwards_config_to_nested_start` changes. The proxy runs in a folder with no config, with `--config` naming a config in another folder. A request for an opened document in the proxy's folder gets a response, and `isograph status --config` then reports that config's daemon as running.
- `lsp_stdio_flag_is_ignored` and `lsp_on_stdio_returns_semantic_tokens_for_an_opened_document` are unchanged.

The new tests of the binary show these behaviors.

- With two configs in sibling folders and the proxy started in their parent, a semantic tokens request for a document under each is answered with tokens, and `isograph status --config` reports both daemons as running.
- With the same two configs, a document under neither gets `null`, and a document under one of them still gets tokens.
- With a config in a folder and another in a subfolder, after the response for a document in the subfolder arrives, `isograph status --config` for the outer config reports that its daemon is not running.
- With the same nested configs and `--config` naming the outer one, after the response for a document in the subfolder arrives, `isograph status --config` for the inner config reports that its daemon is not running.
- `isograph lsp --config <missing path>` exits with status 1 and names the path on stderr.
- After a response for an opened document arrives, `isograph stop --config` for its config makes the proxy exit with status 0.
- The `exit` notification makes the proxy exit with status 0.
- Bytes on stdin that are not an LSP frame make the proxy exit with status 1.

## Properties this changes

1. The working directory of `isograph lsp` no longer selects a config. It only resolves a relative `--config`.
2. `isograph lsp` in a folder with no config no longer exits with status 1. It runs and answers `null`.
3. The daemon starts at the first `didOpen` under its config. Today it starts when `isograph lsp` starts.
4. A config that `isograph start` rejects no longer ends `isograph lsp`. The editor receives `window/showMessage`, and requests under that config get `null`.
5. The proxy parses each LSP message. Today it copies bytes.
6. The proxy answers `initialize`. Today the daemon does.
7. The editor's `initialized` is not forwarded. The proxy sends its own `initialized` to each daemon.
8. A request with no `textDocument.uri` is answered by the proxy and reaches no daemon.
9. A notification with no `textDocument.uri` reaches no daemon.
10. A request for a document that is not open is answered with `null` by the proxy. Today the daemon answers it from disk.
11. One `isograph lsp` holds one connection to each daemon that serves one of its documents. Today it holds one connection.
12. One editor window has one `ClientId` in each such daemon.
13. The proxy holds the `didOpen` and the last `didChange` of each open document in memory.
14. The proxy originates messages. They are `client/registerCapability`, `window/showMessage`, an empty `textDocument/publishDiagnostics`, `didClose` to a daemon that a document leaves, and `MethodNotFound` to a daemon that sends a request.
15. The proxy drops `publishDiagnostics` from a daemon for an open document that the daemon does not serve.
16. The proxy keeps running when a daemon that serves no open document closes its connection. Today any close ends the proxy.
17. A malformed frame on stdin ends the proxy with status 1. Today the daemon receives the bytes.
18. `LspArgs` no longer flattens `ConfigFlag`. The `--config` flag of `isograph lsp` has its own help text.
19. `isograph lsp` no longer inherits the stderr of the nested `isograph start`. The text reaches the editor in `window/showMessage`.
20. `isograph.rootDirectory` in VS Code no longer affects which config serves a file.
21. `socket_transport`, `IoThreads`, `ReadMessageError`, `read_message` and `file_path` become `pub(crate)`.

## Open questions

Each question states the held option and then the alternative.

1. A daemon closes its connection while it serves an open document. The held option is that the proxy exits with status 0. That is today's behavior and upstream's, and the editor's restart policy then applies. In the alternative the proxy connects again itself and sends `didOpen` for the daemon's documents. The alternative makes Zed recover without `editor: restart language server` and avoids the limit of four restarts in VS Code. It also starts the daemon again at once after `isograph stop` with an editor open, which VS Code's restart already does today.
2. The source of the event that a config file was created or deleted. The held option is the editor's file watching through `client/registerCapability`. Both editors implement it, and the proxy gets no watcher of its own. Its limits are that a config above the opened folder is not reported, and that an editor without dynamic registration never reports. The alternative is an OS watcher in the proxy on the folders at and above each open document, without recursion. It works in every editor and above the opened folder. It adds the `notify` watcher to the proxy and two effects that add and remove watched folders at `didOpen` and `didClose`.
3. How a failed daemon start reaches the user. The held option is one `window/showMessage` of type Error for each failed attempt. One alternative is `window/logMessage`, which most users never open. The other is a diagnostic on the config file, for which the proxy has to publish and clear diagnostics for a file that may not be open.
4. A daemon whose capabilities differ from the proxy's. The held option is a `window/showMessage` of type Warning that names `isograph restart --config`. One alternative restarts that daemon from the proxy, which ends the sessions of every other editor and terminal that uses it. The other does nothing.
5. The answer to `shutdown`. The held option is `MethodNotFound`. The daemon answers that today, and upstream has no handler. The alternative is the `null` result that the LSP specification defines. It is a change in behavior that this requirement does not need.
6. `isograph.rootDirectory`. The held option keeps it with a narrower meaning. The alternative from `vscode-config-discovery.md` removes it, and the extension then looks for `node_modules/@isograph/compiler` from the folder of the first opened document.
7. The binary that starts a config's daemon. The held option is the proxy's own executable, as today. With two projects that install different versions of `@isograph/compiler`, the proxy's version starts both daemons. The alternative finds `node_modules/@isograph/compiler` nearest to each config, and then the proxy and a daemon can disagree on capabilities.
8. A request for a document that is not open. The held option answers `null`, because the proxy has no route for the document. The alternative finds the config when the request arrives and forwards the request, so that a client that asks without `didOpen` gets an answer from disk, as it does today.
9. The start of the daemon under `--config`. The held option starts it at the first `didOpen`, the same as without the flag, so that `handle` has one path. The alternative starts it when the proxy starts, as today.
10. A connection to a daemon that no longer serves an open document. The held option keeps it open until the proxy exits. The alternative closes it when its last document leaves. That removes the client's state in the daemon sooner and costs a new handshake at the next `didOpen`.
11. The return type of `discover::config_path` and `discover::instance_for_config_path`. The held option is that both keep returning `PathBuf`, and only the new functions use `ConfigPath`. The alternative is a separate prefactor in which every caller receives `ConfigPath`.
12. A config file that passes `is_file()` and fails `canonicalize()`. The held option is that the document has no config, because the file was removed between the two calls or cannot be read. The alternative reports the `ConfigNotReadable` to the user with `window/showMessage`.
13. A request in flight to a daemon that closes while no document under it is open. The held option is that it gets no response. The alternative keeps the outstanding request ids for each daemon in `Session` and answers them with `null` at `Closed`.
14. A config inside a dependency, for example `node_modules/some-package/isograph.config.json`. The held option is that the nearest config has no exceptions, so opening a file of that package starts that config's daemon. The alternative skips a config under a folder named `node_modules`.
15. `run_event_loop` treats a closed event channel as `ExitEffect::Finished`. The channel cannot close while `ProxyIo` holds a sender. The held option keeps that arm, because it returns a value and is not a panic. The alternative is a hand-written `loop` over `recv`, whose `Err` arm is the same state.

## Changes in order

Each change ships alone. Changes 1 and 2 are prefactors with no change in behavior.

1. `lsp_socket.rs` gains `server_capabilities`, and `start_session` calls it.
2. `discover.rs` gains `ConfigPath`, `canonical_config_path` and `named_instance`, and `config_path` and `instance_for_config_path` call them.
3. `isograph lsp` routes by document. This change replaces `lsp_stdio.rs` without the watcher registration, changes `LspArgs`, adds `config_for_document` and `instance`, makes the five items `pub(crate)`, adds and changes the tests under "Tests" that are not marked for change 4, and edits the docs under "Other docs". After this change the requirement holds in both editors for configs that exist when a document opens.
4. The proxy registers the config file watchers and searches again on `workspace/didChangeWatchedFiles`. This change adds `WATCH_CONFIG_FILES`, `watch_config_files`, `find_configs`, their two arms in `on_notification`, and their tests.
5. The VS Code extension's setting descriptions, its README, and the root `.vscode/settings.json` change as under "VS Code".
6. `zed-extension/README.md` changes as under "Zed".

This doc is long because change 3 is one file that cannot ship in parts. A split would put change 4 and changes 5 and 6 in their own docs. The option decision and the user-visible behavior would stay here.
