# Isograph Zed extension

The extension starts `isograph lsp` for `.iso`, JavaScript, TypeScript, TSX and Markdown files. Zed's JavaScript language includes `.jsx` files. The server provides hover, completion, go to definition, references, formatting, diagnostics and highlighting.

## Install from this folder

Zed compiles the extension with `cargo`, so Rust must be installed through rustup. Zed adds the `wasm32-wasip2` target itself.

1. In Zed, run `zed: install dev extension` from the command palette.
2. Pick this folder, `zed-extension`.

Zed writes `extension.wasm` and `target/` into this folder. After a change to `src/lib.rs`, `extension.toml` or `languages/isograph/config.toml`, run `zed: rebuild dev extension`.

## Standalone files

Include `src/**/*.iso` in the project’s `source_files` and open `src/photos.iso`. Zed should show `Isograph` as the language. Each file can contain several structs and enums. The extension registers the file suffix without a grammar. Zed needs [semantic tokens](#coloring-of-iso-literals) to highlight the file.

## Running the Presidents demo

From the repository root, these commands install the workspace packages, build the binary and open the folder that contains the demo config and [Zed project settings](../demos/presidents/.zed/settings.json).

```sh
pnpm install --frozen-lockfile
cargo build --locked --bin isograph
zed demos/presidents
```

After installing the extension, open `zed: open settings file` and merge these entries into your settings. Replace the binary path with the absolute path to your checkout. If you already have a formatter for the host language, keep it first and append Isograph. A `formatter` list replaces Zed’s automatic formatter choice.

```json
{
  "format_on_save": "on",
  "languages": {
    "TypeScript": {
      "semantic_tokens": "combined",
      "formatter": ["prettier", { "language_server": { "name": "isograph" } }]
    },
    "TSX": {
      "semantic_tokens": "combined",
      "formatter": ["prettier", { "language_server": { "name": "isograph" } }]
    }
  },
  "lsp": {
    "isograph": {
      "binary": {
        "path": "/absolute/path/to/i2/target/debug/isograph",
        "arguments": ["lsp"]
      }
    }
  }
}
```

Zed runs the formatters in order. Prettier formats the surrounding TypeScript. Isograph formats the contents of valid iso literals. With only `format_on_save`, Zed can run Prettier without asking Isograph for any edits. For JavaScript and JSX files the same list goes under `JavaScript`.

In [Card.tsx](../demos/presidents/src/application/components/Card.tsx), hovering over `Term` should show the type description. Changing the indentation of `Portrait` inside the selection set and saving should restore the indentation. A literal with a syntax error is skipped so the formatter does not rewrite an incomplete edit.

## The `isograph` binary

When `isograph` is on the `PATH` of the project's shell environment, the extension starts `isograph lsp` and no setting is needed.

Otherwise, name the binary in the Zed settings (`zed: open settings file`):

```json
{
  "lsp": {
    "isograph": {
      "binary": {
        "path": "/absolute/path/to/i2/target/debug/isograph",
        "arguments": ["lsp"]
      }
    }
  }
}
```

`arguments` is required next to `path`. When `path` is set, Zed starts that file with exactly the arguments listed and does not ask the extension for a command. Without `arguments`, Zed runs `isograph` with no subcommand, which starts the daemon and exits without speaking LSP.

## The config

Zed starts the server in the root folder of the project. `isograph lsp` uses the nearest `isograph.config.json`, `isograph.config.js` or `isograph.config.ts` at or above that folder.

Without a config there, the server needs no daemon and writes no files. Open files have colors and folding, and Markdown files also show syntax errors. Files are not formatted, and the server knows no declarations of a project. For these, open the folder of the config or set `pathToConfig`.

To name another config when `isograph` comes from the `PATH`, set `pathToConfig`. A relative path is relative to the root folder of the project. The extension passes it as `--config`:

```json
{
  "lsp": {
    "isograph": {
      "settings": {
        "pathToConfig": "packages/app/isograph.config.json"
      }
    }
  }
}
```

The extension does not run when `binary.path` is set, so `pathToConfig` has no effect there. Write the flag in the arguments instead:

```json
{
  "lsp": {
    "isograph": {
      "binary": {
        "path": "/absolute/path/to/i2/target/debug/isograph",
        "arguments": ["lsp", "--config", "packages/app/isograph.config.json"]
      }
    }
  }
}
```

## Coloring of iso literals

The server colors `.iso` files and embedded `iso` literals with LSP semantic tokens. Zed does not request semantic tokens unless `semantic_tokens` is `combined` or `full` for the language, and an extension cannot change that setting:

```json
{
  "languages": {
    "Isograph": { "semantic_tokens": "full" },
    "JavaScript": { "semantic_tokens": "combined" },
    "TypeScript": { "semantic_tokens": "combined" },
    "TSX": { "semantic_tokens": "combined" },
    "Markdown": { "semantic_tokens": "combined" }
  }
}
```

With `combined`, Zed draws semantic tokens over its own highlighting. The setting applies to every language server of the language, so the TypeScript language server's semantic tokens are drawn too. Run `editor: restart language server` if the colors do not change.

In a Markdown file, the server colors the content of each ` ```iso ` code block and each `iso` literal in a ` ```ts `, ` ```tsx `, ` ```typescript `, ` ```js `, ` ```jsx ` or ` ```javascript ` code block, reports their parse errors and formats them. It does not check them against the project. A code block in a list item or a block quote, or whose fence is indented, is not colored.

## TypeScript references and cursor highlights

The [TypeScript plugin](../libs/isograph-ts-plugin/README.md) prevents `vtsls` from treating a whole `iso` literal as one reference or cursor highlight.

After `pnpm install`, opening `demos/presidents` as the project root loads the [demo settings](../demos/presidents/.zed/settings.json). For another project in this workspace, add `"@isograph/ts-plugin": "workspace:*"` to its `devDependencies`, run `pnpm install` and copy the demo’s `lsp.vtsls.settings` into the project’s `.zed/settings.json`. Restart `vtsls` with `editor: restart language server` if the project is already open.

## Folding

Zed 1.33 defaults to indentation and syntax folding. This setting enables language server folds for TypeScript and TSX. It belongs in Zed’s user or project settings.

```json
{
  "languages": {
    "TypeScript": { "document_folding_ranges": "on" },
    "TSX": { "document_folding_ranges": "on" }
  }
}
```

The same setting works under the language name `Isograph` for standalone files. The server offers folds for multiline groups. When the TypeScript call and an iso group start on the same line, Zed can choose the outer call. Placing the declaration on the next line gives the group its own fold.

## Logs

- `dev: open language server logs`, then the `isograph` server, shows the LSP messages and what `isograph lsp` wrote to stderr.
- `zed: open log` shows a failure to compile the extension, and the error when the extension finds no `isograph` binary.
- `isograph logs`, run in the project folder, follows the log of the daemon that `isograph lsp` talks to.

On macOS each project has a log in `~/Library/Logs/isograph`. The first command below restarts the Presidents daemon with debug logging enabled. The second follows the log. Both commands run from the repository root.

```sh
ISOGRAPH_LOG_LEVEL=debug target/debug/isograph restart --config demos/presidents/isograph.config.json
target/debug/isograph logs --config demos/presidents/isograph.config.json --level debug --json
```

A save should produce a `textDocument/formatting` request. If no request arrives, check the active language’s formatter list. For missing colors, look for `textDocument/semanticTokens/full`.

For a formatting response, the daemon logs the client ID, request ID and any error code. To see the edits, run `dev: open language server logs` in Zed and find the response with the same request ID. If the response has no edits, check the literal for parse errors.

Debug logs can include source text from open files. Restarting the daemon without `ISOGRAPH_LOG_LEVEL` restores the default log level.

## After rebuilding the binary

`isograph lsp` talks to a daemon that keeps running after Zed closes the server. The daemon stops after 60 minutes with no connected client, no source change and no save of the config. After a rebuild of `isograph`, run `isograph restart` in the project folder, then `editor: restart language server` in Zed.

From the repository root, these commands update the daemon for the Presidents project.

```sh
cargo build --locked --bin isograph
target/debug/isograph restart --config demos/presidents/isograph.config.json
```
