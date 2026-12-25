# Development workflow

## Overview

There are two major places to make changes to Isograph:

- to the Rust compiler, and thus to generated files
- to the Rust language server

## Global setup

Install [`mise`](https://mise.jdx.dev/), activate it in your shell (`eval "$(mise activate zsh)"` or the equivalent for your shell), then from the repository root:

```sh
mise trust
mise install
mise doctor
```

`mise.toml` pins Node, pnpm, and bacon. `package.json` `engines.node` and `packageManager` must match those pins. `.node-version` matches the Node pin.

Rust is still latest stable via rustup. CI installs it with `actions-rust-lang/setup-rust-toolchain`. bacon versions newer than 3.6 will not work with our bacon.toml. (This is fixable, but we have not needed to.)

## Commands related to the compiler and Rust

### Building the compiler

```sh
pnpm watch-rs
```

This will watch and rebuild the compiler for use locally.

:::info
This starts bacon! There are several commands you can press: `b` to build, `c` for running clippy, `a` for checking. It defaults to building.
:::

### Running the compiler binary directly

The compiler can be run with `./target/debug/isograph`. If you are using the locally-built compiler from another folder, you should be able to run `$PATH_TO_ISOGRAPH_REPO/target/debug/isograph --config $YOUR_LOCAL_CONFIG`.

### Running the compiler in a project where `@isograph/compiler` was installed via `yarn`

```sh
yarn run iso
```

### Running Rust tests

```sh
cargo test
```

(These are not run as part of CI, but we should add that!)

### Format Rust code

```sh
pnpm format-rust
# or
cargo fmt
# or
pnpm format # which also formats the TypeScript code
```

Many of these tests come from the libraries that we brought in from Relay, and aren't specific to Isograph.

### Documentation

To show the rustdoc, `pnpm watch-rs`, then press the `d` key.

## Commands related to JavaScript

### Install dependencies

You can install everything by running the following from the root:

```sh
pnpm i
```

### Build the Isograph JavaScript libraries for use in demos

```sh
pnpm watch-libs
```

`watch-libs` will watch the source files for changes, and rebuild everything. Run it alongside `pnpm watch-rs`. If you only want to do it once, you can:

```sh
pnpm compile-libs
```

Each lib's `exports` point at its `dist`, so the demos resolve `@isograph/runtime` only after one of these has run.

### Build the Babel plugin

```sh
rustup target add wasm32-unknown-unknown
pnpm --filter @isograph/babel-plugin build
```

The Babel plugin contains Rust code of the compiler as a WASM file, which is not in Git. The tests of the plugin and the presidents demo need the file. Run the build again after a change of the crates `babel_isograph_plugin`, `iso_calls` or `isograph_config`.

### Format the code

```sh
pnpm format-prettier
# or
pnpm format # which also formats the Rust code
```

## VSCode extension

### Starting

From the repo root:

```sh
cd vscode-extension
npm i
npm run esbuild
```

Set `isograph.pathToIsograph` to the absolute path of `target/debug/isograph` in the workspace that contains the Isograph config. Run and Debug: `Isograph VS Code extension`. In the Extension Development Host, open that project. The extension starts when you open a JS, JSX, TS, TSX, or Markdown file. In a Markdown file, the server highlights, reports parse errors in, and formats ` ```iso ` code blocks and the `iso` literals in ` ```ts ` and ` ```js ` code blocks.

### Opening the presidents demo with the extension from source

```sh
pnpm open-presidents-demo
```

This command runs `scripts/open-presidents-demo.sh`. The script builds `target/debug/isograph`, builds `vscode-extension/out/extension.js` once with esbuild, restarts the presidents demo daemon if one is running, and opens `demos/presidents` in VS Code with `--extensionDevelopmentPath=vscode-extension`. VS Code loads the extension from source without installing it. The binary is the one named by `isograph.pathToIsograph` in `demos/presidents/.vscode/settings.json` (`../../target/debug/isograph`). The F5 alternative is the `Isograph VS Code extension` configuration in `.vscode/launch.json`.

### Restarting and seeing new changes

- Run `pnpm watch-rs` to rebuild the `isograph` binary. After each successful build, the job (`scripts/watch-rs-build.sh`) restarts the daemon for `demos/presidents/isograph.config.json` if `isograph status` reports it running. A failed build does not restart it, and the job never starts a daemon. Daemons for other configs are not restarted; run `isograph restart --config <that config>` for those.
- Run `pnpm watch-extension` to rebuild `vscode-extension/out/extension.js`.
- Run `pnpm watch-libs` to rebuild the `dist` of each lib in `libs/` that the demos import.
- Run "Developer: Reload Window" in the Extension Development Host. The reloaded window loads the new `out/extension.js` and starts a new `isograph lsp`, which connects to the restarted daemon running the new binary.

### Logs etc.

Show output channel: `Isograph` or `Isograph LSP Logs`. `Isograph` is the extension. `Isograph LSP Logs` is the language client and the `isograph lsp` process. `eprintln` in Rust shows up there.

## How to release a new "main" version of Isograph

Every commit to `main` results in a build, which you can see in [npm](https://www.npmjs.com/package/@isograph/compiler?activeTab=versions). The ones of the form `0.0.0-main-$hash` are generated from a commit to `main`.

## How to release a new "numbered" version of Isograph to npm

- In all package.json files, bump the version number. Don't forget to bump the version number of imports.
- `pnpm i`
- `git add . && git commit -m 'v0.1.0' && git tag v0.1.0 && git push && git push --tags`
- See [this commit releasing 0.2.0](https://github.com/isographlabs/isograph/commit/e36acab1a018e18bdae0558be08952693af3b6a8)

## Workflow for using Isograph

If you are using Isograph in a project, you may be interested in [this doc](../workflow).

## Checking things that fail in CI locally

You may save yourself some time by running:

```sh
pnpm sanity-check
```

This will format the code, run clippy, and ensure that no files are left modified in the working directory.
