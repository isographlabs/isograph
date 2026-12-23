# Several configs in one editor window

An editor can open any folder. Each file is answered by the project of the nearest config at or above it. A file without a config still gets what its own text can answer.

This doc replaces `refactors/pending/lsp-nearest-config.md`, which chose the same routing before `isograph lsp` parsed messages and which gives files without a config nothing.

## What the user does and sees

The user opens the root of this repository in Zed or VS Code. The only config is `demos/presidents/isograph.config.json`.

Before:

- `isograph lsp` starts in the root, finds no config there or above, prints `no isograph.config.json, isograph.config.js, or isograph.config.ts at or above /Users/rbalicki/code/i2` and exits with status 1. No file in the window gets anything.
- With `--config demos/presidents/isograph.config.json` in the Zed settings, the server runs, but it answers every file in the window from the presidents project. In a repository with two projects, hover in the second one shows the descriptions of the first.

After, without any setting:

- `refactors/pending/react-api.md` has colored `iso` blocks, and their syntax errors are underlined. No daemon starts for it. Zed still needs `semantic_tokens` in its settings, as `zed-extension/README.md` says.
- `demos/presidents/src/application/components/Card.tsx` gets everything that it gets today when `demos/presidents` is the opened folder. Opening the file starts the daemon of that config, or connects to it if it runs.
- In a repository with `packages/app` and `packages/admin`, each file gets the answers of its own project, side by side in one window.
- A folder that has only Markdown files and no config gets colors too.
- If a config is not valid, the editor shows one message with the error. The files of that project keep their colors, and other projects are not affected.

What a file gets:

- Under a config: everything, as today.
- Under no config: colors, folding, highlights of the token under the cursor, formatting, and in Markdown the syntax errors. Hover, definition, references, completion and rename answer with nothing, because they need the declarations of a project.
- Under a config whose daemon does not start: the same without formatting.

## Design

`isograph lsp` routes each document. There is still one daemon for each config, and the daemons do not change.

```text
editor -- isograph lsp -+- a server in the same process, for files without a config
                        +- daemon of packages/app/isograph.config.json
                        +- daemon of packages/admin/isograph.config.json
```

### The server without a config

`isograph lsp` runs the daemon's event loop on a thread of its own process, with a config that has no source files. It has no watcher, no port file, no lock and no output directory, and it ends with the editor. It answers `initialize` and every message that names no document.

```rust
// from crates/isograph_cli/src/daemon.rs
/// Returns a connection to a server that runs in this process and has no
/// project.
pub(crate) fn connect_without_config<TProfile: CompilationProfile>(
    directory: PathBuf,
) -> io::Result<TcpStream>;
```

A prototype of this function and its caller adds about 50 lines. In a folder without a config it colored a Markdown file, a `.ts` file and a `.iso` file, and it reported the syntax errors of the Markdown file. With the fix of step 1 it answered for all 354 Markdown files of this repository in one second and found iso code in 79 of them. It uses 16 MB when idle.

This works because of what each answer reads. Colors, folding, highlights and formatting read the text of the open file and its language. Hover, definition, references and completion also read the list of source files, which is empty here. Errors of a TypeScript or `.iso` file are published only if it is a source file. Errors of a Markdown file are always published, and they are only syntax errors.

### The config of a document

The nearest config at or above the document's folder decides. The thread that reads the editor's messages searches for it at `didOpen` and sends the result with the message, so `handle` stays pure.

```rust
// from crates/isograph_cli/src/discover.rs
/// The canonical path of a config file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ConfigPath(pub PathBuf);

/// Returns the nearest config at or above the folder of `document`. A document
/// that is not a file or is inside a `node_modules` folder has none.
pub(crate) fn config_for_document(document: &lsp_types::Uri) -> Option<ConfigPath>;
```

Nothing searches below the opened folder. The cost is three checks for each parent folder of an opened file, whatever the size of the repository. The owner's checkout of this repository has 32,000 folders, and none of them is listed.

The rule for `node_modules` exists because a daemon writes generated files. Following a definition into a dependency must not write into that dependency.

The rule does not read `source_files`. A file that its nearest config leaves out gets hover and colors from that project and no errors, as today. When one project is inside the folder of another, the inner config answers for its own files. The outer daemon still compiles those files if its globs match them, and the pattern `!packages/inner/**` in the outer `source_files` prevents that.

### The state of `isograph lsp`

