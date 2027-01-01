not behavior-preserving

## What

The editor can format a file with no Isograph config, both on request and on save. If the proxy cannot read the config path or start the daemon for that config, the editor gets no edits.

## Why

The [upstream CLI](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_cli/src/main.rs#L64-L76) loads a config before it starts the server. In i2 the [formatter](../../../crates/isograph_cli/src/adapter.rs#L506-L546) can format the unsaved contents of a file whose URI [resolves to a path relative to the server's working directory](../../../crates/isograph_cli/src/adapter.rs#L471-L492). An unreadable config or a failed start can mean the project uses a different version of Isograph. Formatting on save in that case could rewrite the project with the wrong formatter.

## Changes

Today [`route`](../../../crates/isograph_cli/src/lsp_proxy.rs#L557-L588) returns `null` for both `textDocument/formatting` and `textDocument/willSaveWaitUntil` whenever the in-process server handles the document. [`document_config`](../../../crates/isograph_cli/src/lsp_proxy.rs#L376-L382) returns `None` for a file without a config, a discovery error, a daemon that failed to start, or a URI that is not open.

This PR forwards both requests to the in-process server only when the [open document's stored config](../../../crates/isograph_cli/src/lsp_proxy.rs#L134-L137) is `Ok(None)`. The other fallback cases still return `null`. A connected daemon handles both requests for its project. No type or signature changes.

The editor opens `model.iso` outside a project with the following text and no final newline.

```iso
struct  UserId(String)
```

On save, the editor sends `textDocument/willSaveWaitUntil`. The proxy forwards the request to the server in the same process. The server reads the unsaved text and returns one edit that replaces the document with `"struct UserId(String)\n"`. The editor applies the edit and saves the file. The server writes nothing to disk.

This PR updates the [workflow guide](../../../docs-website/docs/workflow.md#editors), [VS Code settings](../../../vscode-extension/README.md#settings), [Zed config](../../../zed-extension/README.md#the-config) and [event model](../../../docs-website/docs/design-docs/event-model.md#editor-connections) to distinguish these two cases. The command `isograph format` still needs a config.

## Tests and demo

This PR extends the [configless-file test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L496) to send both formatting requests for the unsaved buffer above before applying either edit. The test checks the replacement text and keeps its semantic token and empty-directory assertions. The [failed-daemon test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L649) sends the same requests and checks that both answers are `null`. Neither demo has a file outside its config.

## Checks

```sh
cargo test -p isograph_cli --lib
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Depends on

[Routing by document](../../past/multiple-configs/pr-route-documents.md) distinguishes a missing config from a failed start.

## Approval

An independent subagent reviews the PR. The owner approves the PR before it lands.
