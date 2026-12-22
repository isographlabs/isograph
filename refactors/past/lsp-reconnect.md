# `isograph lsp` survives a daemon restart

`isograph lsp` is a framing proxy between the editor (stdio) and the daemon (TCP). When the daemon connection closes and the editor has not sent `exit`, the proxy answers the editor's unanswered requests, clears the diagnostics the old daemon published, runs `isograph start`, connects, and replays the session to the new daemon. The editor keeps its server.

One shippable change.

## What the user does

The user edits in Zed or VS Code while `scripts/watch-rs-build.sh` rebuilds and runs `isograph restart`. The editor's language server stays up:

- A request in flight when the daemon goes away is answered with `ContentModified` (-32801). The LSP spec reserves this code for a result invalidated by a server state change, and editors do not show it to the user. `RequestCanceled` (-32800) is for a client cancel, and `ServerCancelled` (-32802) only applies to requests that declare server cancellation.
- Diagnostics from the old daemon disappear when it goes away. The new daemon publishes diagnostics for each replayed document.
- An editor whose `initialize` advertised `workspace.semanticTokens.refreshSupport` receives `workspace/semanticTokens/refresh` after the replay and requests tokens again.
- Messages the editor sends during the replay reach the new daemon after the replay, in order.
- If `isograph start` or the connection fails, `isograph lsp` writes the error to stderr and exits nonzero. `exit` or EOF on stdin exits 0, as before.

`isograph stop` while an editor is open now starts a new daemon, because the proxy runs `isograph start` after every close.

## Threads

- The stdin reader thread reads frames from stdin and sends `ProxyEvent::Editor`.
- One daemon reader thread per connection reads frames from the daemon and sends `ProxyEvent::Daemon`. Each reader sends `Ended` or `Failed` last and returns.
- The main thread owns `ProxyState` and runs `run_event_loop`: it receives an event, calls `handle`, and runs each returned effect with `perform`. `perform` writes to stdout and to the daemon socket, and runs the reconnect.

The channel is a `crossbeam::channel::unbounded`, so neither reader blocks on the main thread, and neither peer blocks writing to the proxy.

## Framing

`lsp_server::Message` deserializes `"result": null` to `None` and then serializes the response with neither `result` nor `error`. vscode-jsonrpc rejects that response. A null hover or a null semantic tokens result is common, so the proxy forwards the bytes it read and parses the message only to inspect it. `lsp_server` does not expose a raw frame reader. The daemon already reads frames with `read_content_length` in `lsp_socket.rs`; that code moves to `lsp_frame.rs` and gains `read_body` and `Frame::read`.

```rust
// from crates/isograph_cli/src/lsp_frame.rs
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadMessageError {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("malformed header: {0:?}")]
    MalformedHeader(String),
    #[error("invalid Content-Length: {0}")]
    ContentLength(std::num::ParseIntError),
    #[error("no Content-Length")]
    NoContentLength,
    #[error("the stream ended before the end of the body")]
    TruncatedBody,
    #[error("malformed LSP payload: {0}")]
    Payload(serde_json::Error),
}

/// One LSP message: the bytes that carry it on the wire, and the message.
#[derive(Debug)]
pub(crate) struct Frame {
    pub bytes: Vec<u8>,
    pub message: Message,
}

impl Frame {
    /// Returns `None` at the end of the stream. The bytes carry only the
    /// Content-Length header.
    pub(crate) fn read(reader: &mut impl BufRead) -> Result<Option<Frame>, ReadMessageError>;
}

/// Returns `None` at the end of the stream.
pub(crate) fn read_message(reader: &mut impl BufRead) -> Result<Option<Message>, ReadMessageError>;

fn parse(body: &[u8]) -> Result<Message, ReadMessageError>;

/// Returns `None` at the end of the stream.
fn read_body(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>, ReadMessageError>;

/// Returns `None` at the end of the stream.
fn read_content_length(reader: &mut impl BufRead) -> Result<Option<u64>, ReadMessageError>;
```

