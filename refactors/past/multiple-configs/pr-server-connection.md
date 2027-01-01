behavior-preserving refactor

## What

The proxy for `isograph lsp` keeps the requests that await a response and the files with diagnostics together for each connection. The editor still talks to one daemon.

## Why

A daemon that restarts can no longer answer its requests. When two projects share an editor window, the other daemon can still answer its own requests. The proxy must also clear only the diagnostics of the daemon that stopped.

## The change

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/2f111e270117990f83d6204ba4b1f899fdf7e089/crates/isograph_cli/src/lsp_proxy.rs#L85-L98), the two sets move into `ServerConnection`.

```rust
#[derive(Default)]
pub(crate) struct ProxyState {
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    server: ServerConnection,
    connection: Connection,
    recent_crashes: Vec<Instant>,
    shutdown: Option<RequestId>,
}

#[derive(Default)]
struct ServerConnection {
    pending: BTreeSet<RequestId>,
    diagnosed: BTreeSet<lsp_types::Uri>,
}

impl ServerConnection {
    fn discard_session(&mut self, shutdown: Option<&RequestId>) -> Vec<ProxyEffect>;
    fn clear_diagnostics(&mut self) -> impl Iterator<Item = ProxyEffect>;
}
```

`record` inserts the ID of each editor request except `initialize` into `server.pending`. `from_daemon` removes an ID on a response. A nonempty `publishDiagnostics` adds its URI to `server.diagnosed`, and an empty one removes the URI. `give_up` calls `clear_diagnostics`. Both `daemon_closed` and `without_daemon_after_shutdown` pass `state.shutdown.as_ref()` to `discard_session`, which answers a pending shutdown with success and every other pending request with `ContentModified`, then clears the diagnostics.

## Example and checks

An editor asks for hover with ID 7. The daemon publishes an error in `Home.ts` and stops before replying. The editor receives `ContentModified` for 7 and an empty list for `Home.ts`. A second disconnect sends neither again.

The tests in [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/2f111e270117990f83d6204ba4b1f899fdf7e089/crates/isograph_cli/src/lsp_proxy.rs#L482) cover shutdown, diagnostics and reopening files. Neither demo changes because the editor receives the same messages.

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR starts on `i2`. A subagent that did not write the PR reviews the move.
