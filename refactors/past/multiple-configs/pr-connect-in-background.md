behavior-preserving refactor

## What

The `isograph lsp` proxy starts and connects to the daemon on a worker thread. During a restart, the proxy can read an edit while `isograph start` runs. The new daemon still receives the open documents before the edits that followed the disconnect.

## Why

A JavaScript config can take time to run. The thread that handles editor messages would otherwise wait for one project before it could serve any other project. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_lsp/src/lib.rs#L33-L34) initializes the server on standard input and output. In i2 the proxy keeps that connection to the editor while it replaces the connection to a daemon.

## The connection

In [lsp_stdio.rs](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_stdio.rs#L55), `run` reads the executable path once. `spawn_connect` returns the sender of an unbounded channel and the worker's thread handle immediately. The worker takes the receiver and calls [connect](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_client.rs#L157) with the executable and the optional config flag.

```rust
struct ProxyIo<'a> {
    args: &'a LspArgs,
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    daemon: DaemonWriter,
}

struct DaemonWriter {
    sender: Sender<Outgoing>,
    worker: thread::JoinHandle<()>,
}

impl ProxyIo<'_> {
    fn finish(self, state: &ProxyState, code: ExitCode) -> ExitCode;
}

fn spawn_connect(
    executable: PathBuf,
    config: Option<PathBuf>,
    events: Sender<ProxyEvent>,
) -> DaemonWriter;

fn write_daemon(writer: TcpStream, outgoing: Receiver<Outgoing>) -> io::Result<()>;
```

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_proxy.rs#L28-L34), `Connected` reports that the socket opened. The LSP handshake still follows.

```rust
#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Connected,
    DaemonMessage(Frame),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

impl ProxyState {
    pub(crate) fn is_connected(&self) -> bool;
}
```

- On success the worker sends `Connected` before it starts `spawn_daemon_reader`. It calls `write_daemon`, which writes each `Outgoing` to `to_daemon` in channel order with `write` until the channel closes or a write fails. The reader alone reports `DaemonClosed`, including after a failed write.
- On failure the worker sends `ReconnectFailed` with the error and the time of failure. The worker then drops the receiver. Each attempt has its own channel, so the next attempt receives only the messages that the proxy sends to it.
- At startup, `run` waits for the first result before it starts reading standard input. Only the worker can send an event at this point. On success `run` starts the editor reader and the event loop. On failure `run` keeps the existing `serve_without_daemon` path, which needs standard input itself. Even with empty input, a valid config starts a daemon and an invalid one gives the command a failing exit code.
- On `Reconnect`, `perform` replaces `io.daemon` with the writer from `spawn_connect` and returns immediately. `WriteDaemon` sends to `io.daemon.sender`. A failed send needs no second report because the worker or the reader reports the failure. `handle` returns no effects for `Connected` during a reconnect. The existing retry limit, shutdown handling and `Connection::Replaying` queue stay in [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_proxy.rs#L128).

## Exit

When the editor sends `exit` on an open connection, `from_editor` returns `WriteDaemon` followed by `Exit(ExitCode::SUCCESS)`. After iteration ends, `run_event_loop` passes the state and the exit code from `perform` to `io.finish`. That method drops the sender and joins the writer only if `state.is_connected()` holds, then returns the same code. The worker can then flush all queued frames, including `exit`, before the proxy ends. The reader runs on its own thread and the proxy never joins it.

`is_connected` requires `Connection::Open` and either `Handshake::Answered` or `Handshake::Initialized`. A worker can still be running a config script during a reconnect, even with `Connection::Open` if the editor has no initialization answer yet. The proxy exits without waiting for that worker.

## Example and checks

The editor has initialized the connection and opened version 2 of `Home.ts`. The daemon stops. `daemon_closed` returns `Reconnect` and a private `initialize` request. The worker receives that request on its channel. While the worker connects, the editor sends version 3 and a hover request. Both frames wait in `Connection::Replaying`. When the daemon answers `initialize`, `finish_replay` sends `initialized`, `didOpen` with version 2, `didChange` with version 3 and the hover request in that order.

The [replay test](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_proxy.rs#L667) checks the outgoing frames in order. The [writer test](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_stdio.rs#L295) runs `write_daemon` on one end of a loopback TCP connection, sends `initialized` and `exit` through the channel and calls `finish` with an initialized connection. The peer reads both frames in order and then EOF. The [CLI tests](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/ts_graphql_react_isograph_cli/tests/cli.rs#L475) exercise the worker with a real start, failure, empty input and restart. Neither demo changes because the editor protocol stays the same.

```sh
cargo test -p isograph_cli --lib lsp_
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the move of the two sets](./pr-server-connection.md). A subagent that did not write the PR reviews it. The owner approves the change to how the proxy starts and reconnects.
