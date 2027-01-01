# Several configs in one editor window

`isograph lsp` sends each open document to the daemon of its nearest config. A server in the proxy process answers for documents without a config.

With the repository root open in one window, Go to Definition on `name` has two different destinations.

- In [Card.tsx](../../demos/presidents/src/application/components/Card.tsx#L19), the daemon for [the presidents config](../../demos/presidents/isograph.config.json) resolves `President.name` to [the member of the struct](../../demos/presidents/src/data-layer/entities.iso#L131).
- In [PetCard.tsx](../../demos/pets/src/PetCard.tsx#L7), the daemon for [the pets config](../../demos/pets/isograph.config.json) resolves `Pet.name` to [the field in the GraphQL schema](../../demos/pets/schema.graphql#L90).

## Which project answers

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/crates/isograph_cli/src/main.rs#L64-L79) loads one config when the language server starts. The two demos need different plugins, so in i2 the proxy chooses a project when the editor opens a file. The [routing PR](../past/multiple-configs/pr-route-documents.md) gives the types and the events.

The search starts in the file’s folder and proceeds up to the root. Within each folder the proxy tries `isograph.config.json`, `isograph.config.js` and `isograph.config.ts` in that order. The first match decides which project answers hover, completion, definition, references and rename. The `source_files` patterns decide what each daemon compiles. An outer project can compile a file in an inner project even when the inner project excludes the file.

Automatic lookup skips non-file URIs and files inside `node_modules`, where starting a daemon could write generated files into a dependency. Other CLI commands that need a config use `--config` or search upward from the working directory.

`isograph lsp --config` selects one config for the whole window. Both Zed and VS Code pass this flag for `pathToConfig`. In VS Code, `isograph.rootDirectory` sets the starting directory for finding the binary and resolving a relative `pathToConfig`.

## What the editor receives

The [server in the proxy process](../../crates/isograph_cli/src/daemon.rs#L186-L220) answers `initialize` and `shutdown`. It has no source files, starts no watcher and writes nothing. When a file has no config, the server provides syntax highlighting, folding, document highlights and formatting, including formatting on save. Markdown also gets syntax errors in [iso blocks](../../docs-website/docs/match.md#L7). Hover and completion use built-ins, directives and declarations in the same literal. Definition, references and rename return no result.

The [in-process server](../../crates/isograph_cli/src/adapter.rs#L368-L379) stores each open buffer by its path relative to the working directory. A non-file URI has no file path. On Windows, a file on [another drive](../../crates/common_lang_types/src/paths.rs#L56-L69) has no relative path. The proxy can send either document to the in-process server, but that server cannot provide highlighting or formatting for it.

When the first file of a project opens, the proxy connects to the daemon for the canonical config path or starts one if none is running. While a daemon starts, messages for that project wait in order and other projects continue to answer. If the daemon reports different capabilities from the ones the editor received at initialization, the proxy shows the restart command for that config.

When a daemon disconnects, the proxy returns `ContentModified` for each editor request that the daemon left unanswered and clears that daemon’s diagnostics. If the project has open documents, the proxy reconnects and sends their latest text. Otherwise the proxy waits until a file of that project opens. Closing the editor leaves the daemons running until [idle shutdown](../../docs-website/docs/design-docs/event-model.md#outer).

If the proxy cannot start a daemon, the editor shows the error once for that project. The server in the proxy process answers for the affected files, with formatting disabled because the project may require another version of Isograph.

## When a config changes

The proxy asks editors that support dynamic registration to watch the three config filenames. When the editor reports a change, the proxy repeats the search for open files. If a file changes projects, the proxy closes the document in the old server and opens its unsaved text in the new server. The new server asks the editor to refresh the colors if the editor supports that request. Only the current server can change the diagnostics of an open document.

A running daemon reloads its own config. A change to a config whose daemon failed to start lets the proxy retry. For changes outside the folders the editor watches, reopening the file repeats the search and restarting the language server retries failed starts.

## Landed PRs

The first six PRs landed in order.

1. [Each connection keeps its own pending requests and diagnostics.](../past/multiple-configs/pr-server-connection.md) [PR #2532](https://github.com/isographlabs/isograph/pull/2532)
2. [A worker thread starts and connects to the daemon.](../past/multiple-configs/pr-connect-in-background.md) [PR #2533](https://github.com/isographlabs/isograph/pull/2533)
3. [The proxy reports a failed initialization before it sends any queued requests.](../past/multiple-configs/pr-failed-initialize.md) [PR #2534](https://github.com/isographlabs/isograph/pull/2534)
4. [The proxy warns when a replacement daemon advertises different capabilities.](../past/multiple-configs/pr-compare-capabilities.md) [PR #2535](https://github.com/isographlabs/isograph/pull/2535)
5. [The proxy gives each daemon request to the editor a unique ID.](../past/multiple-configs/pr-proxy-refresh.md) [PR #2536](https://github.com/isographlabs/isograph/pull/2536)
6. [The proxy routes each document to its project.](../past/multiple-configs/pr-route-documents.md) The editor shows [both projects’ diagnostics](../past/multiple-configs/pr-route-documents.md#diagnostics) for a shared closed file outside both projects. [PR #2537](https://github.com/isographlabs/isograph/pull/2537)

## Pending PRs

- [The editor formats files without a config.](./multiple-configs/pr-format-without-config.md)
- [The workspace settings and editor guides cover both demos.](./multiple-configs/pr-editor-settings.md) The [decision about the local compiler for Pets](./multiple-configs/pr-editor-settings.md#decision-needed-before-the-build) is open.
- [The proxy moves open documents when a config appears or disappears.](./multiple-configs/pr-watch-configs.md)
- [The proxy can retry a failed start when the user repairs the config.](./multiple-configs/pr-retry-config.md) This PR depends on [the config watch](./multiple-configs/pr-watch-configs.md).

The `cargo` commands in the PR files use [the Cargo wrapper](../../AGENTS.md#the-computer).
