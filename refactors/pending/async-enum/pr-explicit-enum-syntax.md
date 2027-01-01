# The parser accepts `Cell*` and `Cell(*live)` in front of a selection set and `*live` before a field, and nothing reads them yet

behavior-preserving addition

The token `Star` (change 1) can land alone first. It changes only the error for a `*`, from `unsupported character` to `star ('*')`.

## What

This PR adds three forms to the iso syntax. The compiler produces the same reader items, types and plans with them as without them.

- A starred enum stands in front of a selection set, as in `Cell* { … }`.
- An enum that introduces a name stands in front of a selection set, as in `Cell(*live) { … }`.
- An entry stands before a field. It is an introduced name, as in `*live name`, or `*_`.

A block is a selection set with one or more enums in front of it. It stands after the `=>` of a field declaration and after an alias in a selection set. The parser does not resolve the identifier of an enum, so `Foo* { name }` parses, and this file calls the identifier an enum whatever it is, as the types do. Every check that resolves a name or reads a type is in [pr-entry-validation.md](./pr-entry-validation.md). [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, with [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) for `Cell` and [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) for `*_`. A literal without `*` parses, validates and compiles as before. A `*` is an unsupported character today, so a literal with one gets another error or becomes valid.

```text
declaration = "field" … [ "=>" { enum } selection-set ]
item = selection-set | block | fn | when | field
block = enum { enum } selection-set
enum = identifier "*" | identifier "(" "*" identifier ")"
field = [ "match" ] { entry } identifier [ type-arguments ] [ arguments ] [ directives ] [ selection-set | arms ]
entry = "*" identifier
```

- An item is a block if its first token is an identifier and the next one is `*`, or a parenthesis whose first token is `*`. The parser reads each further enum by the same rule, and then the braces. The same tokens after the `=>` of a field declaration are the enums of the block of the field. The lexer drops spaces, so `Async *` is `Async*`.
- `match` before a `*` is the keyword, as in `match *await chart { … }`, and the parser never reads it as a starred enum. `when` keeps its rule of today.
- The lexer reads `_` as an identifier, so the grammar has no rule for `*_`. The parser stores it as `LayerEntry::Stays`.
- The parser reads every group of brackets as a list of chunks, and the validation checks the length where exactly one item is required, as for `WrappedType` ([types.rs](../../../crates/isograph_parser/src/types.rs#L48-L53), [declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)). The parentheses of an enum are read in the same way, so `Async(*await, *now)` parses, and PR 2 reports it.
- A line break ends a selection, so everything from an alias to the `{` of its block is on one line. At the top level of a literal, the parser consumes a line break only after the directives of a declaration and after a selection. A line break between the `=>`, the enums and the `{` of a field declaration is therefore an error, as it is between `=>` and `{` today.

Each new struct and enum of the parser has `#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]` and `#[resolve_position(parent_type = P, resolved_node = IsographResolutionNode<'a>)]`, and a comment gives its `P`. `LayerNameWrapper` also derives `Copy`, as `SelectionNameWrapper` does. The derive rejects a variant of an enum that does not have exactly one unnamed field ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L350-L367)). `Starred` and `Stays` are therefore unit structs, as `Wildcard` is for `ArmPattern::Wildcard` ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L225-L234)).

