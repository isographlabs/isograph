not behavior-preserving

## What

VS Code starts `isograph-test-plugin lsp` in the repository root. The settings and the guides for VS Code and Zed explain how to open both demos in one window and how to use one config for the whole window.

## Why

The [upstream extension](https://github.com/isographlabs/isograph/blob/262ee53df47bc62db93dcb785ac6747ddc5eb284/vscode-extension/src/languageClient.ts#L23-L39) starts one server in the chosen directory. In i2, [the binary](../../../crates/isograph_test_plugin_cli/src/main.rs#L15) contains both plugins and the proxy finds the project for each open file. The working directory can stay at the repository root.

## Decision needed before the build

Should both demos use `isograph-test-plugin` locally? This PR waits for the owner's decision.

[The watch job](../../../scripts/watch-build.sh#L18-L29) starts the presidents daemon with `isograph-test-plugin` and the pets daemon with `isograph`. [The pets demo](../../../demos/pets/package.json#L8) also runs `isograph` for `pnpm iso`. When the proxy [runs its own binary with `start`](../../../crates/isograph_cli/src/lsp_client.rs#L157-L178) for the pets config, [the build check](../../../crates/isograph_cli/src/same_build.rs#L46-L70) rejects the running daemon because the two binaries have different build IDs. The editor then has no project definitions for pets. The [incompatible-build test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L325-L336) shows the warning and semantic tokens from the fallback server.

Using the same binary locally needs a separate demo change to the watch job and the pets `iso` script before this PR. [CI](../../../.github/workflows/rust.yml#L123-L135) checks the pets artifacts with `isograph` in a separate checkout, so that check can stay.

## Changes

The [workspace settings](../../../.vscode/settings.json#L245-L246) currently start the server in `demos/presidents` with a binary path relative to that folder. [Discovery on open](../../../crates/isograph_cli/src/discover.rs#L137-L157) already searches from each file. This PR drops `isograph.rootDirectory` and makes the binary path relative to the repository root.

```json
{
  "isograph.pathToIsograph": "target/debug/isograph-test-plugin"
}
```

The [settings for opening the presidents demo alone](../../../demos/presidents/.vscode/settings.json) keep their relative path. Neither extension changes its code. No type or function signature changes.

This PR updates the descriptions in [package.json](../../../vscode-extension/package.json#L43-L72) and the [VS Code README](../../../vscode-extension/README.md#settings) to agree with [the extension](../../../vscode-extension/src/extension.ts#L16-L36) and [the client](../../../vscode-extension/src/languageClient.ts#L25-L39).

- `isograph.rootDirectory` is relative to the first workspace folder and defaults to that folder. The extension searches for the compiler from there and starts the server there.
- `isograph.pathToIsograph` is an absolute path or a path relative to that directory. Without it, [the extension searches upward](../../../vscode-extension/src/utils/findIsographBinary.ts#L22-L46) for `node_modules/@isograph/compiler`.
- `isograph.pathToConfig` passes `--config` to the server for every file. Relative paths start at `isograph.rootDirectory`. Without the setting, the search starts at each file's folder.

This PR updates the [Zed README](../../../zed-extension/README.md#the-config) to describe the same search. When [the extension](../../../zed-extension/src/lib.rs#L18-L31) finds `isograph` on the path, `lsp.isograph.settings.pathToConfig` overrides the search for every file. With `lsp.isograph.binary.path`, Zed ignores `pathToConfig` and uses `binary.arguments` directly. The arguments `["lsp", "--config", "demos/presidents/isograph.config.json"]` send even the pets files to the presidents daemon. The arguments `["lsp"]` let the proxy find each demo's config. The ignored local Zed settings pass `--config` for presidents and stay as they are.

This PR updates the [workflow guide](../../../docs-website/docs/workflow.md#commands) to distinguish the search for each file in `isograph lsp` from the search from the working directory in other commands. It updates the [compiler guide](../../../docs-website/docs/how-isograph-works/compiler.md#one-process-for-each-config) to show that one editor connects through the proxy to one daemon per config. The updated [development workflow](../../../docs-website/docs/development-workflow.md#the-vs-code-extension) and the VS Code README describe opening the repository root in the Extension Development Host. The README explains that [the watch job](../../../scripts/watch-build.sh) restarts and compiles both demos after a successful compiler build and that a failed daemon affects only its own project.

## Tests and demo

In the same editor window, Go to Definition on `Term` in [Card.tsx](../../../demos/presidents/src/application/components/Card.tsx#L9) goes through the presidents daemon to [entities.iso](../../../demos/presidents/src/data-layer/entities.iso#L43). Go to Definition on `name` in [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L7) goes through the pets daemon to [schema.graphql](../../../demos/pets/schema.graphql#L90). The [stdio test](../../../crates/ts_graphql_react_isograph_cli/tests/cli.rs#L539) already checks definition targets in two projects with distinct configs. The demo check above exercises the local binaries and workspace settings.

## Checks

```sh
npm --prefix vscode-extension run prettier-check
pnpm exec prettier --check zed-extension/README.md docs-website/docs/workflow.md docs-website/docs/development-workflow.md docs-website/docs/how-isograph-works/compiler.md
```

## Depends on

[Routing by document](../../past/multiple-configs/pr-route-documents.md) makes the project independent of the working directory.

## Approval

An independent subagent reviews the settings change after the owner settles the demo binary question. The owner approves the PR before it lands.
