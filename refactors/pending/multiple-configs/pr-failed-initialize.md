not behavior-preserving

## What

When a replacement daemon rejects `initialize`, the `isograph lsp` proxy shows the daemon's error and exits with a failure. The editor can then restart the language server.

## Why

[The daemon](../../../crates/isograph_cli/src/lsp_socket.rs#L300-L333) waits for another `initialize` after an error. [The proxy](../../../crates/isograph_cli/src/lsp_proxy.rs#L332-L335) treats any response with its private ID as a successful handshake. It sends `initialized`, reopens the documents and forwards requests to a server that still expects `initialize`. The ID alone also cannot distinguish a private request from a request that the editor sent on an open connection.

## The private response

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), `from_daemon` handles a response privately only when the connection is `Connection::Replaying` and the ID equals `proxy_initialize_id()`. On success it calls `finish_replay`. On error it passes `NoDaemon::Initialize(error.message)` to `give_up`. An editor's own `initialize` still gets its response and can be retried.

In [lsp_without_daemon.rs](../../../crates/isograph_cli/src/lsp_without_daemon.rs), `NoDaemon::Initialize` displays the message from the response and `exit_code` returns `ExitCode::FAILURE`.

```rust
pub(crate) enum NoDaemon {
    NotConnected(LspError),
    NotRunning(DaemonNotRunning),
    CrashedRepeatedly,
    Initialize(String),
}
```

A separate state for replay makes the private ID unambiguous. The state alone cannot prevent this bug because the server can reply with either success or failure while the state is the same. The proxy must inspect the response before replay.

## Example and regression test

A test of `handle` initializes the editor, disconnects the daemon and queues a hover during replay. The replacement daemon replies to the proxy's private request.

```json
{"jsonrpc":"2.0","id":"isograph-lsp/initialize","error":{"code":-32602,"message":"Invalid parameters"}}
```

The effects show `Invalid parameters` to the editor, report the error and exit with failure. The test fails before the fix because the proxy sends `initialized` and the hover to the daemon. A response with that ID on an open connection goes to the editor unchanged. Neither demo can make the daemon reject the editor's initialization parameters.

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the connection worker](./pr-connect-in-background.md). An independent subagent reviews the change. The fix is local to the proxy and needs no owner approval under [the landing rules](../../../AGENTS.md#landing).
