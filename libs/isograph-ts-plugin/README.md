# @isograph/ts-plugin

In the Presidents demo, Zed combines reference locations from two independent servers. Isograph resolves names inside `iso` literals. `vtsls` asks TypeScript, which treats the template as one string. Isograph cannot suppress TypeScript’s match, so the [JavaScript plugin](index.js) does that inside TypeScript’s language service. The plugin never contacts the Rust server.

In [GalleryPage.tsx](../../demos/presidents/src/application/pages/GalleryPage.tsx), place the cursor on `termNumber` in `term(termNumber)`.

- For Find All References, Isograph returns four uses and, when requested, the declaration in `Root.GalleryPage(termNumber: TermNumber)`. The plugin returns an empty list from TypeScript’s `findReferences` so the entire template does not appear as an extra match.
- For Rename, TypeScript would replace the entire template with the new name. The plugin refuses the rename in `getRenameInfo` and returns no edits from `findRenameLocations`. Isograph handles renames inside the literal when the editor sends the request to its server.
- For cursor highlighting, the plugin uses TypeScript’s scanner to return just `termNumber` from `getDocumentHighlights`. Whitespace and commas get no highlight.

The `termNumber` in the TypeScript callback below the literal is a separate binding. TypeScript handles its references, renames and highlights as usual. Isograph’s Rust server supplies the semantic tokens that color the literal, even when the cursor is elsewhere.

The plugin recognizes a template without interpolation as the first argument to `iso(...)` when `iso` is a named import from a path ending in `__isograph/iso`, `__isograph/iso.js` or `__isograph/iso.ts`. Renamed imports, local functions named `iso` and templates with `${...}` keep TypeScript’s default behavior.

The [Zed setup guide](../../zed-extension/README.md#typescript-references-and-cursor-highlights) covers installation.
