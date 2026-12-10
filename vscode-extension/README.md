# Isograph VSCode extension

Colors `iso(\`...\`)`literals in JavaScript and TypeScript via LSP semantic tokens from`isograph lsp`.

## How to develop locally

From the i2 repo root:

```sh
cd vscode-extension
npm install
npm run esbuild
```

Set `isograph.pathToIsograph` in the workspace settings of the project that contains `isograph.config.json` to the absolute path of `target/debug/isograph`.

Open the i2 repo in VS Code. Run and Debug: `Isograph VS Code extension`. In the Extension Development Host, open the project that has the config. Open a `.ts` / `.tsx` / `.js` / `.jsx` file.

Output channels: `Isograph` (extension) and `Isograph LSP Logs` (the language client and the `isograph lsp` stdio proxy).

### Settings

These paths are relative to the workspace you open in the Extension Development Host. Set them in that workspace, not in User Settings.

- `isograph.pathToIsograph`: absolute path to the `isograph` binary. For a local cargo build this is `.../i2/target/debug/isograph`. If unset, the extension walks from `rootDirectory` looking for `node_modules/@isograph/compiler` and the platform artifact under `artifacts/`.
- `isograph.pathToConfig`: config path relative to `rootDirectory`, passed as `--config`. If unset, `isograph lsp` walks up from cwd.
- `isograph.rootDirectory`: path relative to the VS Code workspace. Default is the workspace root. cwd of `isograph lsp`, and the start of the node_modules walk.

## Open the construction demo with the extension from source

From the i2 repo root:

```sh
pnpm open-construction-demo
```

This command runs `scripts/open-construction-demo.sh`. The script builds `target/debug/isograph` with `cargo build -p ts_graphql_react_isograph_cli`, builds `out/extension.js` once with the same esbuild flags as `npm run esbuild`, restarts the construction demo daemon if one is running, and opens `demos/construction` in VS Code with `--extensionDevelopmentPath` set to `vscode-extension`. VS Code loads the extension from source; nothing is installed. The script uses `code` from PATH if present, otherwise `/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code`. It requires `npm install` in `vscode-extension` to have run once.

The extension runs the binary named by `isograph.pathToIsograph` in `demos/construction/.vscode/settings.json`, which is `../../target/debug/isograph`.

The alternative is F5 in the i2 repo: the `Isograph VS Code extension` configuration in `.vscode/launch.json` runs `npm run esbuild` and opens an Extension Development Host, in which you open `demos/construction`. F5 does not build the Rust binary.

## Restarting

Run `pnpm watch-rs` and `pnpm watch-extension` at the repo root. After each successful build, the `watch-rs` job (`scripts/watch-rs-build.sh`) runs `isograph restart --config demos/construction/isograph.config.json` if `isograph status` reports that daemon running. A failed build does not restart it, and the job never starts a daemon that is not running. Only the construction demo daemon is restarted; a daemon for another config keeps running the old binary until you run `isograph restart --config <that config>`.

Then "Developer: Reload Window" in the Extension Development Host picks up both the new `out/extension.js` (rebuilt by `watch-extension`) and the new daemon. The old `isograph lsp` process exits when the old daemon closes its connection. The reloaded window starts a new `isograph lsp`, which connects to the restarted daemon.

`pnpm open-construction-demo` also restarts a running construction demo daemon after its cargo build.
