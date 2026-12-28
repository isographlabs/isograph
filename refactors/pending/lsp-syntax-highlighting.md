# Syntax highlighting of iso literals

This doc covers one open point: written commas. The owner does not want new token categories.

## Today

The language server's semantic tokens have two layers. The positional layer is the parser's `IsographSemanticToken`s, memoized per literal text. The schema layer is `selectable_kinds_in_literal(client, iso_literal_text)` in `crates/isograph_compiler/src/selectable_kinds.rs`, which gives each selectable name that resolves the `SelectableKind` of its selectable. `lsp_semantic_tokens_for_file` (`crates/isograph_lsp/src/file_semantic_tokens.rs`) reads both for every document, Markdown included. A selectable name whose selectable is declared with `to` has the token type `type`; every other name, including one that does not resolve, keeps its positional token.

## Written commas

A written comma has no token, so it shows the template string color of the host language. The `Comma` variant is a formatter marker with no span (`crates/isograph_parser/src/chunk.rs:143-147`). This is the open question.

## Related: the docs site

The docs site highlights code blocks with Prism (`docs-website/docusaurus.config.ts:174-177`). A hand-written Prism grammar for iso was closed in #1195 because it is a second definition of iso highlighting. The option that keeps one definition is to highlight at build time with the real parser: a remark or rehype plugin runs `parse_iso_literal` (through a wasm or napi build of `isograph_parser`, or through the `isograph` binary) and writes one span per positional token, with a class named after the LSP type. The schema layer does not apply, because the examples on a docs page use entities that are not in a project. This is a separate doc if the owner wants it.

## Open question

Written commas. Held: a written comma records `Comma` with its span and maps to `operator`, like the other punctuation. That needs the formatter's spanless `Comma` marker to become a different variant or a different list, which is the open item on the spanless `Comma` in the backlog. Alternative: leave written commas in the host's string color.
