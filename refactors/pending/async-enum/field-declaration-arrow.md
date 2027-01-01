# A field declaration has `=>` before its selection set

This PR puts `=>` between the head of a field declaration and its selection set, on every field that has a selection set. It is the first PR in [async-enum-prs.md](./async-enum-prs.md). It changes the iso syntax, so the owner approves it.

## The syntax

The head of a declaration is everything before the selection set: the keyword `field`, the parent type, the name, the parameters, the `to` with its type, and the directives. Today the braces follow the head directly ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L35-L42)):

```ts
export const yearsInOffice = iso(`
  field Term.yearsInOffice to String @description(
    "Washington’s term reads 1789–1797. Garfield’s reads 1881."
  ) {
    start
    end
  }
`)(({ data }) => …);
```

After the PR, the `=>` stands after the directives:

```ts
export const yearsInOffice = iso(`
  field Term.yearsInOffice to String @description(
    "Washington’s term reads 1789–1797. Garfield’s reads 1881."
  ) => {
    start
    end
  }
`)(({ data }) => …);
```

- A field without a selection set, such as `field Name.asString to String`, has no `=>` and does not change.
- A `fn` has this form already, as in `fn(id: PetId) => { name }` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L536-L566)). After the PR, a `field` and a `fn` have the same form between the head and the selection set.
- A selection set in braces follows the `=>` of a `field`. A `fn` accepts every selection in that place.
- The form without `=>` is a parse error.

## The parser

`parse_selectable_declaration` reads the selection set directly after the directives today ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L584-L585)). After the PR it calls one new function in that place.

```rust
// crates/isograph_parser/src/parse_iso_literal.rs
fn consume_arrow_and_selection_set(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<SelectionSet>>;
```

- If `=>` follows the head, the function consumes it and records it as `IsographSemanticToken::Arrow`. If no selection set follows the `=>`, it reports an error and returns `None`.
- If braces follow the head without `=>`, the function reports the missing `=>` with `require_arrow` and still reads the selection set. A match arm without its `=>` is read in the same way today, so that the editor features work inside the braces ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L369-L388), [the test](../../../crates/isograph_parser/src/selections.rs#L771-L787)).
- Otherwise the function consumes nothing and returns `None`.

`SelectableDeclaration` does not change ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L108-L134)). Its `selection_set` stays an `Option<WithSpan<SelectionSet>>`, and no node holds the `=>`, as no node holds the `=>` of a `fn` or of a match arm.

## The errors

Both errors have the form `Expected …, found ….` of the parser ([parse_error.rs](../../../crates/isograph_parser/src/parse_error.rs#L5-L10)).

```text
field Term.yearsInOffice to String { start, end }
Expected arrow ('=>'), found a group opened by '{'.

field Term.yearsInOffice to String =>
Expected a selection set, like '{ name }' or '{}', found nothing more.
```

- The first error is at the braces, from the `{` to the `}`, because an error of this form is at the item that was found ([chunk_stream.rs](../../../crates/isograph_parser/src/chunk_stream.rs#L99-L105)). It is the only error for the missing `=>`.
- The second error uses `Expectation::SelectionSet`, which a `when` without a selection set uses today ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L442-L444)).

## What follows

- The formatter needs no change. It prints the recorded tokens, each with the layout of its kind ([format_iso_literal.rs](../../../crates/isograph_parser/src/format_iso_literal.rs#L126-L136)), and an `Arrow` has a space on each side ([semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L50-L51)). It prints `field Term.Card => {`.
- The formatter does not format a literal with a parse error ([format.rs](../../../crates/isograph_cli/src/format.rs#L147-L158)). `isograph format` therefore leaves a declaration without `=>` as it is and prints the error.
- `unique_declaration` changes. Two quick fixes ask it whether the head of a declaration parsed. It parses the text before the selection set as a literal of its own and accepts it if that parse has no error ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L160-L168)). After the PR this text ends with `=>`, which is an error without a selection set. The function then reads the parse of the whole literal and accepts the head if no error starts before the selection set. Its signature stays the same.
- Nothing else reads the text between the head and the braces. The other features of the language server resolve a position to a node of the parse, the SWC plugin and the Babel plugin read a literal only up to the name of the field ([keyword.rs](../../../crates/iso_calls/src/keyword.rs#L15-L21)), a plugin returns a `Field` without a selection set ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L558-L562)), and a field in a `.iso` file is an error today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L261-L263)).

## The files

The counts are from a search for `field` declarations with braces and can be off by a few.

- `crates/isograph_parser/src/parse_iso_literal.rs` and `crates/isograph_compiler/src/validation.rs`.
- The Rust tests that contain a declaration with a selection set: about 770 declarations in 54 files. These are 23 files of `isograph_compiler`, 11 of `isograph_lsp`, 9 of `isograph_cli/src`, 5 of `isograph_parser`, 2 of `graphql_plugin`, and one each of `isograph_extract_typescript`, `typescript_artifacts`, `swc_isograph_plugin` and `resolve_position`. A test of the parser that lists the tokens of a declaration gets `(Arrow, "=>")`. A test that expects a column after the head, on the line of the head, expects a column that is three higher.
- `crates/isograph_cli/tests/fixtures`: 299 files. 193 of them are inputs, namely 85 files of `lsp` and 108 source files of the projects in `compile`, `format` and `plugin`. A request in an input of `lsp` with a position after the head, on the line of the head, gets a column that is three higher. The other 106 are `*.expected` files, and `scripts/regenerate-lsp-fixtures.sh` writes them.
- `demos/pets/src`: `HomePage.tsx`, `PetCard.tsx`, `PetDetails.tsx` and `PetPage.tsx`. `demos/presidents/src`: 18 declarations in 15 files. The tests of the demos contain no declaration with a selection set.
- `libs/isograph-babel-plugin/BabelPluginIsograph.test.js`, `libs/isograph-swc-plugin/__test__/wasm.test.ts` and `libs/isograph-ts-plugin/index.test.js`.
- 23 pages under `docs-website/docs` with 67 declarations, and the sentence "The braces after the name are its selection set." in `index.md`. Also `docs-website/src/pages/_petCard.mdx`, `docs-website/blog/2026-12-03-building-the-worlds-fastest-signals-library/index.md`, `README.md` and the example `field Pet.Card { name }` in `AGENTS.md`.
- The 21 other design docs in `refactors/pending` that show a declaration with a selection set.

## Not decided

- It is not decided where a line break can stand. Today a line break can stand between the head and the `{` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L613-L619)). A `fn` accepts no line break before its `=>` and none between the `=>` and the selection ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L531-L559)). If the new function only adds the `=>` to what the parser does today, a line break can stand before the `=>` of a `field` and not after it.
- It is not decided whether the PR rewrites the 112 docs in `refactors/past` that show a declaration with a selection set, and the four posts in `docs-website/blog` about the releases 0.1.0, 0.2.0 and 0.5.0.
