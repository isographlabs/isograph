# Language server fixtures

Each directory contains one project. The test opens every `*.input` file in filename order in a fresh session. For example, `model.iso.input` and `view.ts.input` become `file:///tmp/proj/src/model.iso` and `file:///tmp/proj/src/view.ts`.

Three kinds of files describe what is on disk. The daemon reads them before the client connects, and the client does not open them.

- `a.ts.disk` contains the text of `src/a.ts`.
- `a.ts.unreadable` contains the error of reading `src/a.ts`.
- `isograph.config.json` is the config of the project. Without this file, the config is valid and `src/**` are its source files.

At most one input per project includes a line containing `--- requests`. A project that only shows formatting has none. Everything before the separator, including line endings, is source text. Each subsequent line contains one JSON-RPC message from the client. Positions use zero-based lines and UTF-16 columns.

```text
enum Empty {}
--- requests
{"jsonrpc":"2.0","id":1,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///tmp/proj/src/empty.iso"},"position":{"line":0,"character":5}}}
```

The test sends those messages in order. The server publishes changed diagnostics after the initial opens and after each `didChange`, `didClose` or `didOpen`. A `didChange` supplies the full replacement text. A formatting request returns edits. The document changes only when the client sends an update.

Each line of `responses.expected` contains a server message. A reply carries the request ID. A notification has no ID. The test preserves message and array order and sorts JSON object keys.

After the last request, the test formats every document that the client opened. It sends a formatting request for the final text of the document, which includes each `didChange`, and applies the returned edits. `view.ts.expected` contains the whole text after these edits, so a fixture needs no formatting request to show formatted source. The file contains the unchanged text if the server returns no edits, for example because its only declaration has a parse error. If the requests closed a document, the test first opens it again, with the text of its input. The test also formats the formatted text and fails if the server returns more edits.

An `*.expected` file without an input fails the test.

```sh
cargo test -p isograph_cli --lib lsp_fixtures
scripts/regenerate-lsp-fixtures.sh
git diff -- crates/isograph_cli/tests/fixtures/lsp
```

The first command checks the fixtures. The second rewrites the `*.expected` files, also those of the other fixtures, and removes those without an input. The diff shows the behavior changes.