`ReadMessageError` and `read_content_length` move verbatim from `lsp_socket.rs`; `ReadMessageError` becomes `pub(crate)`. `read_message` keeps its behavior and is `read_body` then `parse`. `lsp_socket.rs` imports `crate::lsp_frame::{ReadMessageError, read_message}`.

A frame whose body does not parse as an LSP message is a `Failed` read. The daemon parses with the same `serde_json::from_slice::<Message>`, so every frame the proxy rejects is one the daemon would also reject.

## Types

```rust
// from crates/isograph_cli/src/lsp_proxy.rs
const PROXY_INITIALIZE_ID: &str = "isograph-lsp/initialize";

#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Daemon(StreamEvent),
}

#[derive(Debug)]
pub(crate) enum StreamEvent {
    Message(Frame),
    Ended,
    Failed(ReadMessageError),
}

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteDaemon(Outgoing),
    /// Runs `isograph start`, connects, and makes the new connection the one
    /// that `WriteDaemon` writes to.
    Reconnect,
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) enum Outgoing {
    Forwarded(Vec<u8>),
    Composed(Message),
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum ProxyError {
    #[error("reading from the editor: {0}")]
    Editor(ReadMessageError),
    #[error("reading from the daemon: {0}")]
    Daemon(ReadMessageError),
}

/// What the editor sent that a new daemon connection needs to be sent again.
#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    /// Editor requests written to the daemon that the daemon has not answered.
    pending: BTreeSet<RequestId>,
    /// The documents whose last diagnostics from the daemon were not empty.
    diagnosed: BTreeSet<lsp_types::Uri>,
    connection: Connection,
    /// Requests from the proxy to the editor that the editor has not answered.
    proxy_requests: BTreeSet<RequestId>,
    next_proxy_request: u64,
}

#[derive(Default)]
enum Handshake {
    #[default]
    NotStarted,
    /// The editor sent `initialize`, and the daemon has not answered it.
    Requested(InitializeRequest),
    /// The daemon answered the editor's `initialize`, and the editor has not
    /// sent `initialized`.
    Answered(EditorInitialize),
    Initialized(EditorInitialize),
}

struct InitializeRequest {
    id: RequestId,
    initialize: EditorInitialize,
}

struct EditorInitialize {
    params: serde_json::Value,
    semantic_tokens_refresh: SemanticTokensRefreshSupport,
}

#[derive(Clone, Copy)]
enum SemanticTokensRefreshSupport {
    Supported,
    Unsupported,
}

#[derive(Default)]
enum Connection {
    #[default]
    Open,
    /// The proxy sent its own `initialize` to a new daemon and waits for the
    /// answer. Editor messages wait here, in order.
    Replaying(Vec<Frame>),
}
```

The `initialize` params are kept as the JSON the editor sent, so the replay sends the daemon the same params. Refresh support is read once, when the editor's `initialize` is recorded.

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
#[derive(Debug, thiserror::Error)]
enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn isograph start: {0}")]
    Spawn(io::Error),
    #[error("isograph start failed: {0}")]
    Start(ExitStatus),
    #[error("{0}")]
    Port(#[from] crate::discover::PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
}

/// The streams the proxy writes to, and what a reconnect needs.
struct ProxyIo<'a> {
    args: &'a LspArgs,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    daemon: TcpStream,
}
```

`LspError::Start` is new. The first connection still exits with the status of `isograph start` and prints nothing for it, as before; a reconnect prints it.

## What `handle` does

`handle` matches the event and calls one function per case.

```rust
// from crates/isograph_cli/src/lsp_proxy.rs
pub(crate) fn handle(state: &mut ProxyState, event: ProxyEvent) -> Vec<ProxyEffect> {
    match event {
        ProxyEvent::Editor(StreamEvent::Message(frame)) => from_editor(state, frame),
        ProxyEvent::Editor(StreamEvent::Ended) => ProxyEffect::Exit(ExitCode::SUCCESS).wrap_vec(),
        ProxyEvent::Editor(StreamEvent::Failed(error)) => vec![
            ProxyEffect::Report(ProxyError::Editor(error)),
            ProxyEffect::Exit(ExitCode::FAILURE),
        ],
        ProxyEvent::Daemon(StreamEvent::Message(frame)) => from_daemon(state, frame),
        ProxyEvent::Daemon(StreamEvent::Ended) => daemon_closed(state),
        ProxyEvent::Daemon(StreamEvent::Failed(error)) => {
            let mut effects = ProxyEffect::Report(ProxyError::Daemon(error)).wrap_vec();
            effects.extend(daemon_closed(state));
            effects
        }
    }
}

