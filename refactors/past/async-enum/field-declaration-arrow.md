# A field declaration has `=>` before its selection set

This PR puts `=>` between the head of a field declaration and its selection set, on every field that has a selection set. It is the first PR in [async-enum-prs.md](../../pending/async-enum/async-enum-prs.md). It changes the iso syntax.

## The syntax

The head of a declaration is everything before the selection set: the keyword `field`, the parent type, the name, the parameters, the `to` with its type, and the directives. Before the PR, the braces followed the head directly:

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

After the PR, the `=>` stands after the directives ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L43-L50)):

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
- A line break can stand before the `=>` and not after it. Before the PR, a line break could stand before the `{`, and the parser still skips line breaks only in that place.

## The parser

`parse_selectable_declaration` read the selection set directly after the directives. After the PR it calls one new function in that place ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L600-L612)).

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
- The second error uses `Expectation::SelectionSet`, which a `when` without a selection set uses too ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L442-L444)).
- A line break after the `=>` gives two errors: `Expected a selection set, like '{ name }' or '{}', found line break.` at the line break, and `Expected the end of the declaration, found a group opened by '{'.` at the braces.

## What follows

- The formatter needs no change. It prints the recorded tokens, each with the layout of its kind ([format_iso_literal.rs](../../../crates/isograph_parser/src/format_iso_literal.rs#L126-L136)), and an `Arrow` has a space on each side ([semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L50-L51)). It prints `field Term.Card => {`.
- The formatter does not format a literal with a parse error ([format.rs](../../../crates/isograph_cli/src/format.rs#L147-L158)). `isograph format` therefore leaves a declaration without `=>` as it is and prints the error.
- `unique_declaration` changes. Two quick fixes ask it whether the head of a declaration parsed. Before the PR, it parsed the text before the selection set as a literal of its own and accepted it if that parse had no error. After the PR this text ends with `=>`, which is an error without a selection set. The function then reads the parse of the whole literal and accepts the head if every error starts inside the selection set ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L160-L168)). Its signature stays the same.
- Nothing else reads the text between the head and the braces. The other features of the language server resolve a position to a node of the parse, the SWC plugin and the Babel plugin read a literal only up to the name of the field ([keyword.rs](../../../crates/iso_calls/src/keyword.rs#L15-L21)), a plugin returns a `Field` without a selection set ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L558-L562)), and a field in a `.iso` file is an error today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L261-L263)).

## The files

- `crates/isograph_parser/src/parse_iso_literal.rs` and `crates/isograph_compiler/src/validation.rs`.
- The Rust tests that contain a declaration with a selection set. They are in `isograph_compiler`, `isograph_lsp`, `isograph_cli/src`, `isograph_parser`, `graphql_plugin`, `isograph_extract_typescript`, `typescript_artifacts`, `swc_isograph_plugin` and `resolve_position`. A test of the parser that lists the tokens of a declaration gets `(Arrow, "=>")`. A test that expects a column after the head, on the line of the head, expects a column that is three higher.
- `crates/isograph_cli/tests/fixtures`. The inputs are files of `lsp` and source files of the projects in `compile`, `format` and `plugin`. A request in an input of `lsp` with a position after the head, on the line of the head, gets a column that is three higher. `scripts/regenerate-lsp-fixtures.sh` writes the `*.expected` files.
- `HomePage.tsx`, `PetCard.tsx`, `PetDetails.tsx` and `PetPage.tsx` in `demos/pets/src`, and the files of `demos/presidents/src` with such a declaration. The tests of the demos contain no declaration with a selection set.
- `libs/isograph-babel-plugin/BabelPluginIsograph.test.js`, `libs/isograph-swc-plugin/__test__/wasm.test.ts` and `libs/isograph-ts-plugin/index.test.js`.
- The pages under `docs-website/docs` that show a declaration with a selection set, and the sentence "The braces after the name are its selection set." in `index.md`. Also `docs-website/src/pages/_petCard.mdx`, `docs-website/blog/2026-12-03-building-the-worlds-fastest-signals-library/index.md`, `README.md` and the example `field Pet.Card { name }` in `AGENTS.md`.
- The other design docs in `refactors/pending` that show a declaration with a selection set.
- The docs in `refactors/past` and the posts in `docs-website/blog` about the releases 0.1.0, 0.2.0 and 0.5.0 stay as they are.