```rust
// crates/common_lang_types/src/string_key_types.rs
string_key_newtype!(LayerName);
// crates/isograph_parser/src: the new variants
IsographLangTokenKind::Star // #[token("*")]
NonBracketTokenKind::Star // #[display("star ('*')")]
IsographSemanticToken::{Star, LayerName(DeclarationOrReference)} // the layouts Plain and SpaceAfter
SelectionItem::Block(Block)
SelectionSetParent::Block(PathLink<'a, BlockPath<'a>>)
EntityNameWrapperParent::BlockEnum(BlockEnumPath<'a>)
UnparsedChunkItemsParent::{IntroducedNames(IntroducedNamesPath<'a>), IntroducedNameSlot(IntroducedNameSlotPath<'a>)}
IsographResolutionNode::{Block(BlockPath<'a>), BlockEnum(BlockEnumPath<'a>), Starred(StarredPath<'a>), IntroducedNames(IntroducedNamesPath<'a>), LayerNameWrapper(LayerNameWrapperPath<'a>), Stays(StaysPath<'a>)}
#[from] IsographResolutionNode::IntroducedNameSlot(IntroducedNameSlotPath<'a>)
// crates/isograph_parser/src/selections.rs
pub struct Block { // P = SelectionItemParent<'a>
    #[resolve_field] #[parent_variant(Block)] pub enums: NonEmpty<WithSpan<BlockEnum>>,
    // `Err` when no selection set follows the enums
    #[resolve_field(ok)] #[parent_variant(Block, recursive)] pub selection_set: Result<WithSpan<SelectionSet>, ()>,
}
pub struct BlockEnum { // P = BlockEnumParent<'a>; the span is from the name to the `*` or the `)`
    #[resolve_field] #[parent_variant(BlockEnum)] pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field] pub form: WithSpan<BlockEnumForm>, // the span of the `*` or of the parentheses
}
// `Cell*` and `Cell(*live)`; P = BlockEnumPath<'a> for the enum and for both of its payloads
pub enum BlockEnumForm { Starred(Starred), Names(IntroducedNames) }
pub struct Starred;
pub struct IntroducedNames(#[resolve_field] pub Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>);
pub struct LayerNameWrapper(pub LayerName); // P = LayerNameWrapperParent<'a>; the span contains the `*`
// `*live` and `*_`; P = SelectionPath<'a> for the enum and for `Stays`; the span contains the `*`
pub enum LayerEntry { Name(#[parent_variant(Selection)] LayerNameWrapper), Stays(Stays) }
pub struct Stays;
pub struct Selection {
    // new, the first field; in written order, so the last one is nearest to the field
    #[resolve_field] pub entries: Vec<WithSpan<LayerEntry>>,
    // name, type_arguments, arguments, directive_set and selection_set as today
}
#[derive(Debug)]
pub enum BlockEnumParent<'a> { Block(BlockPath<'a>), SelectableDeclaration(crate::SelectableDeclarationPath<'a>) }
#[derive(Debug, derive_more::From)]
pub enum LayerNameWrapperParent<'a> { #[from] IntroducedNameSlot(IntroducedNameSlotPath<'a>), Selection(SelectionPath<'a>) }
pub type BlockPath<'a> = PositionResolutionPath<&'a Block, SelectionItemParent<'a>>;
pub type BlockEnumPath<'a> = PositionResolutionPath<&'a BlockEnum, BlockEnumParent<'a>>;
pub type StarredPath<'a> = PositionResolutionPath<&'a Starred, BlockEnumPath<'a>>;
pub type IntroducedNamesPath<'a> = PositionResolutionPath<&'a IntroducedNames, BlockEnumPath<'a>>;
pub type IntroducedNameSlotPath<'a> = PositionResolutionPath<&'a Slot<LayerNameWrapper, UnparsedChunkItems>, IntroducedNamesPath<'a>>;
pub type LayerNameWrapperPath<'a> = PositionResolutionPath<&'a LayerNameWrapper, LayerNameWrapperParent<'a>>;
pub type StaysPath<'a> = PositionResolutionPath<&'a Stays, SelectionPath<'a>>;
pub(crate) fn consume_block_enums(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<BlockEnum>>;
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Result<Vec<WithSpan<LayerEntry>>, Diagnostic<LiteralSpan>>;
// crates/isograph_parser/src/parse_iso_literal.rs
pub struct SelectableDeclaration {
    // new, before `selection_set`; empty without an enum
    #[resolve_field] #[parent_variant(SelectableDeclaration)] pub enums: Vec<WithSpan<BlockEnum>>,
    // the other fields as today
}
// was -> Option<WithSpan<SelectionSet>>
fn consume_arrow_and_selection_set(cursor: &mut ItemCursor<'_>) -> (Vec<WithSpan<BlockEnum>>, Option<WithSpan<SelectionSet>>);
// crates/isograph_parser/src/chunk.rs, and the new item of `pins` of `Slot`: (<LayerNameWrapper, UnparsedChunkItems>, IntroducedNamesPath<'a>)
impl ChunkedLevel { pub(crate) fn first_item(&self) -> Option<&ChunkContentItem>; }
```

