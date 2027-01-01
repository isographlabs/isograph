not behavior-preserving

## What

`isograph lsp` uses the nearest config above each open file. The editor can show the definitions, types and errors of two projects in one window. Each rename and each search for references runs in the project of the document where the user asked. With `--config`, that config answers for the whole window.

## Why

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_cli/src/main.rs#L64-L76) loads one config for the language server. The root of this repository has no config. The [presidents](../../../demos/presidents/isograph.config.json) and [pets](../../../demos/pets/isograph.config.json) demos have different plugins. Each needs its own daemon and database.

## Example

The editor opens `app/src/Card.ts` and `admin/src/Card.ts`. Both files contain the same field.

```ts
export const Card = iso(`field User.Card => { name }`)(
  ({ data }) => data.name,
);
```

Each project has an `isograph.config.json` with `{"source_files":["src/**"]}`. Both `app/src/model.iso` and `admin/src/model.iso` declare the same type.

```iso
struct User { name: String }
```

The reader of `didOpen` finds `admin/isograph.config.json` for the second file. The proxy starts that daemon and queues the open and the editor's request for the definition of `name`. After initialization the daemon gets both messages in order. The editor receives a location in `admin/src/model.iso`. The same request in the first file leads to `app/src/model.iso`.

## Discovery

[adapter.rs](../../../crates/isograph_cli/src/adapter.rs) exposes the existing URI conversion. [discover.rs](../../../crates/isograph_cli/src/discover.rs) uses it for the document's folder.

```rust
pub(crate) fn file_path(uri: &Uri) -> Result<AbsolutePath, UriPathError>;

pub(crate) fn config_for_document(
    document: &Uri,
    flag: Option<&Path>,
) -> Result<Option<ConfigPath>, DiscoverError>;
```

- An explicit path goes through `config_path`, including a relative path or a file with a custom name. A failed lookup is an error.
- Without a flag, a non-file URI or a path with a `node_modules` component gives `Ok(None)`. For a file, `nearest_config` starts at its parent, even for an unsaved file. At each folder it checks `CONFIG_FILE_NAMES` in order. The first match goes through `config_path` so two paths to the same config share a daemon. No match gives `Ok(None)`.
- The search reads no globs. An excluded file still belongs to the nearest project. No other CLI command changes how it finds a config.

## Events and effects

[lsp_stdio.rs](../../../crates/isograph_cli/src/lsp_stdio.rs) starts `connect_without_config` once in `run`. Its reader and the editor reader send events to the same loop. The editor reader passes the flag from `args.id.config` to `editor_event`. Only a valid `didOpen` becomes `Open`. The reader does the lookup before reading the next message. Other input stays in `Editor`.

```rust
struct ProxyIo {
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    in_process: TcpStream,
    daemons: BTreeMap<ConfigPath, Sender<Outgoing>>,
}

fn editor_event(event: StreamEvent, flag: Option<&Path>) -> ProxyEvent;
fn spawn_connect(
    executable: PathBuf,
    config: ConfigPath,
    events: Sender<ProxyEvent>,
) -> Sender<Outgoing>;
fn spawn_daemon_reader(
    stream: TcpStream,
    process: DaemonProcess,
    config: ConfigPath,
    events: Sender<ProxyEvent>,
);
fn run_event_loop(received: &Receiver<ProxyEvent>, io: ProxyIo) -> ExitCode;
fn perform(io: &mut ProxyIo, effect: ProxyEffect) -> ControlFlow<ExitCode>;
```

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), each daemon event carries the config of the worker that sent it.

```rust
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Open(OpenEvent),
    InProcess(StreamEvent),
    DaemonMessage(DaemonMessageEvent),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

pub(crate) struct OpenEvent {
    pub item: TextDocumentItem,
    pub config: Result<Option<ConfigPath>, DiscoverError>,
}

pub(crate) struct DaemonMessageEvent {
    pub config: ConfigPath,
    pub frame: Frame,
}

pub(crate) struct DaemonClosedEvent {
    pub config: ConfigPath,
    pub exit: DaemonExit,
    pub error: Option<ReadMessageError>,
}

pub(crate) struct ReconnectFailedEvent {
    pub config: ConfigPath,
    pub at: Instant,
    pub error: ConnectError,
}

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteInProcess(Outgoing),
    Connect(ConfigPath),
    WriteDaemon(WriteDaemonEffect),
    Disconnect(ConfigPath),
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) struct WriteDaemonEffect {
    pub config: ConfigPath,
    pub outgoing: Outgoing,
}
```

`perform` installs the sender from `spawn_connect` on `Connect` and removes it on `Disconnect`. The worker passes the config path to `connect`. The first write queues `initialize` on the sender immediately, so the proxy needs no `Connected` event. The worker passes the path from `DaemonConnection.config` to `spawn_daemon_reader`. A worker reports either a failed connection or the messages of its socket followed by its close. Each config has at most one worker until that terminal event. A failed write to a daemon still leaves the reader responsible for reporting the close.

## Routing

