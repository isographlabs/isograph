not behavior-preserving

## What

[PR #2537](https://github.com/isographlabs/isograph/pull/2537) makes `isograph lsp` use the nearest config at or above each open file's folder. The editor can show the definitions, types and errors of two projects in one window. Each rename and each search for references runs in the project of the document where the user asked. With `--config`, that config answers for the whole window.

## Why

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_cli/src/main.rs#L64-L76) loads one config for the language server. The root of this repository has no config. The [presidents](../../../demos/presidents/isograph.config.json) and [pets](../../../demos/pets/isograph.config.json) demos have different plugins. Each needs its own daemon and database.

The [in-process server](../../pending/multiple-configs.md#what-the-editor-receives) can store only files with a path relative to its working directory. Routing a non-file URI or a file on another Windows drive to that server leaves the buffer unavailable for highlighting and formatting.

## Example

The editor opens `app/src/Card.ts` and `admin/src/Card.ts`. Both files contain the same field.

```ts
export const Card = iso(`field User.Card => { name }`)(({ data }) => data.name);
```

Each project has an `isograph.config.json` with `{"source_files":["src/**"]}`. Both `app/src/model.iso` and `admin/src/model.iso` declare the same type.

```iso
struct User { name: String }
```

The reader of `didOpen` finds `admin/isograph.config.json` for the second file. The proxy starts that daemon and queues the open and the editor's request for the definition of `name`. After initialization the daemon gets both messages in order. The editor receives a location in `admin/src/model.iso`. The same request in the first file leads to `app/src/model.iso`.

## Discovery

[adapter.rs](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/adapter.rs#L471) converts only `file` URIs to absolute paths. [discover.rs](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/discover.rs#L137) uses it for the document's folder.

```rust
pub(crate) fn file_path(uri: &lsp_types::Uri) -> Result<AbsolutePath, UriPathError>;

pub(crate) fn config_for_document(
    document: &lsp_types::Uri,
    flag: Option<&Path>,
) -> Result<Option<ConfigPath>, DiscoverError>;
```

- An explicit path goes through `config_path`, including a relative path or a file with a custom name. A failed lookup is an error.
- Without a flag, a non-file URI or a path with a `node_modules` component gives `Ok(None)`. For a file, `nearest_config` starts at its parent, even for an unsaved file. At each folder it checks `CONFIG_FILE_NAMES` in order. The first match goes through `config_path` so two paths to the same config share a daemon. No match gives `Ok(None)`.
- The search reads no globs. An excluded file still belongs to the nearest project. The [shared help text](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lib.rs#L169-L175) for `--config` says that without a flag, `lsp` searches upward from each file's folder and the other commands search upward from the current directory.

## Events and effects

[lsp_stdio.rs](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_stdio.rs#L66) starts `connect_without_config` once in `run`. Its reader and the editor reader send events to the same loop. The editor reader passes the flag from `args.id.config` to `editor_event`. Only a valid `didOpen` becomes `Open`. The reader does the lookup before reading the next message. Other input stays in `Editor`.

```rust
struct ProxyIo {
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    in_process: TcpStream,
    daemons: BTreeMap<ConfigPath, DaemonWriter>,
}

struct DaemonWriter {
    active: Sender<Infallible>,
    sender: Sender<Outgoing>,
    worker: thread::JoinHandle<()>,
}

impl ProxyIo {
    fn finish(self, state: &ProxyState, code: ExitCode) -> ExitCode;
}

fn editor_event(event: StreamEvent, flag: Option<&Path>) -> ProxyEvent;
fn spawn_connect(
    executable: PathBuf,
    id: ConnectionId,
    events: Sender<ProxyEvent>,
) -> DaemonWriter;
fn spawn_daemon_reader(
    stream: TcpStream,
    process: DaemonProcess,
    id: ConnectionId,
    active: Receiver<Infallible>,
    events: Sender<ProxyEvent>,
);
fn run_event_loop(received: &Receiver<ProxyEvent>, mut io: ProxyIo) -> ExitCode;
fn perform(io: &mut ProxyIo, effect: ProxyEffect) -> ControlFlow<ExitCode>;
```

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy.rs#L342), each worker receives a new serial number from `next_connection`. Each event from that worker carries the same ID. The proxy ignores the event if the project has gone away, the attempt has failed or the serial number no longer matches.

```rust
pub(crate) struct ConnectionId {
    pub config: ConfigPath,
    pub serial: u64,
}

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
    pub frame: Frame,
    pub config: Result<Option<ConfigPath>, DiscoverError>,
}

pub(crate) struct DaemonMessageEvent {
    pub id: ConnectionId,
    pub frame: Frame,
}

pub(crate) struct DaemonClosedEvent {
    pub id: ConnectionId,
    pub exit: DaemonExit,
    pub error: Option<ReadMessageError>,
}

pub(crate) struct ReconnectFailedEvent {
    pub id: ConnectionId,
    pub at: Instant,
    pub error: ConnectError,
}

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteInProcess(Outgoing),
    Connect(ConnectionId),
    WriteDaemon(WriteDaemonEffect),
    Disconnect(ConfigPath),
    CapabilitiesChanged(ConfigPath),
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) struct WriteDaemonEffect {
    pub config: ConfigPath,
    pub outgoing: Outgoing,
}
```

`perform` installs the writer from `spawn_connect` on `Connect` and removes it on `Disconnect`. The worker passes the config path to [connect](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_client.rs#L157) and the ID to `spawn_daemon_reader`. The first write queues `initialize` immediately, so `Connected` and `DaemonConnection.config` go away.

```rust
pub(crate) struct DaemonConnection {
    pub to_daemon: TcpStream,
    pub from_daemon: TcpStream,
    pub process: DaemonProcess,
}
```

The writer shuts down both halves of the socket on channel close or failed write, so the reader ends even when the daemon is waiting for `initialize`. The reader cannot take a message from the writer's queue to tell whether the proxy dropped the writer. Each writer therefore holds the sole sender of an empty channel, `active`, and drops it before `sender`. When the socket closes the reader checks `active.try_recv()` once. If disconnected, the proxy ended the session and the reader returns. Otherwise the reader calls [DaemonProcess::exit](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_client.rs#L123-L152) and reports the close. An intentional disconnect never waits for the daemon's lock.

The editor's `exit` goes only to the in-process server. After the last effect, `run_event_loop` passes the final state and exit code to `io.finish`. That method drops all senders and joins the workers for which `is_connected` finds `Connection::Connected`. Workers still starting a daemon cannot delay exit.

## Routing

```rust
#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<Uri, OpenDocument>,
    in_process: ServerConnection,
    daemons: BTreeMap<ConfigPath, Daemon>,
    next_connection: u64,
    next_proxy_request: u64,
    shutdown: Option<RequestId>,
}

struct OpenDocument {
    item: TextDocumentItem,
    config: Result<Option<ConfigPath>, ()>,
}

struct Daemon {
    serial: u64,
    connection: Connection,
    recent_crashes: Vec<Instant>,
}

impl ProxyState {
    pub(crate) fn is_connected(&self, config: &ConfigPath) -> bool;
}

enum Connection {
    Connecting(Vec<Queued>),
    Connected(ServerConnection),
    NotStarted,
}

enum Queued {
    Editor(Frame),
    Composed(Message),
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
    open: Queued,
) -> Vec<ProxyEffect>;
fn close_document(state: &mut ProxyState, uri: &Uri, frame: Option<Frame>) -> Vec<ProxyEffect>;
fn from_daemon(state: &mut ProxyState, event: DaemonMessageEvent) -> Vec<ProxyEffect>;
fn daemon_closed(state: &mut ProxyState, event: DaemonClosedEvent) -> Vec<ProxyEffect>;
fn disconnect(state: &mut ProxyState, config: &ConfigPath) -> Vec<ProxyEffect>;
fn next_step(daemon: &mut Daemon, at: Instant) -> NextStep;
```

While a project initializes, the proxy queues editor requests and notifications for that project as `Queued::Editor`. It inspects [`Frame.message`](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_frame.rs#L27-L30) to route a request, match a cancellation or remove messages on close. Replay forwards `Frame.bytes` unchanged, so waiting for initialization preserves extension fields and the exact JSON representation of large numbers. The proxy uses `Queued::Composed` for messages it creates, including a new `didOpen` with the latest text after a disconnect. [Replies to daemon requests](./pr-proxy-refresh.md) bypass the queue.

The CLI sends `isograph/compile`, `isograph/errors`, `isograph/graph` and `isograph/watchErrors` [directly to the daemon](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_client.rs#L251-L272). After `initialized` and before `shutdown`, the proxy answers these four methods on editor stdio with [`MethodNotFound` and the request's ID](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy.rs#L473-L491). During the handshake and after shutdown, requests go to the in-process server. The [server in the proxy](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/daemon.rs#L186-L220) has no disk reader to complete a project read.

1. The in-process server answers `initialize` and gets `initialized`. Its capabilities and the editor's initialization parameters stay in `handshake`. It handles editor messages without a document, including `shutdown`. A response from the editor returns to the connection whose `requests_to_editor` contains the ID. A cancellation follows the corresponding pending or queued request.
2. `open_document` records the item and lookup result. On a discovery error the proxy shows the error through `NoDaemon::NotConnected` and stores `Err(())`. The in-process server gets that file, a file with no config or a file whose daemon is `NotStarted`. The proxy answers formatting, `willSaveWaitUntil`, definition, references, prepare rename and rename with `null` for these files.
3. The first open for a config starts a connection. Each daemon gets the editor's initialization parameters with `proxy_initialize_id()`. Only in `Connecting` does the proxy consume that response itself. On success it emits `CapabilitiesChanged` if the capabilities differ, sends `initialized`, then sends the queue in order, including `didOpen`. A request enters `pending` when sent. Each ordinary response goes to the editor with its original ID. A private initialization error gives `NoDaemon::Initialize(error.message)` and follows step 6 without sending the queue to that daemon.
4. The proxy routes by `params.textDocument.uri`. Full-sync `didChange` replaces the saved text and version immediately, also while connecting. Sending the queue does not apply those changes to the saved text again. `close_document` removes the saved document. For a connected server it sends `didClose` and marks pending requests for the URI `Closed`. Their replies become `ContentModified` even if the file reopened. While connecting, it removes the URI's queued messages, including cancellations of its requests, and answers each removed request with `ContentModified`.
5. A daemon disconnect discards only that session. Its outstanding editor requests get `ContentModified`. If no document of that config remains open, the proxy forgets the daemon. Otherwise the proxy reconnects after a stop and applies `MAX_RESTARTS` and `CRASH_PERIOD` to crashes and retryable failures of that config alone. For a previously connected daemon, its queue starts with one `didOpen` per open item using the latest text and version. A retry during initialization retains the queue unchanged.
6. When the daemon cannot start or retries run out, the proxy sends `Disconnect`, marks the project `NotStarted` and delivers its queue through the in-process rules. The editor gets the project path and reason once for the config. Other projects keep their connections. After `shutdown` the proxy starts no daemon. On `exit` or editor EOF it drops the connections and exits successfully. A failed in-process server ends the proxy.

## Diagnostics

Each server keeps its last nonempty publication for each URI in `diagnosed`. An empty list removes that entry. For an open document, only its current server can replace or clear the editor's list. The proxy recomputes the visible list on a change of server, including the loss of a connection. A late empty list from another server cannot erase the new errors. The cache matters because [publish_to_client](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/diagnostics.rs#L92) sends only changes.

The proxy [matches diagnostics by decoded file path](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy_diagnostics.rs#L14-L34). If the editor opens `file:///work/%61.md` and `file:///work/a.md`, each open URI receives its current server’s diagnostics for `/work/a.md`. Closing the last fallback buffer for that path removes the in-process server’s cached diagnostics for it.

For a closed file, the proxy uses the nearest connected project whose folder contains that file, in `CONFIG_FILE_NAMES` order within a folder. With `--config` the selected project supplies all its diagnostics.

For a closed file outside every connected project folder, the proxy combines the current diagnostics from every connected project that reports the file. It sends one list because [each publication replaces the previous list for that URI](https://github.com/microsoft/language-server-protocol/blob/gh-pages/_specifications/lsp/3.17/language/publishDiagnostics.md). If Pets and Presidents report errors in the same plugin file and Pets clears its errors or disconnects, the editor still shows the Presidents errors. The list follows config-path order and preserves the order within each project. It includes a version only when every reporting project supplies the same version.

When a daemon closes without open documents, `disconnect` removes the daemon entry and its publications, drops the sender through `Disconnect` and updates the editor for every affected URI. Connecting a nearer project can change the visible diagnostics of a closed file even if the new project has no errors there.

## Tests and demo

- In [cli.rs](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/ts_graphql_react_isograph_cli/tests/cli.rs#L539), one stdio session checks the two definition locations in temporary `app` and `admin` projects and semantic tokens for a Markdown file outside both. The startup, shared daemon, explicit config, restart and crash cases open a document and wait for an answer before inspecting or stopping the daemon. Empty input starts no daemon. The invalid config and exhausted retry cases check the message, ask for tokens through the fallback and close stdin before waiting for the proxy.
- In [the proxy tests](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy_tests.rs#L193), events for two projects check that a waiting connection blocks only its own messages, that replay uses each edit exactly once and that closing or losing one project leaves the other project's requests and diagnostics intact. [The diagnostics tests](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy_diagnostics_tests.rs#L34) check that a late clear from an outer project leaves the nested project's errors visible. [The discovery tests](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/discover.rs#L632) cover a nested config, `node_modules` and an explicit path.
- After [a failed private initialization](https://github.com/isographlabs/isograph/blob/9aea3b3a52e9661e734ffd026623bac39d1e82d4/crates/isograph_cli/src/lsp_proxy_tests.rs#L362), the proxy ignores a late close from that attempt and continues serving the project’s files in-process. An `isograph/compile` request over stdio gets `MethodNotFound` without waiting for a project read.
- [The event model](../../../docs-website/docs/design-docs/event-model.md#editor-connections) describes the two kinds of connection, discovery on open and failure per project. Both demos already have a config. [The editor settings PR](../../pending/multiple-configs/pr-editor-settings.md) covers the binaries that run the demos.

## Checks

```sh
cargo test -p isograph_cli --lib
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the proxy request IDs](./pr-proxy-refresh.md). The routing change landed in [commit `9aea3b3a52`](https://github.com/isographlabs/isograph/commit/9aea3b3a52e9661e734ffd026623bac39d1e82d4).