The formatter and the semantic tokens of the language server read the tokens that the parser records while it reads the three forms, and they read no field of the AST. `reader_item` reads `Block.selection_set`. `Block.enums`, `SelectableDeclaration.enums`, `Selection.entries` and the types in them have their first production reader in PR 2, which is `check_block_enums`, `enclosing_enums` and `entry_errors`. In this PR, the `ResolvePosition` derive visits them, and each handler of the language server returns `None` for their nodes. They can be added in PR 2 instead. The parser functions of this PR would then record the tokens and return only the selection set, and PR 2 would change the return type of each.

The errors of the parser have the form `Expected …, found ….` of today, and no `Expectation` is new.

- `later: Async*`, `later: Async(*await)` and `field Pet.Card => Async*` give `Expected a selection set, like '{ name }' or '{}', found nothing more.` A line break after the enum of the field declaration gives the same text with `found line break.`
- `later: Async(*) { name }` gives `Expected identifier (e.g. 'x' or 'Foo'), found nothing more.`
- `*42 name` gives `Expected identifier (e.g. 'x' or 'Foo'), found number (e.g. '42' or '3.14').`
- `later: Async(*await now) { name }` gives `Expected a comma, a line break, or ')', found identifier (e.g. 'x' or 'Foo').`
- `later: Async(*await, now) { name }` gives `Expected star ('*'), found identifier (e.g. 'x' or 'Foo').`
- `*await` without a field gives `Expected a selection, found nothing more.`
- A `*` in any other place gets the error of an unexpected token there. `pets(first: *)` gives `Expected a value, found star ('*').`

The formatter and the colors need no code beyond the two semantic tokens and their layouts.

- With `Star` as `Plain`, `LayerName` as `SpaceAfter` and the identifier of an enum as `Type(Reference)`, the formatter prints `=> Cell* Async(*await) Result(*catch) {`, `later: Async* {`, `*catch *await name`, `*_ name` and `match *await chart`. It prints one space between two enums, between two entries and before the field, and no space between an enum and its `*`, after a `*` or inside the parentheses.
- The `_` of `*_` is recorded as `LayerName(Reference)`. The `_` of a `match` arm is a `Keyword`, which has a space on both sides, so that kind would print `* _`.
- `lsp_token` gives `Star` the type `operator` and `LayerName` the type `parameter`, with the modifier `declaration` in the parentheses. `isograph tokens` therefore returns no new kind of token, so the docs website colors the three forms, and `prismTypes` and [syntax-highlighting.md](../../../docs-website/docs/syntax-highlighting.md) stay as they are.

This is what happens to the `PetDetails` of "Tests and demo", which has `=> Async(*await) Result(*catch) {` and `*catch *await` before each of its two fields.

1. The lexer gives each `*` the kind `Star`. `consume_arrow_and_selection_set` returns two `BlockEnum`s, `Async` with `Names` of `await` and `Result` with `Names` of `catch`, and the selection set. `parse_field` puts the entries `Name(catch)` and `Name(await)` into the `Selection` of `nicknames` and into the one of `favoritePhrase`.
2. `isograph format` prints the recorded tokens, and the language server returns them as semantic tokens: `Type(Reference)`, `Parenthesis`, `Star` and `LayerName(Declaration)` for an enum, and `Star` and `LayerName(Reference)` for an entry.
3. `selectable_reader_selection_set` passes the selection set of the declaration to `reader_selection_set`, which reads no enum and no entry. The plan and the generated files of `Pet.PetDetails` are those of the literal without them, and `data` still holds each `Async` and each `Result`.

## Why

[enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) lets a reader say in its declaration which layers of a field it does not handle itself. This PR is the first of track B in [enum-block-prs.md](./enum-block-prs.md), and each later PR of the track reads its AST. PR 2 validates the enums and the entries, and PR 5 writes the type of a block and calls `removeLayers`. This PR changes no type and no plan, so the syntax, the formatter and the editor can be reviewed without the rest.

## Changes

