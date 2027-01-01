not behavior-preserving

## What

The `isograph lsp` proxy warns the editor when a replacement daemon advertises different LSP capabilities. The proxy keeps the connection open and reopens the documents.

## Why

The editor interprets each semantic token index using the legend it received at startup. If the new daemon assigns the same index to another kind of token, the editor can show the wrong color. Restarting the daemon alone leaves the editor with the original legend.

## The config of the connection

[connect](../../../crates/isograph_cli/src/lsp_client.rs#L157) returns the canonical `ConfigPath` that it passed to `start --config`. The command client in `request` ignores this field. The worker in [lsp_stdio.rs](../../../crates/isograph_cli/src/lsp_stdio.rs) sends the path with `Connected`. At startup `run` passes the path to `run_event_loop`, which creates `ProxyState` with it. On a reconnect `handle` replaces `state.config` when it receives `Connected`, before any message from that daemon.

```rust
pub(crate) struct DaemonConnection {
    pub to_daemon: TcpStream,
    pub from_daemon: TcpStream,
    pub process: DaemonProcess,
    pub config: ConfigPath,
}

#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Connected(ConfigPath),
    DaemonMessage(Frame),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

fn run_event_loop(
    received: &Receiver<ProxyEvent>,
    mut io: ProxyIo<'_>,
    config: ConfigPath,
) -> ExitCode;
```

## The two answers to initialize

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), the successful response to the editor's `initialize` supplies `result.capabilities`. `InitializedServer` holds that JSON value together with the editor's original parameters. `ProxyState::new` replaces `ProxyState::default`.

```rust
pub(crate) struct ProxyState {
    config: ConfigPath,
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    server: ServerConnection,
    connection: Connection,
    recent_crashes: Vec<Instant>,
    shutdown: Option<RequestId>,
}

impl ProxyState {
    pub(crate) fn new(config: ConfigPath) -> Self;
}

#[derive(Default)]
enum Handshake {
    #[default]
    NotStarted,
    Requested(InitializeRequest),
    Answered(InitializedServer),
    Initialized(InitializedServer),
}

struct InitializedServer {
    initialize: EditorInitialize,
    capabilities: serde_json::Value,
}

fn capabilities_changed(config: &ConfigPath) -> Message;
```

`daemon_closed` uses the stored parameters to initialize the replacement daemon. Only while `Connection::Replaying` holds the waiting frames does `from_daemon` treat the response to `proxy_initialize_id()` as private. An editor request with that string as its ID gets its response as usual.

For a successful private response, `from_daemon` compares the two `result.capabilities` values by JSON equality. A difference produces one `WriteEditor` with the `window/showMessage` notification from `capabilities_changed` at level `Warning`. The command uses [executable_name](../../../crates/isograph_cli/src/lib.rs#L87) and the path of this connection. `finish_replay` follows in either case. The editor's capabilities stay in `InitializedServer` for the next comparison.

## Example and checks

The editor receives `["keyword", "type"]` as `semanticTokensProvider.legend.tokenTypes`. The replacement daemon for `/projects/app/isograph.config.json` replies with `["type", "keyword"]`. The editor gets this warning, and the replacement daemon gets `initialized` followed by the open documents.

```text
The Isograph daemon advertised different editor capabilities. Run `isograph restart --config /projects/app/isograph.config.json`, then restart the language server.
```

The test of `handle` checks that sequence. Changing only `serverInfo` produces no warning. The existing proxy tests supply a test config to `ProxyState::new` and a `capabilities` object in `initialized_by_daemon`. Neither demo controls the server capabilities.

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the connection worker](./pr-connect-in-background.md). A subagent that did not write the PR reviews it. The warning needs no owner review under [the landing rules](../../../AGENTS.md#landing).
