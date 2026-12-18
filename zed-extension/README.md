# Isograph Zed extension

This extension tells Zed to start `isograph lsp` for JavaScript, TypeScript, TSX and Markdown files. Zed's JavaScript language includes `.jsx` files. The extension defines no language and no grammar. Hover, completion, go to definition, references, formatting, diagnostics and the coloring of `iso` literals all come from the language server.

## Install from this folder

Zed compiles the extension with `cargo`, so Rust must be installed through rustup. Zed adds the `wasm32-wasip2` target itself.

1. In Zed, run `zed: install dev extension` from the command palette.
2. Pick this folder, `zed-extension`.

Zed writes `extension.wasm` and `target/` into this folder. After a change to `src/lib.rs` or `extension.toml`, run `zed: rebuild dev extension`.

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

A selection whose selectable is declared with `to` carries the custom modifier `to`. An extension cannot ship a semantic token rule for JavaScript or TypeScript, so Zed shows the modifier only through a rule in your settings. This rule colors such a selection like a type:

```json
{
  "global_lsp_settings": {
    "semantic_token_rules": [
      {
        "token_type": "property",
        "token_modifiers": ["to"],
        "style": ["type"]
      }
    ]
  }
}
```

In a Markdown file, the server colors the content of each ` ```iso ` code block and each `iso` literal in a ` ```ts `, ` ```tsx `, ` ```typescript `, ` ```js `, ` ```jsx ` or ` ```javascript ` code block, reports their parse errors and formats them. It does not check them against the project. A code block in a list item or a block quote, or whose fence is indented, is not colored.

## Logs

- `dev: open language server logs`, then the `isograph` server, shows the LSP messages and what `isograph lsp` wrote to stderr.
- `zed: open log` shows a failure to compile the extension, and the error when the extension finds no `isograph` binary.
- `isograph logs`, run in the project folder, follows the log of the daemon that `isograph lsp` talks to.

## After rebuilding the binary

`isograph lsp` talks to a daemon that keeps running after Zed closes the server. After a rebuild of `isograph`, run `isograph restart` in the project folder, then `editor: restart language server` in Zed.
