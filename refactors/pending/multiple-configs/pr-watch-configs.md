not behavior-preserving

## What

`isograph lsp` changes the project of an open document when the editor reports a change to a config and a different config now applies. The editor keeps the unsaved text. A file whose last config disappears gets the answers of the server in the proxy process.

## Why

The [upstream CLI](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_cli/src/main.rs#L64-L78) picks one config at startup. Here the nearest config can change while a document stays open. A daemon watches its own config, but a new project can appear in a folder where no daemon runs.

## What the editor sends and receives

After the editor sends `initialized`, the proxy sends one `client/registerCapability` request if the editor set `capabilities.workspace.didChangeWatchedFiles.dynamicRegistration` to `true` in `initialize`. The proxy uses [`next_proxy_request`](../../past/multiple-configs/pr-proxy-refresh.md) for the ID. No server expects the reply, so the ID goes into no connection's map. The request has these parameters.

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

On `workspace/didChangeWatchedFiles`, the reader calls `config_for_document(uri, flag)` for each open URI and each reported config URI, with the same `--config` as on open. The reader posts the results as one event before it reads the next editor message. A hover sent immediately after the notification therefore goes to the new project. No server receives the notification.

For each reported config, `folders` maps the config file's parent folder to the config that now applies there. The reader canonicalizes the folder itself because the file may have disappeared. If the folder is gone, the reader uses its absolute path. A failed lookup or a lookup without a config gives `None` in this map. The editor can report a deletion even when every file of that project is closed.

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

pub(crate) struct ConfigPathsEvent {
    pub documents: BTreeMap<Uri, Result<Option<ConfigPath>, DiscoverError>>,
    pub folders: BTreeMap<AbsolutePath, Option<ConfigPath>>,
}

fn config_paths(state: &mut ProxyState, event: ConfigPathsEvent) -> Vec<ProxyEffect>;
```

- `config_paths` compares the result for each URI with `OpenDocument.config`. Two failed lookups keep the same fallback. A connected daemon whose canonical path stays the same reloads its own config.
- For each change, `config_paths` saves the current `TextDocumentItem` and calls `close_document` for the old server. After all closes, it checks the daemons whose own config folder is in `folders`. If the folder now selects a different config or none and no document still selects that daemon, the proxy calls [`disconnect`](../../past/multiple-configs/pr-route-documents.md#diagnostics). The proxy drops the old publications even for closed files, restores any diagnostics from the remaining projects and ignores late events from the old connection. A new nested config leaves the outer daemon connected.
- The proxy calls `open_document` with each saved item, its new result and a `Queued::Composed` notification for `didOpen`. These functions handle pending requests and diagnostics as on an editor close and open. After `shutdown` no document moves.
- Each server [arms its diagnostics timer on close and open](../../../crates/isograph_cli/src/adapter.rs#L326-L365). [When the timer fires](../../../crates/isograph_cli/src/state.rs#L322-L329), the server [requests fresh semantic tokens](../../../crates/isograph_cli/src/adapter.rs#L57-L80) if the editor supports the request. The proxy forwards these requests and generates no additional refresh.

The [event model](../../../docs-website/docs/design-docs/event-model.md#outer) describes the registration and the reader's new event. The [editor guide](../../../docs-website/docs/workflow.md#editors) says when the editor picks up config changes and when a file needs to be reopened.

## Example, tests and demo

In [cli.rs](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs), the editor supports registration and semantic token refresh, accepts the registration and opens an empty `model.iso` outside any project. An unsaved edit replaces the buffer with this declaration.

```iso
struct UserId(String)
```

The editor asks for the definition of `String` and gets `null`. The test writes `isograph.config.json` beside the file with `{"source_files":["model.iso"]}` and sends a creation notification followed immediately by the same definition request. The answer points into `__isograph/sources/built_ins.iso`. The test removes the config and sends a deletion notification. The same request returns `null` again. The test restores the config so that `Daemon::drop` can stop the daemon.

The test waits for each response by ID, answering any interleaved refresh requests by their own IDs. A refresh can come from either server. Tests of `handle` check that a client without dynamic registration gets no registration request and that a move sends no refresh from the proxy. With no document open in a nested project, deleting its config restores the outer project's cached diagnostic for a closed file. A late publication from the old connection has no effect. The demo configs stay in place.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [routing by document](../../past/multiple-configs/pr-route-documents.md). A subagent that did not write the PR reviews it. The owner approves it before it lands.
