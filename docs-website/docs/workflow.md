# Workflow for users of Isograph

While you work, the Isograph compiler runs in the background and updates the generated files after each change. An editor with an Isograph extension starts it for you. In a terminal, start it with one command in the folder of the project:

```sh
isograph start
```

The command returns immediately. The process that it starts is called the daemon. It watches the files of [the config](./isograph-config.md).

The commands on this page assume that the program `isograph` is on your `PATH`. [The quickstart](./quickstart.md#build-the-compiler) builds it.

## See the errors

```sh
isograph errors
```

The command prints each error with its location and the lines around it.

```text
src/page.ts:3:34: Field `Root.nothing` is not defined.
import { iso } from './__isograph/iso';
export const title = iso(`field Root.title`)(() => 'x');
export const load = iso(`fn() => nothing`);
                                 ^^^^^^^

1 error
```

`isograph errors --watch` keeps running and prints the errors again whenever they change.

While the project has an error, the compiler does not update the generated files, so the app keeps running with the last files that it wrote.

## Commands

Each command except `isograph tokens` uses the nearest config in the current folder or a folder above it. With `--config <path>`, it uses another config. Without a config, only `isograph tokens` and `isograph lsp` work.

- `isograph start` starts the daemon if it is not running. `isograph` without a command does the same.
- `isograph status` prints whether the daemon is running. The exit code is 1 if it is not running.
- `isograph stop` stops the daemon. With `--force` it kills a daemon that no longer answers.
- `isograph restart` stops the daemon and starts a new one. It has the flag `--force` too.
- `isograph compile` compiles the files on disk and writes the generated files. It starts the daemon if needed.
- `isograph errors` prints the errors. It starts the daemon if needed. It does not wait until the generated files are written, so run `isograph compile` before `tsc`.
- `isograph graph` prints a diagram of the fields that the `fn` literals of the project reach. The diagram is in the language of [Mermaid](https://mermaid.js.org/), and with `--format graphviz` it is in the language of [Graphviz](https://graphviz.org/). The presidents demo has [an example](https://github.com/isographlabs/isograph/blob/i2/demos/presidents/graph.mmd).
- `isograph format` formats the `iso` literals in the source files. `isograph format --check` lists the files that need formatting and changes nothing.
- `isograph tokens --extension tsx` reads a text from stdin and prints the tokens of its `iso` literals for a syntax highlighter. The output is JSON, such as `[{"start":5,"end":10,"kind":"keyword"}]`. `start` and `end` are indices in a JavaScript string, and `kind` is a token type of the language server protocol. With `--extension iso`, the text is that of a `.iso` file.
- `isograph logs` prints recent entries from the daemon’s log and follows it. The daemon records `info`, `warn` and `error` by default. [Troubleshooting](./troubleshooting.md#debug-logging) explains how to record debug events.
- `isograph config-path` prints the path of the config.
- `isograph lsp` is the language server. Editors start it.

The daemon stops by itself after 60 minutes in which no client was connected and neither a source file nor the config changed.

## Log size

Each project’s log defaults to 10,000,000 bytes. `FREDDIE_LOG_MAX_BYTES` sets the limit in bytes when the daemon starts. For example, `FREDDIE_LOG_MAX_BYTES=2000000 isograph restart` sets a 2 MB limit independently of `ISOGRAPH_LOG_LEVEL`.

The daemon skips entries larger than the limit. When the next entry would overflow the log, the daemon keeps up to half the limit in recent complete entries before appending the new one.

## In CI

Commit the generated files or generate them in CI. In both cases, compile before `tsc` and before the build of the app.

```sh
isograph compile
isograph format --check
tsc
```

`isograph compile` and `isograph errors` have these exit codes:

- 0 means that the project has no errors.
- 1 means that the project has errors.
- 2 means that the command itself failed, for example because it found no config.

`isograph format --check` exits with 1 if a file needs formatting.

If the generated files are committed, `git status --porcelain` after `isograph compile` shows whether they were up to date.

## Editors

The language server provides errors, hover, completion, go to definition, references, highlights of the same name, rename, folding, quick fixes, formatting and colors for `iso` literals and `.iso` files. In Markdown files it provides colors, syntax errors and formatting for `iso` code blocks.

In a folder without a config at or above it, the language server provides colors, folding and, in Markdown files, syntax errors. It does not format there, and it knows no declarations of a project.

### VS Code

The extension has these settings. Set them in the workspace.

- `isograph.pathToIsograph` is the path of the `isograph` program. Without it, the extension looks for the package `@isograph/compiler` in `node_modules`. The version of that package on npm is older and does not work with these docs.
- `isograph.rootDirectory` is the folder in which the extension starts the language server, relative to the workspace.
- `isograph.pathToConfig` is the path of the config, relative to `isograph.rootDirectory`.
- `isograph.autoformatIsoLiterals` formats the literals when you save a file. It is on by default.

The output channels `Isograph` and `Isograph LSP Logs` show what the extension and the language server report.

### Zed

[The README of the Zed extension](https://github.com/isographlabs/isograph/blob/i2/zed-extension/README.md) explains the installation and the settings. Zed colors `iso` literals only if `semantic_tokens` is on for the language.

## Debugging

- React Developer Tools show the components that your fields return under their function names. Give each function a name, such as `AvatarComponent`.
- The files in `__isograph/loadables` show which fields a top-level `fn` constructs and in which order. [Generated files](./how-isograph-works/generated-artifacts.md#record-plans) explains them.
- [Troubleshooting](./troubleshooting.md) lists common errors.

If you want to change Isograph itself, read [the development workflow](./development-workflow.md).