```rust
// from crates/isograph_cli/src/lsp_proxy.rs
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, OpenDocument>,
    in_process: ServerConnection,
    daemons: BTreeMap<ConfigPath, Daemon>,
    /// Requests from the proxy to the editor that the editor has not answered.
    proxy_requests: BTreeSet<RequestId>,
    next_proxy_request: u64,
}

struct OpenDocument {
    item: lsp_types::TextDocumentItem,
    config: Option<ConfigPath>,
}

enum Daemon {
    /// Editor messages wait here, in order.
    Connecting(Vec<Frame>),
    Connected(ServerConnection),
    /// The in-process server answers for the documents of this config.
    NotStarted,
}

struct ServerConnection {
    sender: Sender<Outgoing>,
    /// Editor requests that this server has not answered.
    pending: BTreeSet<RequestId>,
    /// The documents whose last diagnostics from this server were not empty.
    diagnosed: BTreeSet<lsp_types::Uri>,
}
```

`pending` and `diagnosed` are fields of `ProxyState` today. Holding the sender in the state follows `LiveSession` in `crates/isograph_cli/src/event.rs:44`.

A daemon starts when the first document of its config opens. A thread runs `isograph start`, connects, sends the editor's `initialize` parameters and reports the result as an event. Today the event loop waits for this. That would stop every project while the script of one `.js` config runs.

### Each kind of message

- A request or notification with a document goes to the server of that document. Its result is final, because names belong to one project. References and rename therefore stay inside one project.
- `shutdown` and every other message without a document goes to the in-process server. The connections to the daemons close when the process exits.
- Capabilities come from the in-process server. They depend on the binary and not on the config. If a daemon answers `initialize` with other capabilities, it was built from another version and the colors can be wrong. The editor then shows a message that names `isograph restart --config <config>`.
- The server does not offer workspace symbols today. A future request of that kind goes to every connected daemon, and the results are joined.
- Request ids stay unchanged. Each connection carries the requests of one editor, so its ids are unique there. The daemons send no requests to the editor. The first one that does needs its ids replaced by the proxy, because two daemons can use the same id.
- Diagnostics pass through if the sending server is the current server of the document, and are dropped otherwise. A document is open in one server at a time. A server publishes an empty list 100 ms after a document leaves it, and that must not erase the errors from the new one.

### A daemon restarts, stops or fails

- If a daemon closes its connection while one of its documents is open, the proxy does what it does today for its one daemon. It answers the pending requests with `ContentModified`, clears the diagnostics, runs `isograph start` and opens the documents again. Other projects do not notice.
- If none of its documents is open, the proxy forgets the daemon. `isograph stop` then stays in effect until a file of that project opens.
- If `isograph start` fails, the editor shows the error once, and the in-process server answers for the documents of that config. The proxy itself answers their `formatting` and `willSaveWaitUntil` requests with `null`. It tries to start the daemon again when a config file changes.

### A config appears, changes or disappears

After `initialized` the proxy asks the editor to report changes of files with the three config names, through `client/registerCapability`. On a report it searches again for each open document. A document whose config changed is closed in the old server and opened in the new one, and the editor is asked to request the colors again.

VS Code implements this registration (`vscode-languageclient` 9.0.1, `lib/common/fileSystemWatcher.js:24`), and so does Zed (v1.33.0, `crates/lsp/src/lsp.rs:897` and `crates/project/src/lsp_store.rs:4658`). They report only files in the opened folders. For a config above them, the user opens the file again or restarts the language server.

A change inside a config of a running daemon is the subject of `config-source.md`. The two docs do not depend on each other.

### The commands

`isograph errors`, `format`, `start`, `stop`, `restart`, `status` and `logs`, and `compile` when it exists, keep their rule. They use `--config` or the nearest config at or above the current folder, and fail otherwise. In the root of this repository they fail with the message that names `--config`.

A command could search below the folder, but `start` would then start daemons that nobody named, and each command would need rules for ignored folders and for combined exit codes. Package managers already run a script in each package, for example `pnpm -r exec isograph errors`.

### The extensions

- Zed: no code changes. The README says that each file uses its nearest config.
- VS Code: no code changes. Its one client already sends the files of every workspace folder. The descriptions of the settings change.
- `pathToConfig` stays in both extensions and `--config` stays in `isograph lsp`. It makes one config answer for every file in the window. It serves a config with another file name, and a user who wants hover in Markdown files that are above the project.
- `isograph.rootDirectory` stays in VS Code. It says where to look for the binary, and it no longer affects the config.
- `.vscode/settings.json` in this repository loses `rootDirectory`, and `pathToIsograph` becomes `target/debug/isograph`.

## Alternatives

### One daemon holds several projects

Relay does this. One config lists the projects, and the server maps each file to a project (`compiler/crates/relay-lsp/src/server/lsp_state.rs:574`). Here the config folder and the config are singletons in the database, and all paths are relative to that folder. Either about 75 memos get a project as an argument, or one process holds one database for each config. In both cases the lock, the port, the log and the commands `start`, `stop` and `status` stop meaning one project, and a slow compile of one project delays the others. The user sees nothing more than with routing.

### The extension starts one server for each config