```rust
#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<Uri, OpenDocument>,
    in_process: ServerConnection,
    daemons: BTreeMap<ConfigPath, Daemon>,
    next_proxy_request: u64,
    shutdown: Option<RequestId>,
}

struct OpenDocument {
    item: TextDocumentItem,
    config: Result<Option<ConfigPath>, ()>,
}

struct Daemon {
    connection: Connection,
    recent_crashes: Vec<Instant>,
}

enum Connection {
    Connecting(Vec<Message>),
    Connected(ServerConnection),
    NotStarted,
}

#[derive(Default)]
struct ServerConnection {
    pending: BTreeMap<RequestId, PendingRequest>,
    diagnosed: BTreeMap<Uri, PublishDiagnosticsParams>,
    requests_to_editor: BTreeMap<RequestId, RequestId>,
}

enum PendingRequest {
    Document(Uri),
    Closed,
    Other,
}

fn open_document(
    state: &mut ProxyState,
    item: TextDocumentItem,
    config: Result<Option<ConfigPath>, DiscoverError>,
) -> Vec<ProxyEffect>;
fn close_document(state: &mut ProxyState, uri: &Uri) -> Vec<ProxyEffect>;
fn from_daemon(state: &mut ProxyState, event: DaemonMessageEvent) -> Vec<ProxyEffect>;
fn daemon_closed(state: &mut ProxyState, event: DaemonClosedEvent) -> Vec<ProxyEffect>;
fn next_step(daemon: &mut Daemon, at: Instant) -> NextStep;
```

1. The in-process server answers `initialize` and gets `initialized`. Its capabilities and the editor's initialization parameters stay in `handshake`. It handles messages without a document, including `shutdown`. A response from the editor returns to the connection whose `requests_to_editor` contains the ID. A cancellation follows the corresponding pending or queued request.
2. `open_document` records the item and lookup result. On a discovery error the proxy shows the error through `NoDaemon::NotConnected` and stores `Err(())`. The in-process server gets that file, a file with no config or a file whose daemon is `NotStarted`. The proxy answers formatting, `willSaveWaitUntil`, definition, references, prepare rename and rename with `null` for these files.
3. The first open for a config starts a connection. Each daemon gets the editor's initialization parameters with `proxy_initialize_id()`. Only in `Connecting` does the proxy consume that response itself. It compares capabilities, sends `initialized`, then sends the queue in order, including `didOpen`. A request enters `pending` when sent. Each ordinary response goes to the editor with its original ID.
4. The proxy routes by `params.textDocument.uri`. Full-sync `didChange` replaces the saved text and version immediately, also while connecting. Sending the queue does not apply those changes to the saved text again. `close_document` removes the saved document. For a connected server it sends `didClose` and marks pending requests for the URI `Closed`. Their replies become `ContentModified` even if the file reopened. While connecting, it removes the URI's queued messages, including cancellations of its requests, and answers each removed request with `ContentModified`.
5. A daemon disconnect discards only that session. Its outstanding editor requests get `ContentModified`. If no document of that config remains open, the proxy forgets the daemon. Otherwise the proxy reconnects after a stop and applies `MAX_RESTARTS` and `CRASH_PERIOD` to crashes and retryable failures of that config alone. For a previously connected daemon, its queue starts with one `didOpen` per open item using the latest text and version. A retry during initialization retains the queue unchanged.
6. When the daemon cannot start or retries run out, the proxy reports the reason once for the config, marks it `NotStarted` and delivers its queue through the in-process rules. The error message identifies the project. Other projects keep their connections. After `shutdown` the proxy starts no daemon. On `exit` or editor EOF it drops the connections and exits successfully. A failed in-process server ends the proxy.

## Diagnostics

Each server keeps its last nonempty publication for each URI in `diagnosed`. An empty list removes that entry. For an open document, only its current server can replace or clear the editor's list. The proxy recomputes the visible list on a change of server, including the loss of a connection. A late empty list from another server cannot erase the new errors. The cache matters because [publish_to_client](../../../crates/isograph_cli/src/diagnostics.rs) sends only changes.

Project diagnostics include closed source files, the config and plugin files. For a closed file, the proxy uses the nearest of the connected projects whose folder contains that file. With `--config` the selected project supplies all its diagnostics. A plugin file outside every project folder still receives diagnostics from the project that reports it. Closing an editor buffer removes the in-process server's diagnostics for that buffer.

## Tests and demo

- In [cli.rs](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs), one stdio session checks the two definition locations above and semantic tokens for a Markdown file at the root. The startup, shared daemon, explicit config, restart and crash cases open a document and wait for an answer before inspecting or stopping the daemon. Empty input starts none. The invalid config and exhausted retry cases check the message, ask for tokens through the fallback and close stdin before waiting for the proxy.
- In `lsp_proxy.rs`, events for two projects check that a waiting connection blocks only its own messages, that replay uses each edit exactly once and that closing or losing one project leaves the other project's requests and diagnostics intact. A late clear from the outer project leaves the nested project's diagnostics visible. The discovery cases cover a nested config, `node_modules` and an explicit path.
- [The event model](../../../docs-website/docs/design-docs/event-model.md#outer) describes the two kinds of connection, discovery on open and failure per project. Both demos already have a config. The editor can open both in one window using the test plugin binary.

## Checks

```sh
cargo test -p isograph_cli --lib
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the proxy request IDs](./pr-proxy-refresh.md) and [the capability comparison](./pr-compare-capabilities.md). An independent subagent reviews the PR and the owner approves it before landing.

## Decision for the owner

Two projects can report errors for the same closed plugin file outside both project folders. [Each publication replaces all earlier diagnostics for that URI](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/publishDiagnostics.md). What should the editor show when both projects report errors for that file?
