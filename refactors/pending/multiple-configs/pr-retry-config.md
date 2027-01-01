not behavior-preserving

## What

If a project failed to start, `isograph lsp` tries again when the editor reports a change to that config. The open files of that project get their definitions, diagnostics and formatting back on success.

## Why

Correcting the contents of `isograph.config.json` leaves its path unchanged. [Discovery on a config change](./pr-watch-configs.md) alone would leave the documents in the server without a project. [Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_cli/src/main.rs#L64-L78) loads its config before it starts the language server. In i2 the proxy stays up after a failed start and can make another attempt.

## Changes

In [lsp_stdio.rs](../../../crates/isograph_cli/src/lsp_stdio.rs), `editor_event` includes the canonical paths of the configs in `DidChangeWatchedFilesParams.changes`. Each file URI goes through [`file_path`](../../../crates/isograph_cli/src/adapter.rs) and [`config_path`](../../../crates/isograph_cli/src/discover.rs#L116). A path that no longer resolves contributes no entry to `changed`. The lookup for each document still reports the removal.

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), the event also carries the set of paths the editor reported. The connection records whether the editor reported a change to the config during this attempt.

```rust
pub(crate) struct ConfigPathsEvent {
    pub documents: BTreeMap<Uri, Result<Option<ConfigPath>, DiscoverError>>,
    pub folders: BTreeMap<AbsolutePath, Option<ConfigPath>>,
    pub changed: BTreeSet<ConfigPath>,
}

enum Connection {
    Connecting(Vec<Message>),
    ConfigChangedWhileConnecting(Vec<Message>),
    Connected(ServerConnection),
    NotStarted,
}

fn config_paths(state: &mut ProxyState, event: ConfigPathsEvent) -> Vec<ProxyEffect>;
```

`config_paths` handles the batch in this order.

1. For each path in `changed`, the proxy changes `Connecting` to `ConfigChangedWhileConnecting` with the same queue. It collects the paths whose connection is `NotStarted`.
2. The proxy includes every document of those failed projects in the [batch of moves](./pr-watch-configs.md#from-a-notification-to-the-new-project), even if its path stayed the same. After the closes and before the opens, the proxy removes the failed entries. The first open for a repaired config starts one connection. Other opens for the same path join its queue.

`ConfigChangedWhileConnecting` handles messages and a successful initialization like `Connecting`. If the attempt fails before initialization completes and a document of that project remains open, the proxy tries once with the new config before reporting failure. It disconnects the old worker, keeps the queue and starts a new worker with a fresh `ConnectionId` and `Connecting`. The worker runs `isograph start` again. Multiple changes during one attempt lead to one retry. The [routing rules](./pr-route-documents.md#routing) apply to subsequent failures and to shutdown.

The [event model](../../../docs-website/docs/design-docs/event-model.md#outer) and the [editor guide](../../../docs-website/docs/workflow.md#editors) describe how the proxy resumes after a repair.

## Example, tests and demo

In [cli.rs](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs), `model.iso` contains this declaration.

```iso
struct UserId(String)
```

The config contains `{}`. The editor accepts the watch registration, opens the file, receives the error about the missing `source_files` and gets `null` for the definition of `String`. The test writes `{"source_files":["model.iso"]}` to the same config. The editor sends `workspace/didChangeWatchedFiles` with the config URI and `type: 2`, then asks again without reopening the file. The definition points into `__isograph/sources/built_ins.iso`. The test answers interleaved refresh requests as in [the watch test](./pr-watch-configs.md#example-tests-and-demo).

A test of `handle` with two files under one failed config checks that a change to another config starts no connection and a change to their own config starts one. A second test reports the repair twice before the original start fails, then checks that one new worker receives the queued open and definition request in order. The demo configs stay valid.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [the editor watch](./pr-watch-configs.md). A subagent that did not write the PR reviews the change. The change is small and outside the core libraries, so it needs no owner approval to land.
