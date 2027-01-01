# Development workflow

This page is for people who change Isograph itself. If you use Isograph in a project, read [the workflow for users](./workflow.md).

The version that these docs describe is on the branch [`i2`](https://github.com/isographlabs/isograph/tree/i2). The repository has these parts:

- `crates` has the compiler, the daemon and the language server, in Rust.
- `libs` has the runtime, the React hooks and the Babel plugin.
- `vscode-extension` and `zed-extension` have the editor extensions.
- `demos/presidents` has the [presidents demo](./presidents-demo.md).
- `demos/pets` has [the pets demo](https://github.com/isographlabs/isograph/blob/i2/demos/pets/README.md), a React app that uses the plugin `graphql`, and its GraphQL server.
- `demos/silly-pets` has [the silly pets demo](https://github.com/isographlabs/isograph/blob/i2/demos/silly-pets/README.md), a page that selects the fields of a small plugin.
- `docs-website` has this website.

## Setup

[The quickstart](./quickstart.md) shows how to get the repository, build the compiler and the Babel plugin, and run the presidents demo. With mise activated in your shell, `mise trust` and `mise install` in the root of the repository install Node, pnpm and bacon.

Run `npm install` once in `vscode-extension`. That folder is not a part of the pnpm workspace.

Install [prek](https://github.com/j178/prek) for the commit hooks, and point Git to the folder of the hooks:

```sh
git config core.hooksPath "$(git rev-parse --show-toplevel)/githooks"
```

The hooks check the formatting and run fast lints.

## Build after each change, and run the demos

```sh
pnpm watch
```

This command builds the compiler, the Babel plugin, the libraries and the VS Code extension, and builds them again after each change. If one of them fails to build, the others are still built. It uses [bacon](https://dystroy.org/bacon/). Press `b` to build, `x` to run `cargo check`, `z` to check only the CLI, or `c` to run Clippy.

At its start, `pnpm watch` installs missing npm packages. After each successful build of the compiler, it restarts the daemons of the demos and writes their generated files. The daemons write these files again after each change of an `iso` literal, and they keep running after `pnpm watch` ends. For another project, run `isograph restart` yourself. A command of the new build reports an error when it finds a daemon of the old build.

The build of the [Babel plugin](#the-babel-plugin) needs the Rust target `wasm32-unknown-unknown`. A new build of the Babel plugin restarts the Vite servers of the demos.

`pnpm watch` also runs the servers of the demos until you quit it:

- The presidents demo is at `http://localhost:5173/`, or at the next free port. The server writes the address to `target/watch/presidents.log`.
- The pets demo is at `http://localhost:5200/`. The output of its Vite server is in `target/watch/pets.log`.
- The GraphQL server of the pets demo is at `http://localhost:4100/graphql`. In a browser, this is a page for queries. Its output is in `target/watch/pets-server.log`.
- The silly pets demo is at `http://localhost:5201/`. The output of its Vite server is in `target/watch/silly-pets.log`.

## The compiler

```sh
cargo build --bin isograph
cargo test
cargo clippy --workspace --all-targets -- -D warnings
```

The first command writes the program to `target/debug/isograph`. [Writing a plugin](./plugins/writing-a-plugin.md) shows how to build a program with a plugin of your own.

Some tests compare the output of the compiler and the answers of the language server with files in `crates/isograph_cli/tests/fixtures`. If a change of this output is intended, update the files with `scripts/regenerate-lsp-fixtures.sh` and read the diff.

After a change of the config, this command updates its JSON schema:

```sh
cargo run --bin build_json_schema
```

## The libraries

This command builds the libraries into their `dist` folders:

```sh
pnpm compile-libs
```

The libraries import each other from `dist`, and so does the build of the presidents demo. The development servers and the type checks of the demos use the source files of the libraries, so they need no build.

This command runs the tests of one library:

```sh
pnpm --filter @isograph/runtime test
```

### The Babel plugin

The Babel plugin contains Rust code of the compiler as a WASM file, which is not in Git. These commands build the file:

```sh
rustup target add wasm32-unknown-unknown
pnpm --filter @isograph/babel-plugin build
```

The tests of the plugin need the file. The development servers of the demos, the tests of the presidents demo and the pets demo, and the build of the presidents demo need it too. Build it again after a change of the crates `babel_isograph_plugin`, `iso_calls` or `isograph_config`.

### The SWC plugin

`pnpm --filter @isograph/plugin-swc build` builds the SWC plugin. It needs the Rust target `wasm32-wasip1`.

## The presidents demo

The generated files of the demo are in the repository. If a change of the compiler changes them, commit them with the change. The demo has the scripts `dev`, `typecheck`, `test` and `build`. `pnpm --filter presidents-demo iso` runs `target/debug/isograph` in the folder of the demo, for example `pnpm --filter presidents-demo iso compile`.

`scripts/regenerate-demo-graphs.sh` writes the two diagrams of the demo, `graph.mmd` and `graph.dot`.

## The VS Code extension

This command builds the compiler and the extension, and opens the presidents demo in VS Code with the extension from your checkout:

```sh
pnpm open-presidents-demo
```

To use the extension with another project:

1. Build it with `npm run esbuild` in `vscode-extension`, or run `pnpm watch`.
2. Open the Isograph repository in VS Code and start the configuration `Isograph VS Code extension` under Run and Debug. VS Code opens a second window.
3. Open the project in the second window, and set `isograph.pathToIsograph` in its workspace settings to the absolute path of `target/debug/isograph`.

After a new build, run `Developer: Reload Window` in the second window. If the compiler changed and the project is not the presidents demo, run `isograph restart` first.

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

CI runs the formatters, the lints, the Rust tests, the tests of the libraries, the type checks of the demos, the tests of the presidents demo and the pets demo, and the build of the presidents demo. It also builds the compiler for each platform, the Zed extension and the website. For the VS Code extension, it runs the type check, the lint and Prettier, and it does not build the extension.

`pnpm sanity-check` runs a part of this on your machine. It formats the code, runs Clippy and checks that no file changed.
