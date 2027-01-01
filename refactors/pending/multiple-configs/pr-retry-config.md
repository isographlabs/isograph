not behavior-preserving

## What

If a project failed to start, `isograph lsp` tries again when the editor reports a change to that config. The open files of that project get their definitions, diagnostics and formatting back on success.

## Why

Correcting the contents of `isograph.config.json` leaves its path unchanged. [Discovery on a config change](./pr-watch-configs.md) alone would leave the documents in the server without a project. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_cli/src/main.rs#L64-L78) loads its config before it starts the language server. In i2 the proxy stays up after a failed start and can make another attempt.

## Changes

The [stdio reader](../../../crates/isograph_cli/src/lsp_stdio.rs#L112-L130) currently runs discovery on open. The [watch PR](./pr-watch-configs.md#from-a-notification-to-the-new-project) adds `ConfigPathsEvent` with per-document results and per-folder configs. This PR adds the canonical paths of the configs in `DidChangeWatchedFilesParams.changes`. Each file URI goes through [`file_path`](../../../crates/isograph_cli/src/adapter.rs#L471-L479) and [`config_path`](../../../crates/isograph_cli/src/discover.rs#L117-L134). A path that no longer resolves contributes no entry to `changed`. The lookup for each document still reports the removal.

Today [`Connection`](../../../crates/isograph_cli/src/lsp_proxy.rs#L145-L149) has three states. [`give_up`](../../../crates/isograph_cli/src/lsp_proxy.rs#L847-L861) leaves a failed project in `NotStarted`, and [`open_document`](../../../crates/isograph_cli/src/lsp_proxy.rs#L304-L339) starts a connection only for a config without a daemon entry. This PR adds `ConfigChangedWhileConnecting` to record whether the editor reported a config change during the current attempt.

```rust
pub(crate) struct ConfigPathsEvent {
    pub documents: BTreeMap<Uri, Result<Option<ConfigPath>, DiscoverError>>,
    pub folders: BTreeMap<AbsolutePath, Option<ConfigPath>>,
    pub changed: BTreeSet<ConfigPath>,
}

enum Connection {
    Connecting(Vec<Queued>),
    ConfigChangedWhileConnecting(Vec<Queued>),
    Connected(ServerConnection),
    NotStarted,
}

fn config_paths(state: &mut ProxyState, event: ConfigPathsEvent) -> Vec<ProxyEffect>;
```

`config_paths` handles the batch in this order.

1. For each path in `changed`, the proxy changes `Connecting` to `ConfigChangedWhileConnecting` with the same queue. It collects the paths whose connection is `NotStarted`.
2. The proxy includes every document of those failed projects in the [batch of moves](./pr-watch-configs.md#from-a-notification-to-the-new-project), even if its path stayed the same. After the closes and before the opens, the proxy removes the failed entries. The first open for a repaired config starts [one connection](../../../crates/isograph_cli/src/lsp_proxy.rs#L342-L374). Other opens for the same path join its queue.

`ConfigChangedWhileConnecting` handles messages and a successful initialization like `Connecting`. An attempt can fail during [private initialization](../../../crates/isograph_cli/src/lsp_proxy.rs#L600-L618) or [connection setup](../../../crates/isograph_cli/src/lsp_proxy.rs#L760-L796) or when [the worker closes](../../../crates/isograph_cli/src/lsp_proxy.rs#L722-L758) before initialization completes. When a document of that project remains open, the proxy tries once with the new config before reporting failure. It [reconnects](../../../crates/isograph_cli/src/lsp_proxy.rs#L838-L845) with the existing queue, a fresh `ConnectionId` and `Connecting`. The worker runs `isograph start` again. Multiple changes during one attempt lead to one retry. The [routing rules](../../past/multiple-configs/pr-route-documents.md#routing) apply to subsequent failures and to shutdown.

This PR updates the [event model](../../../docs-website/docs/design-docs/event-model.md#editor-connections) and the [editor guide](../../../docs-website/docs/workflow.md#editors) to describe how the proxy resumes after a repair.

## Example, tests and demo

The [failed-daemon stdio test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L649) already checks the warning and fallback for an invalid config. A new test opens `model.iso` with this declaration.

```iso
struct UserId(String)
```

The config contains `{}`. The editor accepts the watch registration, opens the file, receives the error about the missing `source_files` and gets `null` for the definition of `String`. The test writes `{"source_files":["model.iso"]}` to the same config. The editor sends `workspace/didChangeWatchedFiles` with the config URI and `type: 2`, then asks again without reopening the file. The definition points into `__isograph/sources/built_ins.iso`. The test answers interleaved refresh requests as in [the watch test](./pr-watch-configs.md#example-tests-and-demo).

The proxy already tests [fallback after failed initialization](../../../crates/isograph_cli/src/lsp_proxy_tests.rs#L362) and [queue retention on reconnect](../../../crates/isograph_cli/src/lsp_proxy_tests.rs#L415). A new test of `handle` with two files under one failed config checks that a change to another config starts no connection and a change to their own config starts one. A second test reports the repair twice before the original start fails, then checks that one new worker receives the queued open and definition request in order. The demo configs stay valid.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the editor watch](./pr-watch-configs.md). A subagent that did not write the PR reviews the change. The owner approves the PR before it lands.
