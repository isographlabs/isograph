# Syntax highlighting of iso literals

Changes 1 to 4 of this doc are implemented: the typed legend in #1198, the mapping fixes in #1199, declaration vs reference in #1200, and the schema layer in #1201. The owner does not want new token categories, so #1201 returns the standard token type `type` instead of a custom `to` modifier, and change 6 (editor contributions, #1202) was dropped. What remains is the refresh after a schema change (formerly change 5, which the owner has not approved) and written commas.

## Today

The language server's semantic tokens have two layers. The positional layer is the parser's `IsographSemanticToken`s, memoized per literal text. The schema layer is `selectable_kinds_in_literal(client, iso_literal_text)` in `crates/isograph_compiler/src/selectable_kinds.rs`, which gives each selectable name that resolves the `SelectableKind` of its selectable. `lsp_semantic_tokens_for_file` (`crates/isograph_lsp/src/file_semantic_tokens.rs`) reads both for every document, Markdown included. A selectable name whose selectable is declared with `to` has the token type `type`; every other name, including one that does not resolve, keeps its positional token.

## Refresh after a schema change

An editor requests semantic tokens for a document when that document changes. A change in file `B` that alters the kinds in file `A` leaves `A`'s tokens stale until `A` is edited or reopened. LSP's answer is `workspace/semanticTokens/refresh`, a request from the server that asks the editor to request tokens again for every open document.

Today only the proxy sends it, once, after it replays a reconnect (`finish_replay`, `crates/isograph_cli/src/lsp_proxy.rs:340-389`). The daemon sends no request to an editor, and it ignores every response (`crates/isograph_cli/src/state.rs:145-148`). The proxy forwards a request from the daemon to the editor (`lsp_proxy.rs:268-270`).

Held: when the diagnostics debounce fires, `handle` publishes diagnostics as today and, for each live session whose client sets `workspace.semanticTokens.refreshSupport`, returns one refresh effect. The debounce is armed by a change to a file (`arm_diagnostics_debounce`, `crates/isograph_cli/src/diagnostics.rs:33-42`, called from `crates/isograph_cli/src/state.rs:364` and `crates/isograph_cli/src/adapter.rs:214-242`), so an idle server sends nothing.

```rust
// from crates/isograph_cli/src/event.rs
pub struct LiveSession {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub capabilities: lsp_types::ClientCapabilities,
    pub published_diagnostics: crate::diagnostics::PublishedDiagnostics,
    pub outstanding: std::collections::BTreeSet<lsp_server::RequestId>,
    pub next_daemon_request: u64,
}
```

```rust
// from crates/isograph_cli/src/effect.rs
#[derive(Debug)]
pub enum IsographEffect {
    LogHelloWorld,
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    RefreshSemanticTokens(Box<RefreshSemanticTokensEffect>),
    AssignClientId(AssignClientIdEffect),
    Timer(TimerEffect<TimerPayload>),
    WriteArtifacts(Box<WriteArtifactsEffect>),
}

#[derive(Debug)]
pub struct RefreshSemanticTokensEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub request: lsp_server::Request,
}
```

The request id is `isograph/semantic-tokens-refresh/{next_daemon_request}`, and `handle` increments the field. The proxy's ids start with `isograph-lsp/refresh/`, so an editor's response reaches the proxy's `proxy_requests` check only for the proxy's own requests and goes to the daemon otherwise, where `handle` ignores it as today.

A refresh after the debounce is often redundant: the editor already re-requested the document it edited. The second request is a memo hit. The alternative is to store each session's last encoded tokens per open path, as `PublishedDiagnostics` does, and refresh only when one changed. That alternative still refreshes after nearly every edit, because an edit changes the encoded tokens of its own document, and it adds per-session state. Open question 1.

## Written commas

A written comma has no token, so it shows the template string color of the host language. The `Comma` variant is a formatter marker with no span (`crates/isograph_parser/src/chunk.rs:143-147`). Open question 2.

## Related: the docs site

The docs site highlights code blocks with Prism (`docs-website/docusaurus.config.ts:174-177`). A hand-written Prism grammar for iso was closed in #1195 because it is a second definition of iso highlighting. The option that keeps one definition is to highlight at build time with the real parser: a remark or rehype plugin runs `parse_iso_literal` (through a wasm or napi build of `isograph_parser`, or through the `isograph` binary) and writes one span per positional token, with a class named after the LSP type. The schema layer does not apply, because the examples on a docs page use entities that are not in a project. This is a separate doc if the owner wants it.

## Open questions

1. When the daemon sends `workspace/semanticTokens/refresh`. Held: once per diagnostics debounce to each client that supports it. Alternative: store each session's last encoded tokens per open path and refresh only when one differs.
2. Written commas. Held: a written comma records `Comma` with its span and maps to `operator`, like the other punctuation. That needs the formatter's spanless `Comma` marker to become a different variant or a different list, which is the open item on the spanless `Comma` in the backlog. Alternative: leave written commas in the host's string color.
