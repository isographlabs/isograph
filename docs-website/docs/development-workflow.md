# Development workflow

This page is for people who change Isograph itself. If you use Isograph in a project, read [the workflow for users](./workflow.md).

The version that these docs describe is on the branch [`i2`](https://github.com/isographlabs/isograph/tree/i2). The repository has these parts:

- `crates` has the compiler, the daemon and the language server, in Rust.
- `libs` has the runtime, the React hooks and the Babel plugin.
- `vscode-extension` and `zed-extension` have the editor extensions.
- `demos/presidents` has the [presidents demo](./presidents-demo.md).
- `docs-website` has this website.

## Setup

[The quickstart](./quickstart.md) shows how to get the repository, build the compiler and run the presidents demo. With mise activated in your shell, `mise trust` and `mise install` in the root of the repository install Node, pnpm and bacon.

Install [prek](https://github.com/j178/prek) for the commit hooks, and point Git to the folder of the hooks:

```sh
git config core.hooksPath "$(git rev-parse --show-toplevel)/githooks"
```

The hooks check the formatting and run fast lints.

## The compiler

`pnpm watch-rs` builds the program after each change. It uses [bacon](https://dystroy.org/bacon/). Press `b` to build, `x` to run `cargo check`, `z` to check only the CLI, or `c` to run Clippy.

After each build, `pnpm watch-rs` restarts the daemon of the presidents demo if that daemon is running. For another project, run `isograph restart` yourself. A command of the new build reports an error when it finds a daemon of the old build.

### Tests

```sh
cargo test
cargo clippy --workspace --all-targets -- -D warnings
```

Some tests compare the answers of the language server with files in `crates/isograph_cli/tests/fixtures/lsp`. If a change of these answers is intended, update the files with `scripts/regenerate-lsp-fixtures.sh` and read the diff.

After a change of the config, this command updates its JSON schema:

```sh
cargo run --bin build_json_schema
```

## The libraries

This command builds the libraries into their `dist` folders:

```sh
pnpm compile-libs
```

`pnpm watch-libs` builds them after each change. The libraries import each other from `dist`, and so does the build of the presidents demo. The development server and the type check of the demo use the source files of the libraries, so they need no build.

This command runs the tests of one library:

```sh
pnpm --filter @isograph/runtime test
```

`pnpm --filter @isograph/plugin-swc build` builds the SWC plugin. It needs the Rust target `wasm32-wasip1`.

## The presidents demo

The generated files of the demo are in the repository. If a change of the compiler changes them, commit them with the change. The demo has the scripts `dev`, `typecheck`, `test` and `build`.

## The VS Code extension

Run `npm install` once in `vscode-extension`. This command then builds the compiler and the extension, and opens the presidents demo in VS Code with the extension from your checkout:

```sh
pnpm open-presidents-demo
```

To use the extension with another project:

1. Build it with `npm run esbuild` in `vscode-extension`. `pnpm watch-extension` builds it after each change.
2. Open the Isograph repository in VS Code and start the configuration `Isograph VS Code extension` under Run and Debug. VS Code opens a second window.
3. Open the project in the second window, and set `isograph.pathToIsograph` in its workspace settings to the absolute path of `target/debug/isograph`.

After a new build, run `Developer: Reload Window` in the second window. If the compiler changed, run `isograph restart` first.

[The workflow page](./workflow.md#vs-code) describes the settings and the output channels.

## The Zed extension

[The README of the extension](https://github.com/isographlabs/isograph/blob/i2/zed-extension/README.md) explains how to install it from the repository.

## The website

```sh
pnpm --filter docs start
```

`pnpm build` in `docs-website` builds the website together with the presidents demo.

## Formatting

```sh
pnpm format
```

This command formats the TypeScript code with Prettier and the Rust code with `cargo fmt`. `pnpm format-prettier` and `pnpm format-rust` do one of the two. `pnpm lint` runs oxlint.

## CI

CI runs the formatters, the lints, the Rust tests, the tests of the libraries, and the type check, the tests and the build of the presidents demo. It also builds the compiler for each platform, the extensions and the website.

`pnpm sanity-check` runs a part of this on your machine. It formats the code, runs Clippy and checks that no file changed.
