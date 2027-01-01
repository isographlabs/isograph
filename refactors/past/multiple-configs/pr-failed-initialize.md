not behavior-preserving

## What

When a replacement daemon rejects `initialize`, the `isograph lsp` proxy shows the daemon's error and exits with a failure. The editor can then restart the language server.

## Why

[The daemon](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_socket.rs#L302-L337) waits for another `initialize` after an error. Before this change, [the proxy](https://github.com/isographlabs/isograph/blob/8a6e0f8e74b23804c3b2894d3ad6a5a4c2ced311/crates/isograph_cli/src/lsp_proxy.rs#L349-L352) treated any response with its private ID as a successful handshake. It sent `initialized`, reopened the documents and forwarded requests to a server that still expected `initialize`. The ID alone also cannot distinguish a private request from a request that the editor sent on an open connection.

## The private response

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/858d5c64fbaec15bcaa99bd0c84abf657937b21e/crates/isograph_cli/src/lsp_proxy.rs#L349-L360), `from_daemon` handles a response privately only when the connection is `Connection::Replaying` and the ID equals `proxy_initialize_id()`. On success it calls `finish_replay`. On error it passes `NoDaemon::Initialize(error.message)` to `give_up`. An editor's own `initialize` still gets its response and can be retried.

In [lsp_without_daemon.rs](https://github.com/isographlabs/isograph/blob/858d5c64fbaec15bcaa99bd0c84abf657937b21e/crates/isograph_cli/src/lsp_without_daemon.rs#L13-L35), `NoDaemon::Initialize` displays the message from the response and `exit_code` returns `ExitCode::FAILURE`.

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

The effects show `Invalid parameters` to the editor, report the error and exit with failure. Before the fix, the proxy consumed the editor’s own initialization response when the editor used the private ID. When the replacement daemon rejected the private request during replay, the proxy sent `initialized` and the queued hover to the daemon. A response with that ID on an open connection goes to the editor unchanged. Neither demo can make the daemon reject the editor's initialization parameters.

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the connection worker](./pr-connect-in-background.md). An independent subagent reviews the change. The owner approves the PR before it lands.
