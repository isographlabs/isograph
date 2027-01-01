not behavior-preserving

## What

`isograph lsp` changes the project of an open document when the editor reports a change to a config and a different config now applies. The editor keeps the unsaved text. A file whose last config disappears gets the answers of the server in the proxy process.

## Why

The [upstream CLI](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_cli/src/main.rs#L64-L78) picks one config at startup. Here the nearest config can change while a document stays open. A daemon watches its own config, but a new project can appear in a folder where no daemon runs. The [stdio reader](../../../crates/isograph_cli/src/lsp_stdio.rs#L112-L130) currently calls discovery only on `didOpen`, so a change in which config applies takes effect when the editor reopens the document.

## What the editor sends and receives

After [the editor sends `initialized`](../../../crates/isograph_cli/src/lsp_proxy.rs#L454-L461), the proxy sends one `client/registerCapability` request if the editor set `capabilities.workspace.didChangeWatchedFiles.dynamicRegistration` to `true` in `initialize`. The proxy uses [`next_proxy_request`](../../../crates/isograph_cli/src/lsp_proxy.rs#L262-L266) for the ID. No server expects the reply, so the ID goes into no connection's map. The request has these parameters.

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

The patterns come from [`CONFIG_FILE_NAMES`](../../../crates/isograph_cli/src/discover.rs#L27-L31). [The default watch kinds](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#workspace_didChangeWatchedFiles) include creation, change and deletion. If the editor cannot register a watch, rejects the request or does not report a change, opening the document again runs discovery. The editor may omit a config above the workspace or a custom filename passed to `--config`.

## From a notification to the new project

The [editor reader](../../../crates/isograph_cli/src/lsp_stdio.rs#L91-L99) will keep the URIs from `didOpen` until `didClose`. Only the [proxy state](../../../crates/isograph_cli/src/lsp_proxy.rs#L124-L137) holds the text and version. The [stream callback](../../../crates/isograph_cli/src/lsp_stdio.rs#L209-L222) becomes mutable so it can update the URI set. It still returns `false` when the event receiver has closed.

```rust
fn read_stream(
    mut reader: impl BufRead,
    mut send: impl FnMut(StreamEvent) -> bool,
);

fn editor_event(
    event: StreamEvent,
    flag: Option<&Path>,
    open: &mut BTreeSet<Uri>,
) -> ProxyEvent;
```

On `workspace/didChangeWatchedFiles`, the reader calls [`config_for_document(uri, flag)`](../../../crates/isograph_cli/src/discover.rs#L137-L158) for each open URI and each reported config URI, with the same `--config` as on open. The reader posts the results as one event before it reads the next editor message. A hover sent immediately after the notification therefore goes to the new project. No server receives the notification.

For each reported config, `folders` maps the config file's parent folder to the config that now applies there. The reader canonicalizes the folder itself because the file may have disappeared. If the folder is gone, the reader uses its absolute path. A failed lookup or a lookup without a config gives `None` in this map. The editor can report a deletion even when every file of that project is closed.

This PR adds `ProxyEvent::ConfigPaths` to the [existing events](../../../crates/isograph_cli/src/lsp_proxy.rs#L44-L52) and a `config_paths` handler to [`handle`](../../../crates/isograph_cli/src/lsp_proxy.rs#L220-L249).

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
- For each change, `config_paths` saves the current `TextDocumentItem` and calls [`close_document(state, uri, None)`](../../../crates/isograph_cli/src/lsp_proxy.rs#L384-L431) for the old server. After all closes, it checks the daemons whose own config folder is in `folders`. If the folder now selects a different config or none and no document still selects that daemon, the proxy calls [`disconnect`](../../../crates/isograph_cli/src/lsp_proxy.rs#L825-L836). The proxy drops the old publications even for closed files, restores any diagnostics from the remaining projects and ignores late events from the old connection. A new nested config leaves the outer daemon connected.
- The proxy calls [`open_document`](../../../crates/isograph_cli/src/lsp_proxy.rs#L304-L339) with each saved item, its new result and `Queued::Composed(open_message(&item))`. [`open_message`](../../../crates/isograph_cli/src/lsp_proxy.rs#L296-L302) includes the unsaved text and version. These functions handle pending requests and diagnostics as on an editor close and open. After `shutdown` no document moves.
- Each server [arms its diagnostics timer on close and open](../../../crates/isograph_cli/src/adapter.rs#L326-L365). [When the timer fires](../../../crates/isograph_cli/src/state.rs#L322-L329), the server [requests fresh semantic tokens](../../../crates/isograph_cli/src/adapter.rs#L57-L80) if the editor supports the request. The proxy forwards these requests and generates no additional refresh.

This PR updates the [event model](../../../docs-website/docs/design-docs/event-model.md#editor-connections) to describe the registration and the reader's new event. It updates the [editor guide](../../../docs-website/docs/workflow.md#editors) to explain when the editor picks up config changes and when a file needs to be reopened.

## Example, tests and demo

The [existing two-project stdio test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L539) opens files after [an initialize request with empty capabilities](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L159). The new test advertises watched-file registration and semantic token refresh, accepts the registration and opens an empty `model.iso` outside any project. An unsaved edit replaces the buffer with this declaration.

```iso
struct UserId(String)
```

The editor asks for the definition of `String` and gets `null`. The test writes `isograph.config.json` beside the file with `{"source_files":["model.iso"]}` and sends a creation notification followed immediately by the same definition request. The answer points into `__isograph/sources/built_ins.iso`. The test removes the config and sends a deletion notification. The same request returns `null` again. The test restores the config so that [`Daemon::drop`](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L113) can stop the daemon.

The existing [`read_response`](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L1150) skips server requests. The new test waits for the expected response ID and answers interleaved refresh requests from either server by their own IDs. New tests that drive [`handle`](../../../crates/isograph_cli/src/lsp_proxy.rs#L220-L249) check that a client without dynamic registration gets no registration request and that a move sends no refresh from the proxy. A new case for [closed-file diagnostics](../../../crates/isograph_cli/src/lsp_proxy_diagnostics_tests.rs#L34) deletes a nested config when its project has no open document. The editor regains the outer project's cached diagnostic, and a late publication from the old connection has no effect. The demo configs stay in place.

## Checks

```sh
cargo test -p isograph_cli --lib lsp_proxy
cargo test -p ts_graphql_react_isograph_cli --test cli
```

## Dependencies and review

This PR follows [routing by document](../../past/multiple-configs/pr-route-documents.md). A subagent that did not write the PR reviews it. The owner approves it before it lands.
