not behavior-preserving

## What

The `isograph lsp` proxy warns the editor when a replacement daemon advertises different LSP capabilities. The proxy keeps the connection open and reopens the documents.

## Why

The editor interprets each semantic token index using the legend it received at startup. If the new daemon assigns the same index to another kind of token, the editor can show the wrong color. Restarting the daemon alone leaves the editor with the original legend.

## The config of the connection

[connect](https://github.com/isographlabs/isograph/blob/4ad81c137c53b6c6d17ccc3da852ea324cf3d2ce/crates/isograph_cli/src/lsp_client.rs#L158-L197) returns the canonical `ConfigPath` that it passed to `start --config`. The command client in `request` ignores this field. The worker in [lsp_stdio.rs](https://github.com/isographlabs/isograph/blob/4ad81c137c53b6c6d17ccc3da852ea324cf3d2ce/crates/isograph_cli/src/lsp_stdio.rs#L167-L198) sends the path with `Connected`. At startup `run` passes the path to `run_event_loop`, which creates `ProxyState` with it. On a reconnect `handle` replaces `state.config` when it receives `Connected`, before any message from that daemon.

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

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/4ad81c137c53b6c6d17ccc3da852ea324cf3d2ce/crates/isograph_cli/src/lsp_proxy.rs#L371-L392), the successful response to the editor's `initialize` supplies `result.capabilities`. `InitializedServer` holds that JSON value together with the editor's original parameters. `ProxyState::new` replaces `ProxyState::default`.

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

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteDaemon(Outgoing),
    Reconnect,
    CapabilitiesChanged(ConfigPath),
    Report(ProxyError),
    Exit(ExitCode),
}

fn capabilities_changed(executable: &str, config: &ConfigPath) -> Message;
```

`daemon_closed` uses the stored parameters to initialize the replacement daemon.

For a successful private response, `from_daemon` calls [`finish_replay`](https://github.com/isographlabs/isograph/blob/4ad81c137c53b6c6d17ccc3da852ea324cf3d2ce/crates/isograph_cli/src/lsp_proxy.rs#L494-L525), which compares the two `result.capabilities` values by JSON equality. A difference produces one `CapabilitiesChanged` effect with the path of this connection. In `lsp_stdio.rs`, `perform` reads [executable_name](https://github.com/isographlabs/isograph/blob/4ad81c137c53b6c6d17ccc3da852ea324cf3d2ce/crates/isograph_cli/src/lib.rs#L87), passes the name and path to `capabilities_changed` and writes the resulting `window/showMessage` notification at level `Warning` to the editor. The proxy replays the open documents and queued messages in either case. The capabilities that the editor received stay in `InitializedServer` for the next comparison.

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

This PR follows [the handling of a failed initialization](./pr-failed-initialize.md). A subagent that did not write the PR reviews it. The owner approves the PR before it lands.
