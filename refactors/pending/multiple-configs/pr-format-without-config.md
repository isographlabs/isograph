not behavior-preserving

## What

The editor can format a file with no Isograph config, both on request and on save. If the proxy cannot read the config path or start the daemon for that config, the editor gets no edits.

## Why

The [upstream CLI](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_cli/src/main.rs#L64-L76) loads a config before it starts the server. In i2 the [formatter](../../../crates/isograph_cli/src/adapter.rs#L503-L550) needs only the open document. An unreadable config or a failed start can mean the project uses a different version of Isograph. Formatting on save in that case could rewrite the project with the wrong formatter.

## Changes

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), the proxy already knows which server answers for the open document. For the server in the proxy process, the rule for `textDocument/formatting` and `textDocument/willSaveWaitUntil` is the same. The proxy forwards the request when the document has `Ok(None)` for its config. In every other case on that server the proxy returns `null`. The daemon still handles both requests for a project that started. No type or signature changes.

The editor opens `model.iso` outside a project with the following text and no final newline.

```iso
struct  UserId(String)
```

On save, the editor sends `textDocument/willSaveWaitUntil`. The proxy forwards the request to the server in the same process. The server reads the unsaved text and returns one edit that replaces the document with `"struct UserId(String)\n"`. The editor applies the edit and saves the file. The server writes nothing to disk.

The [workflow guide](../../../docs-website/docs/workflow.md#editors), [VS Code settings](../../../vscode-extension/README.md#settings), [Zed config](../../../zed-extension/README.md#the-config) and [event model](../../../docs-website/docs/design-docs/event-model.md#outer) distinguish these two cases. The command `isograph format` still needs a config.

## Tests and demo

In [cli.rs](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs), the test for a document without a config sends both requests for the buffer above before applying either edit and checks the replacement text. The test for a daemon that cannot start sends the same requests and checks that both answers are `null`. Neither demo has a file outside its config.

## Checks

```sh
cargo test -p isograph_cli --lib
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Depends on

[Routing by document](./pr-route-documents.md) distinguishes a missing config from a failed start.

## Approval

An independent subagent reviews the PR. The change is small and outside the core libraries, so it needs no owner approval to land.
