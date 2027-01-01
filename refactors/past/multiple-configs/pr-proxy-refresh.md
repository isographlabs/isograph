not behavior-preserving

## What

`isograph lsp` gives each request from a daemon to the editor a fresh ID. After a daemon restarts, a late reply to the old daemon cannot answer a request of the new one. Requests from the editor keep their IDs.

## Why

[Each session](https://github.com/isographlabs/isograph/blob/ba37823ef93d94bc7b04509ae839455661b3969e/crates/isograph_cli/src/adapter.rs#L57-L80) starts its requests for `workspace/semanticTokens/refresh` at `isograph/refresh/0`. The editor has one connection throughout a restart. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lsp/src/server.rs#L141-L170) has one server on that connection. In i2, allocating IDs for the lifetime of the editor connection makes reuse across daemon sessions impossible.

## Changes

In [lsp_proxy.rs](https://github.com/isographlabs/isograph/blob/ba37823ef93d94bc7b04509ae839455661b3969e/crates/isograph_cli/src/lsp_proxy.rs#L87-L103), the proxy owns the counter and each connection holds its unanswered requests to the editor.

```rust
pub(crate) struct ProxyState {
    config: ConfigPath,
    handshake: Handshake,
    documents: BTreeMap<lsp_types::Uri, lsp_types::TextDocumentItem>,
    server: ServerConnection,
    connection: Connection,
    recent_crashes: Vec<Instant>,
    shutdown: Option<RequestId>,
    next_proxy_request: u64,
}

#[derive(Default)]
struct ServerConnection {
    pending: BTreeSet<RequestId>,
    diagnosed: BTreeSet<lsp_types::Uri>,
    requests_to_editor: BTreeMap<RequestId, RequestId>,
}

fn next_proxy_request(state: &mut ProxyState) -> RequestId;
```

1. `next_proxy_request` returns `isograph/proxy/N` and increments the counter, which starts at zero. For a `Message::Request` from the daemon, `from_daemon` stores the original ID under the new ID and sends the request with the new ID through `Outgoing::Composed`.
2. Before queuing anything for replay, `from_editor` removes the response ID from `requests_to_editor`. If the entry exists, the proxy replaces only the top-level `id` in the original JSON body from [`Frame.bytes`](https://github.com/isographlabs/isograph/blob/ba37823ef93d94bc7b04509ae839455661b3969e/crates/isograph_cli/src/lsp_frame.rs#L42-L57) with the daemon's original ID. It computes `Content-Length` from the byte length of the new body and sends the complete frame through `Outgoing::Forwarded`. Every other JSON field keeps its value, including nested IDs. In `lsp-server` 0.7.8, both `Response.result` and `ResponseError.data` deserialize an explicit `null` as `None`, which the serializer omits.
3. `ServerConnection::discard_session` clears `requests_to_editor`. A response without an entry produces no effect.

## Tests and demo

The [refresh test](https://github.com/isographlabs/isograph/blob/ba37823ef93d94bc7b04509ae839455661b3969e/crates/isograph_cli/src/lsp_proxy.rs#L644-L702) sends a refresh with ID `isograph/refresh/0`, reconnects and sends another refresh with the same ID. The editor gets two different IDs. The reply to the first produces no effect. The reply to the second produces one write to the new daemon with ID `isograph/refresh/0` and result `null`.

The same test compares the outgoing JSON object with the incoming object after replacing its top-level ID. The cases cover `"result": null`, an error with `"data": null`, an error without `data` and a nested `id`. The declared length must equal the number of body bytes.

In [cli.rs](https://github.com/isographlabs/isograph/blob/ba37823ef93d94bc7b04509ae839455661b3969e/crates/ts_graphql_react_isograph_cli/tests/cli.rs#L1335-L1347), `answer_refresh` waits for the request by method and answers with the ID it received. The restart and crash tests keep using that helper. The demos have no code that handles LSP messages.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Depends on

This PR follows [the capability comparison](./pr-compare-capabilities.md).

## Approval

A subagent that did not write the PR reviews it. The owner approves the PR before it lands.
