behavior-preserving refactor

## What

The `isograph lsp` proxy starts and connects to the daemon on a worker thread. During a restart, the proxy can read an edit while `isograph start` runs. The new daemon still receives the open documents before the edits that followed the disconnect.

## Why

A JavaScript config can take time to run. The thread that handles editor messages would otherwise wait for one project before it could serve any other project. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_lsp/src/lib.rs#L33-L34) initializes the server on standard input and output. In i2 the proxy keeps that connection to the editor while it replaces the connection to a daemon.

## The connection

In [lsp_stdio.rs](../../../crates/isograph_cli/src/lsp_stdio.rs), `run` reads the executable path once. `spawn_connect` returns the sender of an unbounded channel immediately. The worker takes the receiver and calls [connect](../../../crates/isograph_cli/src/lsp_client.rs#L157) with the executable and the optional config flag.

```rust
struct ProxyIo<'a> {
    args: &'a LspArgs,
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    daemon: Sender<Outgoing>,
}

fn spawn_connect(
    executable: PathBuf,
    config: Option<PathBuf>,
    events: Sender<ProxyEvent>,
) -> Sender<Outgoing>;

fn write_daemon(writer: TcpStream, outgoing: Receiver<Outgoing>) -> io::Result<()>;
```

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), `Connected` reports that the socket opened. The LSP handshake still follows.

```rust
#[derive(Debug)]
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Connected,
    DaemonMessage(Frame),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

pub(crate) enum ProxyEffect {
    WriteEditor(Outgoing),
    WriteDaemon(Outgoing),
    FinishDaemon(Vec<u8>),
    Reconnect,
    Report(ProxyError),
    Exit(ExitCode),
}

pub(crate) enum Outgoing {
    Forwarded(Vec<u8>),
    Composed(Message),
    Exit(ExitFrame),
}

pub(crate) struct ExitFrame {
    pub bytes: Vec<u8>,
    pub finished: Sender<()>,
}
```

- On success the worker sends `Connected` before it starts `spawn_daemon_reader`. The worker writes each `Outgoing` to `to_daemon` in channel order with `write`. The reader alone reports `DaemonClosed`, including after a failed write.
- On failure the worker sends `ReconnectFailed` with the error and the time of failure. The worker then drops the receiver. Each attempt has its own channel, so the next attempt receives only the messages that the proxy sends to it.
- At startup, `run` waits for the first result before it starts reading standard input. Only the worker can send an event at this point. On success `run` starts the editor reader and the event loop. On failure `run` keeps the existing `serve_without_daemon` path, which needs standard input itself. Even with empty input, a valid config starts a daemon and an invalid one gives the command a failing exit code.
- On `Reconnect`, `perform` replaces `io.daemon` with the sender from `spawn_connect` and returns immediately. `WriteDaemon` sends to that channel. A failed send needs no second report because the worker or the reader reports the failure. `handle` returns no effects for `Connected` during a reconnect. The existing retry limit, shutdown handling and `Connection::Replaying` queue stay in [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs).

## Exit

When the editor sends `exit` on an open connection after the answer to `initialize`, `from_editor` returns `FinishDaemon(frame.bytes)`. In `perform`, a one-shot channel connects this effect to the worker. The effect sends `Outgoing::Exit` with the bytes and the channel's sender. The worker runs `write_daemon` on the socket. It writes the earlier frames, writes and flushes the final bytes, signals `finished` and returns. The effect waits for the signal or a closed channel before returning `ControlFlow::Break(ExitCode::SUCCESS)`. A failed send or write drops the sender, so the effect still ends.

During connection or replay, before the editor has an initialization answer, or after losing the daemon, `exit` returns `Exit(ExitCode::SUCCESS)` immediately. Editor EOF also ends the proxy without waiting. Neither case waits for a worker that may still be running a config script.

## Example and checks

The editor has initialized the connection and opened version 1 of `Home.ts`. The daemon stops. `daemon_closed` returns `Reconnect` and a private `initialize` request. The worker receives that request on its channel. While the worker connects, the editor sends version 2 and a hover request. Both frames wait in `Connection::Replaying`. When the daemon answers `initialize`, `finish_replay` sends `initialized`, `didOpen` with version 1, `didChange` with version 2 and the hover request in that order.

A test of `handle` supplies those events in order and checks the outgoing frames. A test in `lsp_stdio.rs` runs `write_daemon` on one end of a loopback TCP connection and sends `initialized` and `exit` through the channel. The peer reads both frames in order and sees EOF after the completion signal. The [CLI tests](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs) exercise the worker with a real start, failure, empty input and restart. Neither demo changes because the editor protocol stays the same.

```sh
cargo test -p isograph_cli --lib lsp_
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the move of the two sets](./pr-server-connection.md). A subagent that did not write the PR reviews it. The owner approves the change to how the proxy starts and reconnects.
