# Isograph Zed extension

This extension tells Zed to start `isograph lsp` for JavaScript, TypeScript, TSX and Markdown files. Zed's JavaScript language includes `.jsx` files. The extension defines no language and no grammar. Hover, completion, go to definition, references, formatting, diagnostics and the coloring of `iso` literals all come from the language server.

## Install from this folder

Zed compiles the extension with `cargo`, so Rust must be installed through rustup. Zed adds the `wasm32-wasip2` target itself.

1. In Zed, run `zed: install dev extension` from the command palette.
2. Pick this folder, `zed-extension`.

Zed writes `extension.wasm` and `target/` into this folder. After a change to `src/lib.rs` or `extension.toml`, run `zed: rebuild dev extension`.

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

In [Card.tsx](../demos/presidents/src/application/components/Card.tsx), hovering over `President` should show the type description. Changing the indentation of `Portrait` inside the selection set and saving should restore the indentation. A literal with a syntax error is skipped so the formatter does not rewrite an incomplete edit.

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

The server colors `iso` literals with LSP semantic tokens. Zed does not request semantic tokens unless `semantic_tokens` is `combined` or `full` for the language, and an extension cannot change that setting:

```json
{
  "languages": {
    "JavaScript": { "semantic_tokens": "combined" },
    "TypeScript": { "semantic_tokens": "combined" },
    "TSX": { "semantic_tokens": "combined" },
    "Markdown": { "semantic_tokens": "combined" }
  }
}
```

With `combined`, Zed draws semantic tokens over its own highlighting. The setting applies to every language server of the language, so the TypeScript language server's semantic tokens are drawn too. Run `editor: restart language server` if the colors do not change.

In a Markdown file, the server colors the content of each ` ```iso ` code block and each `iso` literal in a ` ```ts `, ` ```tsx `, ` ```typescript `, ` ```js `, ` ```jsx ` or ` ```javascript ` code block, reports their parse errors and formats them. It does not check them against the project. A code block in a list item or a block quote, or whose fence is indented, is not colored.

## TypeScript document highlights

Zed asks the first language server that supports document highlights. When that server is `vtsls`, TypeScript highlights the whole template while the cursor is inside an `iso` literal. The [TypeScript plugin](../libs/isograph-ts-plugin) returns just the token under the cursor. Whitespace and commas receive no highlight. Ordinary TypeScript references still highlight.

After `pnpm install`, the [Presidents demo settings](../demos/presidents/.zed/settings.json) enable the plugin when Zed opens `demos/presidents` as a project root. For another project in this workspace, add `@isograph/ts-plugin` as a `workspace:*` dev dependency, install dependencies and copy the demo’s `lsp.vtsls.settings` into the project’s `.zed/settings.json`. If Zed is already running, use `editor: restart language server`.

The plugin recognizes a direct named import of `iso` from a path ending in `__isograph/iso`, optionally followed by `.js` or `.ts`. It leaves other imports and interpolated strings unchanged.

## Logs

- `dev: open language server logs`, then the `isograph` server, shows the LSP messages and what `isograph lsp` wrote to stderr.
- `zed: open log` shows a failure to compile the extension, and the error when the extension finds no `isograph` binary.
- `isograph logs`, run in the project folder, follows the log of the daemon that `isograph lsp` talks to.

The daemon already writes debug events to a project-specific file. On macOS the files live in `~/Library/Logs/isograph`. From the repository root, this command follows the Presidents log, including request IDs, method names and responses.

```sh
target/debug/isograph logs --config demos/presidents/isograph.config.json --level debug --json
```

A save should produce a `textDocument/formatting` request. If no request arrives, check the active language’s formatter list. If the response has no edits, check the literal for parse errors. For missing colors, look for `textDocument/semanticTokens/full`. The matching response has the same request ID. Debug logs include source text from open files.

## After rebuilding the binary

`isograph lsp` talks to a daemon that keeps running after Zed closes the server. After a rebuild of `isograph`, run `isograph restart` in the project folder, then `editor: restart language server` in Zed.

From the repository root, these commands update the daemon for the Presidents project.

```sh
cargo build --locked --bin isograph
target/debug/isograph restart --config demos/presidents/isograph.config.json
```
