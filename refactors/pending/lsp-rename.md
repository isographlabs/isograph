# Rename inside an iso literal

An editor can rename a declared entity, field, struct key, enum variant, variable or type parameter from its definition or a use. Renaming `Root.neighbor` updates `next: neighbor(number)` to `next: adjacent(number)`. The alias `next` stays unchanged. An unaliased selection exposes its new name. The developer updates TypeScript consumers such as `data.neighbor` separately.

Upstream registers go to definition in `../isograph/crates/isograph_lsp/src/server.rs:254` without a rename handler. Here `textDocument/prepareRename` returns the token range only for a unique editable declaration. `textDocument/rename` resolves the cursor again against the requesting client's current buffers, validates the new identifier and returns a single workspace edit containing the declaration and its exact references.

Both requests use the same resolution paths as find references. The compiler checks overlap between field parent types. The language server rejects ambiguous definitions, built-ins, aliases, name capture and duplicate response names. A variable or type parameter stays within its declaring literal. Markdown examples and host code are outside the edit.