The line numbers are those of commit 5d038e111a on `i2`. The SWC plugin and the Babel plugin read a literal only up to the name of the field ([keyword.rs](../../../crates/iso_calls/src/keyword.rs#L15-L21)), so they do not change.

1. [token_kind.rs](../../../crates/isograph_parser/src/token_kind.rs#L71-L72) and [non_bracket_token.rs](../../../crates/isograph_parser/src/non_bracket_token.rs#L31-L32) get `Star` after `Comma`, and the `From` of the second file gets its arm after line 133. In [semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L138-L144), `leftover_token` gives `Star` the token `Content`. In [tokenize.rs](../../../crates/isograph_parser/src/tokenize.rs#L77-L90), the text of the test gets a `*` and its list gets `Star`.
2. [semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L14-L38) gets `Star` and `LayerName`. In the layouts (lines 50 to 72), `LayerName(_)` joins `Colon`, and `Star` joins the list of `Plain`. [string_key_types.rs](../../../crates/common_lang_types/src/string_key_types.rs#L28) gets `LayerName` after `SelectionName`.
3. [chunk.rs](../../../crates/isograph_parser/src/chunk.rs#L121): `first_item` returns the first item of the first chunk, because `Chunk.contents` is private (lines 44 to 50). `UnparsedChunkItemsParent` (lines 174 to 202) gets its two variants, and `pins` of `Slot` (lines 211 to 225) gets the new item.
4. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L75-L83) gets the types, the parent enums and the paths of "What". `SelectionItem` gets `Block`, `Selection` (lines 160 to 178) gets `entries`, and `SelectionSetParent` (lines 266 to 272) gets `Block`. [isograph_resolution_node.rs](../../../crates/isograph_parser/src/isograph_resolution_node.rs#L22-L108) gets the seven variants, and [lib.rs](../../../crates/isograph_parser/src/lib.rs#L63-L82) exports each new public type and path.
5. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L425-L453): `parse_selection_item` calls `consume_block_enums` first. With an enum, it returns a `Block` with the result of `consume_selection_set`, and reports `Expectation::SelectionSet` with `report_error` if no set follows, as the arm of `when` does. `consume_block_enums` consumes nothing unless the next item is an identifier and the one after it is a `Star`, or a parenthesis whose `first_item` is a `Star`. It also consumes nothing at the identifier `match` before a `Star`. It records the identifier as `Type(Reference)`. A `Star` after the identifier is `Starred`. Otherwise it reads the parentheses with `consume_list_if`, as `consume_wrapped_type` does ([types.rs](../../../crates/isograph_parser/src/types.rs#L268-L274)). An item of that list is a `Star` and an identifier, which is recorded as `LayerName(Declaration)`.
6. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L487-L508): `parse_field` consumes `match` also when the token after it is a `Star`, and then calls `consume_layer_entries`. That function reads a `Star` and an identifier, recorded as `LayerName(Reference)`, as long as the next token is a `Star`. The identifier `_` is `Stays`, and every other one is `Name`. A missing identifier is the error `Expectation::Token(Identifier)`.
7. Each `match` on a `SelectionItem` in [selections.rs](../../../crates/isograph_parser/src/selections.rs#L37-L49) gets an arm for `Block` that does what the arm for `SelectionSet` does, with the selection set of the block, and nothing if the set is `Err`. The places are lines 37 to 49, 86 to 103, 105 to 115, 117 to 124, 126 to 132 and 142 to 158.
8. [parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L600-L611): `consume_arrow_and_selection_set` calls `consume_block_enums` after `require_arrow` and returns the pair, and `parse_selectable_declaration` (line 585) stores both. `SelectableDeclaration` (lines 110 to 134) gets `enums`, and `EntityNameWrapperParent` (lines 151 to 154) gets `BlockEnum`. `outer_group` (lines 84 to 102) is `Group::Block` for a `Block` with a selection set and `Group::Compact` without one, and `nested_parameters` (lines 244 to 248) has `None` for a `Block`.
9. The compiler gets an arm for `Block` in each place, and the arm does what the one for `SelectionSet` does. In [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L525-L526), `reader_item` makes a `ReaderSelectionItem::SelectionSet` of the set of a block, and `unparsed_selection` if the set is `Err`. In [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909), the places are `check_names_in_item`, `repeated_name_errors` (lines 836 to 841), `selected_set` (lines 935 to 943) and `validate_item` (lines 981 to 1028), so a block without an alias gets ``This selection needs an alias, like `details: ...`.`` (lines 918 to 923). In [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L263), `SelectionSetParent::Block` returns `item_record` of the parent of the block, and in [type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L341) it returns `declaration_around_item` of that parent. In [project_graph.rs](../../../crates/isograph_compiler/src/project_graph.rs#L193-L196), `Block` joins the arm of line 195, and `SelectionSetParent::Block` (lines 267 to 276) does what `Item` does.
10. The language server changes in these places. In [semantic_tokens.rs](../../../crates/isograph_lsp/src/semantic_tokens.rs#L322-L365), `Star` joins the arm of `Operator`, and `LayerName(role)` is `(LspTokenType::Parameter, declaration_modifiers(role))`. The test of line 996 gets `Star` and both roles of `LayerName`. In [definition.rs](../../../crates/isograph_lsp/src/definition.rs#L44-L49), `BlockEnum` is `None` in line 48, and `Block` joins `SelectionSet` in line 111, as in [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L79) and [references.rs](../../../crates/isograph_lsp/src/references.rs#L92). The seven new nodes join the lists of `None` in [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L204-L259) and [completion.rs](../../../crates/isograph_lsp/src/completion.rs#L125-L186). The arm of `EntityNameWrapper` that exists (lines 97 to 122 of `hover.rs`) shows the hover of an entity with the name of the enum, if the project has one.
11. [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L4-L11), [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9) and [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L11-L20) get the literals of "Tests and demo". No component and no generated file changes, because an overload of `iso` holds only the text up to the name of the field, such as `field Pet.PetCard` ([iso.ts](../../../demos/pets/src/__isograph/iso.ts#L14)).
12. The fixtures change. [view.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/parse-errors-in-selections/view.ts.input) gets one literal for each error of the parser above. [main.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/format-selection-items/main.ts.input) gets one literal without spaces that has a starred enum and an enum with a name after `=>`, a block after an alias, a `match` with an entry, a `*_` and an enum with two names. `scripts/regenerate-lsp-fixtures.sh` then writes `responses.expected` and the `*.expected` files of both folders.
13. [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L140-L147), the reference for the syntax, gets a section after "Enums" with the three forms, the two places of a block and one sentence that the compiler accepts them and that they change nothing yet. In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L361-L371), the struct gets `enums: Vec<WithSpan<BlockEnum>>` before `selection_set`, and one sentence after line 384 says what it holds.
14. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line under "Compiler and language server", after the line about a chain of `fn() =>`: "The enums in front of a selection set are formatted on one line, however many they are, and a `(*name)` that crosses column 80 is printed on three lines. `crates/isograph_parser/src/layout.rs:34`". The PR deletes no line.

## Tests and demo

- `punctuation_and_sigils_are_their_kinds` asserts that `*` is the token `Star`.
- A test in `selections.rs` asserts that `later: Async(*await) Cell* { *await *_ name }` is a `Block` with the enum `Async` and its name `await`, the starred enum `Cell`, and a field with the entries `Name(await)` and `Stays`. It also asserts the tokens of the two enums, which are `Type`, `Parenthesis`, `Star`, `LayerName(Declaration)`, `Parenthesis`, `Type` and `Star`. A second test asserts that `match *await chart { _ => {} }` has the keyword `match` and a field `chart` with one entry.
- A test in `parse_iso_literal.rs` asserts that `field Pet.Card => Async(*await) { name }` has one item in `enums`, and that a position on `await` resolves to a `LayerNameWrapper` whose path leads to that `BlockEnum`.
- A test in `field_declaration.rs` asserts that `selectable_reader_selection_set` returns equal values for `field Pet.Marked => Cell* Async(*await) { *await name, later: Foo* { *_ age } }` and for `field Pet.Plain => { name, later: { age } }`.
- The fixture `parse-errors-in-selections` shows each error of the parser with its range. The fixture `format-selection-items` shows what the formatter prints for the literal of change 12.

The three declarations below select fields with an `Async` and a `Result` and handle neither with a `match`. Each gets the two enums in front of that selection set, and no component changes.

```tsx
// demos/pets/src/PetCard.tsx
// Pet.id: String. Pet.name and Pet.tagline: Async<Result<String>>. Pet.age: Async<Result<Number>>.
export const PetCard = iso(`
  field Pet.PetCard => {
    id
    name
    age
    tagline
  }
`)(({ data }) => …);
// after
export const PetCard = iso(`
  field Pet.PetCard => Async* Result* {
    id
    name
    age
    tagline
  }
`)(({ data }) => …);
```

```tsx
// demos/pets/src/PetDetails.tsx
// Pet.nicknames: Async<Result<Array<String>>>. Pet.favoritePhrase: Async<Result<Option<String>>>.
export const PetDetails = iso(`
  field Pet.PetDetails => {
    nicknames
    favoritePhrase
  }
`)(({ data }) => …);
// after
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *catch *await nicknames
    *catch *await favoritePhrase
  }
`)(({ data }) => …);
```

```tsx
// demos/presidents/src/application/components/RevealFunFact.tsx
// President.name: Name. President.funFact and President.birthplace: Async<Result<String>>.
export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => {
      name
      funFact
      birthplace
    }
  }
`)(({ data, self }) => …);
// after
export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => Async(*await) Result(*catch) {
      name
      *catch *await funFact
      *catch *await birthplace
    }
  }
`)(({ data, self }) => …);
```

- In `*catch *await nicknames`, `*await` is nearest to the field and is for the `Async`, and `*catch` is for the `Result`. Nothing is written for the `Option` of `favoritePhrase`.
- `RevealFunFact` is the only declaration of `demos/presidents` that can get the syntax without a change of its component, and its block stands after the `=>` of a `fn`, which the first question of "Decisions needed before the build" decides. Every other selection of a field with layers in that demo has a `match` for each layer, or passes the cell on as the value of its own field (`PresidentRef.fetch` and `TermRef.fetch`). `FunFact` and `Birthplace` show a `Loading…` of their own today, and PR 5 of track B gives them one `Pending` for both.
- The fields of the three declarations have no `Cell` yet. PR 5 of track B gives the declared types their `Cell` and puts `Cell*` in front of the enums of each of these declarations.
- No declaration of a demo has a use for a block after an alias or for `*_`. The fixtures of change 12 have both.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`. After these commands, `git status` shows no file that the commit does not contain.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter @isograph/prism test
pnpm run lint --deny-warnings && pnpm run format-prettier && ./scripts/check-file-names.sh
```

## Depends on

It depends on no PR that is not on `i2`. PR 2 of track B reads its AST, so that PR lands after it.

## Approval

The owner approves it, because it grows the iso syntax. A subagent that did not write the PR reviews it first. It changes no core library. `crates/resolve_position` and `crates/resolve_position_macros` stay as they are, because the derive already accepts `Vec`, `NonEmpty` and a `Result` with `ok` ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L744)).

## Decisions needed before the build

### The owner decides

- Can a block stand after the `=>` of a `fn`, as in `loadFacts: fn() => Async* { name }`? This question blocks the PR.
  - It can. This file is written with this option. It needs no code, because `parse_fn` calls `parse_selection_item` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L550-L551)), and the block is stored as in the other two places. `RevealFunFact` gets its block in change 11. What a call of such a `fn` returns has to be decided before PR 5 of track B.
  - It is an error. Then `parse_fn` reads its selection without the call of `consume_block_enums` of change 5. The `*` gets the error of an unexpected token there, or a message that the owner gives, which `parse_fn` reports at the first enum. Change 12 gets one literal more. Change 11 loses `RevealFunFact`, because a block after an alias inside the braces of `loadFacts` adds a key to the value of a call and changes the component. Only `demos/pets` then has the syntax, and `demos/presidents` gets its blocks in PR 5 of track B.

### Built as written

- `match` before a `*` is the keyword `match`, so an enum with the name `match` cannot be starred in front of a selection set.
- This PR adds the AST types whose first production reader is PR 2. The other option adds them in PR 2, as "What" says.
- `PetCard` gets the starred form, and `PetDetails` and `RevealFunFact` get names and entries, so that the demos have each of the three forms. An app would write the starred form in all three.
- The declarations of the demos that handle each layer with a `match` stay as they are. The other option gives them enums that introduce names that no entry uses, and [unused-enum-name-warning.md](./unused-enum-name-warning.md) later warns about each.
- A line break between the enums of a field declaration is the error of today.
- An introduced name and an entry have the LSP type `parameter`. A type of their own needs a new entry in `LspTokenType` and in `prismTypes`.
- `isograph-rules.md` says that the three forms change nothing yet.
- The names of the new types, functions and tokens are proposals.
