not behavior-preserving

## What

`isograph lsp` changes the project of an open document when the editor reports a change to a config and a different config now applies. The editor keeps the unsaved text. A file whose last config disappears gets the answers of the server in the proxy process.

## Why

The [upstream CLI](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_cli/src/main.rs#L64-L78) picks one config at startup. Here the nearest config can change while a document stays open. A daemon watches its own config, but a new project can appear in a folder where no daemon runs.

## What the editor sends and receives

After the editor sends `initialized`, the proxy sends one `client/registerCapability` request if the editor set `capabilities.workspace.didChangeWatchedFiles.dynamicRegistration` to `true` in `initialize`. The request has these parameters.

```json
{
  "registrations": [{
    "id": "isograph/configs",
    "method": "workspace/didChangeWatchedFiles",
    "registerOptions": {
      "watchers": [
        { "globPattern": "**/isograph.config.json" },
        { "globPattern": "**/isograph.config.js" },
        { "globPattern": "**/isograph.config.ts" }
      ]
    }
  }]
}
```

The patterns come from [`CONFIG_FILE_NAMES`](../../../crates/isograph_cli/src/discover.rs#L26-L30). [The default watch kinds](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#workspace_didChangeWatchedFiles) include creation, change and deletion. If the editor cannot register a watch, rejects the request or does not report a change, opening the document again runs discovery. The editor may omit a config above the workspace or a custom filename passed to `--config`.

## From a notification to the new project

In [lsp_stdio.rs](../../../crates/isograph_cli/src/lsp_stdio.rs) the editor reader keeps the URIs from `didOpen` until `didClose`. Only the proxy state holds the text and version.

```rust
fn read_stream(
    reader: impl BufRead,
    event: impl FnMut(StreamEvent) -> ProxyEvent,
    events: &Sender<ProxyEvent>,
);

fn editor_event(
    event: StreamEvent,
    flag: Option<&Path>,
    open: &mut BTreeSet<Uri>,
) -> ProxyEvent;
```

On `workspace/didChangeWatchedFiles`, the reader calls `config_for_document(uri, flag)` once for each open URI, with the same `--config` as on open. The reader posts the results as one event before it reads the next editor message. A hover sent immediately after the notification therefore goes to the new project. No server receives the notification.

In [lsp_proxy.rs](../../../crates/isograph_cli/src/lsp_proxy.rs), `handle` passes the event to `config_paths`.

```rust
pub(crate) enum ProxyEvent {
    Editor(StreamEvent),
    Open(OpenEvent),
    ConfigPaths(ConfigPathsEvent),
    InProcess(StreamEvent),
    DaemonMessage(DaemonMessageEvent),
    DaemonClosed(DaemonClosedEvent),
    ReconnectFailed(ReconnectFailedEvent),
}

pub(crate) struct ConfigPathsEvent(
    pub BTreeMap<Uri, Result<Option<ConfigPath>, DiscoverError>>,
);

fn config_paths(state: &mut ProxyState, event: ConfigPathsEvent) -> Vec<ProxyEffect>;
```

- `config_paths` compares the result for each URI with `OpenDocument.config`. Two failed lookups keep the same fallback. A connected daemon whose canonical path stays the same reloads its own config.
- For each change, `config_paths` saves the current `TextDocumentItem`, calls `close_document` for the old server and calls `open_document` with the saved item and the new result. These functions handle pending requests and diagnostics as on an editor close and open. After `shutdown` no document moves.
- After the moves, the proxy requests [`workspace/semanticTokens/refresh`](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#semanticTokens_refreshRequest) once for the batch if any document moved and the editor set `capabilities.workspace.semanticTokens.refreshSupport` to `true`. A new daemon receives the resulting token requests after the open. The proxy uses [`next_proxy_request`](./pr-proxy-refresh.md) for registration and refresh. No server expects either reply, so neither ID goes into a connection's map.

The [event model](../../../docs-website/docs/design-docs/event-model.md#outer) describes the reader's new event and when the proxy sends each request. The [editor guide](../../../docs-website/docs/workflow.md#editors) says when the editor picks up config changes and when a file needs to be reopened.

## Example, tests and demo

In [cli.rs](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs), the editor advertises both capabilities, accepts the registration and opens an empty `model.iso` outside any project. An unsaved edit replaces the buffer with this declaration.

```iso
struct UserId(String)
```

The editor asks for the definition of `String` and gets `null`. The test writes `isograph.config.json` beside the file with `{"source_files":["model.iso"]}` and sends a creation notification. The editor answers the refresh request and asks for the same definition. The answer points into `__isograph/sources/built_ins.iso`. The test removes the config and sends a deletion notification. After the refresh the same request returns `null` again. The test restores the config so that `Daemon::drop` can stop the daemon.

Tests of `handle` cover the two capability checks independently and a batch that changes no project. The demo configs stay in place. The CLI test exercises the changes that need a new or deleted config.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [routing by document](./pr-route-documents.md). A subagent that did not write the PR reviews it. The owner approves it before it lands.