Zed cannot do this. It runs one server for each name and root folder (`crates/project/src/manifest_tree/server_tree.rs:180`). For JavaScript, TypeScript and Markdown the root is the opened folder, because only Cargo and Python have another rule (`crates/languages/src/lib.rs:314`). The extension returns one command, receives no file name and cannot list a folder (`crates/extension_api/wit/since_v0.6.0/extension.wit:66` and `:92`). In VS Code it works, but it repeats the search in TypeScript, and files without a config still need a server.

### Every config whose globs match

A file could belong to each project that includes it. The proxy would have to load every config above a file, and a `.js` config needs a JavaScript runtime for that. With two owners, hover, rename and diagnostics need a rule for joining two answers. TypeScript continues to a parent `tsconfig.json` if the nearest one leaves the file out ([since 5.7](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-5-7.html#searching-ancestor-configuration-files-for-project-ownership)). We can add that later without changing the routing.

### Find all configs when the folder opens

rust-analyzer looks above the folder and then exactly one level below it, "to avoid cycles the easy way and stop a runaway scan with large projects" (`crates/project-model/src/lib.rs:174`). Other projects need the setting `linkedProjects`. One level would miss `demos/presidents`. A deeper search lists the repository to find configs that the first opened file would find anyway.

### Send files without a config to any running daemon

This is what `--config` does today. It needs a project, and hover then describes the declarations of a project that the file does not belong to.

### What other tools do

- tsserver walks up from each file and stops at a `node_modules` folder (`src/server/editorServices.ts:2602` in 5.9.3). One server holds all projects, and a file without a config gets an inferred project.
- ESLint 10 looks for the config [from the folder of each file](https://eslint.org/docs/latest/use/migrate-to-10.0.0#config-lookup-from-file). Before, it used the current folder.
- graphql-config lists projects in one file and takes the first one that matches the file (`src/config.ts:143`).
- Upstream Isograph reads `./isograph.config.json` and panics if it is missing (`crates/isograph_cli/src/main.rs:70`, `crates/isograph_config/src/compilation_options.rs:148`). It has no pattern for this.

## Steps

Each step is one PR. Step 2 is the first one that colors Markdown files in the root of this repository.

1. Fix an endless loop that exists today. A lone `/` or `*/` in a TypeScript file that also has an iso literal makes the daemon use a full core and never answer again, because `recover_iso_calls` in `crates/isograph_extract_typescript/src/formatting.rs:92` does not advance. A regular expression without its end does the same. `react-api.md` and `declaration-validity.md` in `refactors/` contain such code, so step 2 would expose the bug in this repository.
2. `isograph lsp` without a config above it runs the server in its own process instead of exiting. It answers formatting with `null` until step 6. Otherwise saving a file in the upstream repository would reformat its literals, although i2 rejects the configs there. In its demos, 30 of 48 files would change. The test `lsp_with_no_config_exits_1` changes.
3. `ServerConnection` and `ConfigPath` are extracted. Behavior does not change.
4. The proxy starts and connects a daemon on a thread. Behavior does not change for one config.
5. The proxy compares capabilities and shows the message about different versions. This is useful today, because a daemon that restarts with a new binary can already differ from what the editor was told.
6. Each document goes to the daemon of its nearest config, or of `--config`. The in-process server always runs and answers `initialize`. A config that does not start produces the message. Files without a config are formatted. The READMEs, `event-model.md` and `.vscode/settings.json` change, and `lsp-nearest-config.md` moves to `refactors/past`.
7. The proxy watches for config files through the editor. Until then, a new or deleted config takes effect when a file is opened again, and a repaired one when the language server restarts.

After step 6 the whole case of this repository works. Step 7 covers configs that change while the editor is open.

Tests: steps 1 to 5 extend the tests in `formatting.rs`, `cli.rs` and `lsp_proxy.rs`. Step 6 adds a test in `cli.rs` with two projects that both declare `User.name`, and a Markdown file above them. Step 7 adds one that creates and deletes a config while a file is open. A prototype of the routing in front of today's daemons passed both cases, and the first hover in these small projects took less than 50 ms, including the start of the daemon.

## Decisions

1. A file belongs to the nearest config at or above it, and only to that one.
2. `isograph lsp` routes. One daemon for each config stays.
3. Files without a config are answered in the process of `isograph lsp`.
4. Files without a config are formatted. Files under a config that does not start are not, because the config may belong to another version of Isograph.
5. Configs are searched only upward, and only when a file opens or a config file changes.
6. A file inside `node_modules` has no config.
7. A daemon starts when the first file of its project opens, and it keeps running after the editor closes, as today.
8. The commands do not search below the current folder.
9. `pathToConfig`, `--config` and `rootDirectory` stay.
10. Markdown files above a project get no hover from it. Today's `--config` setting gives them that, and it still can.