fn from_editor(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect>;
fn to_daemon(state: &mut ProxyState, frame: Frame) -> ProxyEffect;
fn editor_initialize(params: serde_json::Value) -> EditorInitialize;
fn record_notification(state: &mut ProxyState, notification: &Notification);
fn record_change(state: &mut ProxyState, params: lsp_types::DidChangeTextDocumentParams);
fn from_daemon(state: &mut ProxyState, frame: Frame) -> Vec<ProxyEffect>;
fn daemon_closed(state: &mut ProxyState) -> Vec<ProxyEffect>;
fn finish_replay(state: &mut ProxyState) -> Vec<ProxyEffect>;
fn proxy_initialize_id() -> RequestId;
```

`from_editor` (called by `handle`):

- `exit`: when the connection is `Open`, forward it to the daemon; then `Exit(SUCCESS)`.
- A response whose id is in `proxy_requests`: remove the id and write nothing.
- Anything else: `to_daemon` when `Open`, or push to the `Replaying` queue.

`to_daemon` (called by `from_editor`, `daemon_closed`, `finish_replay`) records what the frame changes and returns `WriteDaemon(Forwarded(bytes))`. Recording at the write keeps the record equal to what the daemon was sent.

- `initialize` request: `handshake = Requested { id, initialize: editor_initialize(params) }`.
- Any other request: insert its id into `pending`.
- `initialized`: `Answered(initialize)` becomes `Initialized(initialize)`.
- `didOpen`: insert the `TextDocumentItem`.
- `didChange` (`record_change`): with exactly one content change and no range, set the document's text and version. The daemon ignores any other change (`adapter.rs` `did_change`), and so does the record.
- `didClose`: remove the document.

`from_daemon` (called by `handle`):

- The response to `PROXY_INITIALIZE_ID`: `finish_replay`.
- Any other response: `Requested` with that id becomes `Answered`; remove the id from `pending`; forward to the editor.
- `textDocument/publishDiagnostics`: insert the uri into `diagnosed` when the list is not empty, remove it when empty; forward.
- Anything else: forward.

`daemon_closed` (called by `handle`) returns, in order:

1. A `ContentModified` error response for each id in `pending`, which it empties.
2. A `publishDiagnostics` with an empty list for each uri in `diagnosed`, which it empties.
3. `Reconnect`.
4. By handshake: `NotStarted` sends nothing; `Requested` resends the editor's own `initialize` with the editor's id, so the editor receives the new daemon's answer; `Answered` and `Initialized` send `initialize` with `PROXY_INITIALIZE_ID` and the editor's params and set `Connection::Replaying`, keeping a queue that an earlier replay left. For `NotStarted` and `Requested`, the queue goes through `to_daemon`.

`finish_replay` (called by `from_daemon`) sets `Connection::Open` and returns: when the handshake is `Initialized`, `initialized` and a `didOpen` for each document with its latest text and version; then the queue through `to_daemon`; then, when the handshake is `Initialized` and the editor supports it, `workspace/semanticTokens/refresh` with id `isograph-lsp/refresh/{next_proxy_request}`, recorded in `proxy_requests`. The daemon publishes diagnostics for each replayed document after its `didOpen` (`adapter.rs` `on_did_open` arms the diagnostics debounce).

The proxy writes the `didOpen`s to the socket before it writes the refresh to the editor, and the daemon's session thread forwards messages to its event loop in order, so every replayed document is open in the daemon before any request that the editor sends after the refresh.

## `lsp_stdio.rs`

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
pub fn run(args: &LspArgs) -> ExitCode;
```

Before:

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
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
```

After:

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
#[expect(clippy::print_stderr)]
pub fn run(args: &LspArgs) -> ExitCode {
    let (daemon, from_daemon) = match connect(args) {
        Ok(pair) => pair,
        Err(LspError::Start(status)) => return exit_from_status(status),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let (events, received) = crossbeam::channel::unbounded();
    let editor_events = events.clone();
    thread::spawn(move || {
        read_stream(
            io::stdin().lock(),
            ProxyEvent::Editor,
            editor_events.reference(),
        )
    });
    spawn_daemon_reader(from_daemon, events.clone());
    run_event_loop(
        received.reference(),
        ProxyIo {
            args,
            events,
            stdout: io::stdout(),
            daemon,
        },
    )
}
```

`copy_stdio` and `FlushStdout` are deleted. `start_daemon`, `connect_pair` and `exit_from_status` stay as they are. New functions:

```rust
// from crates/isograph_cli/src/lsp_stdio.rs
/// Runs `isograph start` and connects to the daemon it reports. Returns the
/// stream to write to and the stream to read from.
fn connect(args: &LspArgs) -> Result<(TcpStream, TcpStream), LspError>;

fn exit_code(error: &LspError) -> ExitCode;

fn spawn_daemon_reader(stream: TcpStream, events: Sender<ProxyEvent>);

/// Sends each message read from `reader`, then `Ended` or `Failed`.
fn read_stream(
    mut reader: impl BufRead,
    event: fn(StreamEvent) -> ProxyEvent,
    events: &Sender<ProxyEvent>,
);

fn run_event_loop(received: &Receiver<ProxyEvent>, mut io: ProxyIo<'_>) -> ExitCode;

fn perform(io: &mut ProxyIo<'_>, effect: ProxyEffect) -> ControlFlow<ExitCode>;

fn write(writer: &mut impl Write, outgoing: Outgoing) -> io::Result<()>;
```

- `connect` (called by `run` and `perform`) is `start_daemon`, a nonzero status as `LspError::Start`, then `connect_pair`. The first connection and every reconnect take this path, and it waits the way `isograph start` waits.
- `run_event_loop` (called by `run`) receives, calls `handle`, and performs each effect until one returns `Break(code)`. It does not match on the event or the effect.
- `perform` (called by `run_event_loop`): `WriteEditor` writes and flushes stdout, and a failed write is `Break(SUCCESS)`, as the byte copier exited 0. `WriteDaemon` ignores a failed write, because the daemon reader reports the close. `Reconnect` calls `connect`, spawns a reader for the new stream, and replaces `io.daemon`; on error it writes `reconnecting to the isograph daemon: {error}` and breaks with `exit_code`. `Report` writes the error. `Exit(code)` breaks.
- `write` writes `Forwarded` bytes and flushes, or `Message::write` for `Composed`.

## Test

One test in `crates/ts_graphql_react_isograph_cli/tests/cli.rs`, `lsp_survives_a_daemon_restart`. The `isograph lsp` child starts the daemon with no flags, and `isograph restart` passes none, so a daemon started by the proxy's `isograph start` and one started by `restart` are the same.

1. Spawn `isograph lsp` in a fresh fixture, `initialize` with `workspace.semanticTokens.refreshSupport: true`, `initialized`, `didOpen` of `src/Home.ts` with `CONTENTS`.
2. `semanticTokens/full`; assert the first token is the keyword.
3. Run `isograph restart`; assert success.
4. Read the proxy's stdout until `workspace/semanticTokens/refresh` arrives, and answer it with a null result. The refresh is written after the replay, so the read is the wait.
5. `semanticTokens/full`; assert the same first token.
6. Close stdin; assert the proxy exits 0.
