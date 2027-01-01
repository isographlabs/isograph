# Isograph VSCode extension

The extension starts the Isograph language server for `.iso`, JavaScript, TypeScript and Markdown files. The server highlights embedded `iso` calls in JavaScript and TypeScript.

To define types in a standalone file, include `src/**/*.iso` in the project’s `source_files` and open `src/photos.iso`. VS Code should show `Isograph` as the language. A file can contain several structs and enums. The language server provides highlighting, diagnostics, navigation and formatting.

In Markdown files, the server colors the content of ` ```iso ` code blocks and the `iso` literals in ` ```ts ` and ` ```js ` code blocks.

## How to develop locally

From the i2 repo root:

```sh
cd vscode-extension
npm install
npm run esbuild
```

Set `isograph.pathToIsograph` in the workspace settings of the project that contains `isograph.config.json` to the absolute path of `target/debug/isograph`.

Open the i2 repo in VS Code. Run and Debug: `Isograph VS Code extension`. In the Extension Development Host, open the project that has the config. Open a `.iso`, `.ts`, `.tsx`, `.js` or `.jsx` file.

Output channels: `Isograph` (extension) and `Isograph LSP Logs` (the language client and the `isograph lsp` stdio proxy).

### Settings

These paths are relative to the workspace you open in the Extension Development Host. Set them in that workspace, not in User Settings.

- `isograph.pathToIsograph`: path to the `isograph` binary, absolute or relative to `rootDirectory`. For a local cargo build this is `.../i2/target/debug/isograph`. If unset, the extension walks from `rootDirectory` looking for `node_modules/@isograph/compiler` and the platform artifact under `artifacts/`.
- `isograph.pathToConfig`: config path relative to `rootDirectory`, passed as `--config`. If unset, `isograph lsp` walks up from cwd. If it finds no config, open files have colors, folding and, in Markdown, syntax errors, and are not formatted.
- `isograph.rootDirectory`: path relative to the VS Code workspace. Default is the workspace root. cwd of `isograph lsp`, and the start of the node_modules walk.
- `isograph.autoformatIsoLiterals`: whether saving a file formats its `iso` literals. Default is `true`.

## Open the presidents demo with the extension from source

From the i2 repo root:

```sh
pnpm open-presidents-demo
```

This command runs `scripts/open-presidents-demo.sh`. The script builds `target/debug/isograph-test-plugin` with `cargo build -p isograph_test_plugin_cli`, builds `out/extension.js` once with `npm run esbuild`, restarts the presidents demo daemon if one is running, and opens `demos/presidents` in VS Code with `--extensionDevelopmentPath` set to `vscode-extension`. VS Code loads the extension from source; nothing is installed. The script uses `code` from PATH if present, otherwise `/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code`. It requires `npm install` in `vscode-extension` to have run once.

The extension runs the binary named by `isograph.pathToIsograph` in `demos/presidents/.vscode/settings.json`, which is `../../target/debug/isograph-test-plugin`.

The alternative is F5 in the i2 repo: the `Isograph VS Code extension` configuration in `.vscode/launch.json` runs `npm run esbuild` and opens an Extension Development Host, in which you open `demos/presidents`. F5 does not build the Rust binary.

## Restarting

Run `pnpm watch` at the repo root. It rebuilds the compiler, the libs and this extension. After each successful build of the compiler, the job (`scripts/watch-build.sh`) runs `isograph-test-plugin restart --config demos/presidents/isograph.config.json` if `isograph-test-plugin status` reports that daemon running. A failed build of the compiler does not restart it, and the job never starts a daemon that is not running. Only the presidents demo daemon is restarted; a daemon for another config keeps running the old binary, and commands from the new binary fail for that config until you run `isograph restart --config <that config>`.

Then "Developer: Reload Window" in the Extension Development Host picks up both the new `out/extension.js` (rebuilt by `pnpm watch`) and the new daemon. The old `isograph lsp` process ends with the old window. The reloaded window starts a new `isograph lsp`, which connects to the restarted daemon.

Without a reload, `isograph lsp` connects to the restarted daemon by itself. If the daemon crashes, `isograph lsp` starts a new one, at most 4 times in 3 minutes. After the next crash it shows an error and exits. VS Code then starts `isograph lsp` once more, because `connectionOptions.maxRestartCount` in `src/languageClient.ts` is 1. If that process exits too within 3 minutes, VS Code shows that the server will not be restarted.

`pnpm open-presidents-demo` also restarts a running presidents demo daemon after its cargo build.
