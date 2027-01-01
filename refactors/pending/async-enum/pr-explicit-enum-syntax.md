# The parser accepts an enum that introduces a name in front of a selection set, and the name before a field

behavior-preserving addition

The token `Star` (change 1) can land alone first. It changes only the error for a `*`, from `unsupported character` to `star ('*')`. Nothing else lands alone, because the validation of this PR is the only production reader of `Selection.entries` and of `BlockEnum.form`.

## What

A block is a selection set with one or more enums in front of it. Each enum introduces one name in parentheses, and an entry `*name` before a field uses such a name: `Async(*await) Result(*catch) { *catch *await name }`. This PR makes the lexer, the parser, the AST, the formatter and the colors of the editor accept a block after the `=>` of a field declaration and as an item of a selection set, and it validates each rule that needs no type of a field. A block changes no generated type, no plan and no run-time behavior yet. A literal without `*` parses, validates and compiles as before. A `*` is an unsupported character today, so a literal with one gets another error or becomes valid. The starred form `Async*` and `Cell` in front of a selection set come with other PRs, which [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) describe.

```text
declaration = "field" … [ "=>" { enum } selection-set ]
item = selection-set | block | fn | when | field
block = enum { enum } selection-set
enum = identifier "(" "*" identifier ")"
field = [ "match" ] { entry } identifier [ type-arguments ] [ arguments ] [ directives ] [ selection-set | arms ]
entry = "*" identifier
```

- An item is a block if its first token is an identifier and the next one is a parenthesis whose first token is `*`. The parser reads each further enum by the same rule, and then the braces. The same tokens after the `=>` of a field declaration are the enums of the block of the field.
- `match` is the keyword also when a `*` follows it, as in `match *await chart { … }`. `when` keeps its rule of today.
- A line break ends a selection, so everything from an alias to the `{` of its block is on one line. At the top level of a literal, the parser consumes a line break only after the directives of a declaration and after a selection. A line break between the `=>`, the enums and the `{` of a field declaration is therefore an error, as it is between `=>` and `{` today.

Each new struct and enum of the parser has `#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]` and `#[resolve_position(parent_type = P, resolved_node = IsographResolutionNode<'a>)]`, and a comment gives its `P`. `LayerNameWrapper` also derives `Copy`, as `SelectionNameWrapper` does. `BlockEnumForm` has one variant, so that the PR for `Cell*` adds the variant for a star and changes no field of `BlockEnum`.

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
IsographResolutionNode::{Block(BlockPath<'a>), BlockEnum(BlockEnumPath<'a>), IntroducedNames(IntroducedNamesPath<'a>), LayerNameWrapper(LayerNameWrapperPath<'a>)}
#[from] IsographResolutionNode::IntroducedNameSlot(IntroducedNameSlotPath<'a>)
// crates/isograph_parser/src/selections.rs
pub struct Block { // P = SelectionItemParent<'a>
    #[resolve_field] #[parent_variant(Block)] pub enums: NonEmpty<WithSpan<BlockEnum>>,
    // `Err` when no selection set follows the enums
    #[resolve_field(ok)] #[parent_variant(Block, recursive)] pub selection_set: Result<WithSpan<SelectionSet>, ()>,
}
pub struct BlockEnum { // P = BlockEnumParent<'a>; the span is from the name to the `)`
    #[resolve_field] #[parent_variant(BlockEnum)] pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field] pub form: WithSpan<BlockEnumForm>, // the span of the parentheses
}
pub enum BlockEnumForm { Names(IntroducedNames) } // P = BlockEnumPath<'a>; `(*await)`
// P = BlockEnumPath<'a>
pub struct IntroducedNames(#[resolve_field] pub Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>);
pub struct LayerNameWrapper(pub LayerName); // P = LayerNameWrapperParent<'a>; the span contains the `*`
pub struct Selection {
    // new, the first field; in written order, so the last one is nearest to the field
    #[resolve_field] #[parent_variant(Selection)] pub entries: Vec<WithSpan<LayerNameWrapper>>,
    // name, type_arguments, arguments, directive_set and selection_set as today
}
#[derive(Debug)]
pub enum BlockEnumParent<'a> { Block(BlockPath<'a>), SelectableDeclaration(crate::SelectableDeclarationPath<'a>) }
#[derive(Debug, derive_more::From)]
pub enum LayerNameWrapperParent<'a> { #[from] IntroducedNameSlot(IntroducedNameSlotPath<'a>), Selection(SelectionPath<'a>) }
pub type BlockPath<'a> = PositionResolutionPath<&'a Block, SelectionItemParent<'a>>;
pub type BlockEnumPath<'a> = PositionResolutionPath<&'a BlockEnum, BlockEnumParent<'a>>;
pub type IntroducedNamesPath<'a> = PositionResolutionPath<&'a IntroducedNames, BlockEnumPath<'a>>;
pub type IntroducedNameSlotPath<'a> = PositionResolutionPath<&'a Slot<LayerNameWrapper, UnparsedChunkItems>, IntroducedNamesPath<'a>>;
pub type LayerNameWrapperPath<'a> = PositionResolutionPath<&'a LayerNameWrapper, LayerNameWrapperParent<'a>>;
pub(crate) fn consume_block_enums(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<BlockEnum>>;
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Result<Vec<WithSpan<LayerNameWrapper>>, Diagnostic<LiteralSpan>>;
// crates/isograph_parser/src/parse_iso_literal.rs
pub struct SelectableDeclaration {
    // new, before `selection_set`; empty without an enum
    #[resolve_field] #[parent_variant(SelectableDeclaration)] pub enums: Vec<WithSpan<BlockEnum>>,
    // the other fields as today
}
// was -> Option<WithSpan<SelectionSet>>
fn consume_arrow_and_selection_set(cursor: &mut ItemCursor<'_>) -> (Vec<WithSpan<BlockEnum>>, Option<WithSpan<SelectionSet>>);
// crates/isograph_parser/src/chunk.rs, and the new pin of `Slot`: (<LayerNameWrapper, UnparsedChunkItems>, IntroducedNamesPath<'a>)
impl ChunkedLevel { pub(crate) fn first_item(&self) -> Option<&ChunkContentItem>; }
// crates/iso_types/src/built_in.rs: "Ready" for Async, "Ok" for Result, "Some" for Option
pub fn built_in_staying_value_variant(name: EntityName) -> Option<&'static str>;
// crates/isograph_compiler/src/entity_definition.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemovableLayer {
    /// The variant holds the value that stays when a layer of the enum is
    /// removed.
    Enum(VariantName),
}
#[memo]
pub(crate) fn removable_layer<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName) -> DiagnosticResult<Option<RemovableLayer>>;
// crates/isograph_compiler/src/enclosing_enums.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FnBetween { NoFn, NestedFn } // `NestedFn` if a nested `fn` stands between the block and the selection
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnclosingEnum { pub introduced: WithSpan<LayerName>, pub fn_between: FnBetween }
pub(crate) fn enclosing_enums(selection: &SelectionPath<'_>) -> Vec<EnclosingEnum>;
// crates/isograph_compiler/src/validation/entries_before_field.rs
#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub(crate) enum EntryError {
    #[strum(to_string = "No block around this selection introduces the name `{entry}`.")]
    Unknown { entry: StringKey },
    #[strum(to_string = "A block outside of this `fn` introduces `{entry}`. A nested `fn` cannot use a name of a block around it.")]
    OutsideFn { entry: StringKey },
}
pub(crate) fn entry_errors(parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
// crates/isograph_compiler/src/validation.rs
fn check_block_enums<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, enums: impl Iterator<Item = &'a WithSpan<BlockEnum>>, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

The errors of the parser have the form `Expected …, found ….` of today, and no `Expectation` is new.

- `later: Async(*await)` and `field Pet.Card => Async(*await)` give `Expected a selection set, like '{ name }' or '{}', found nothing more.` A line break after the enum of the field declaration gives the same text with `found line break.`
- `later: Async(*) { name }` gives `Expected identifier (e.g. 'x' or 'Foo'), found nothing more.`
- `*42 name` gives `Expected identifier (e.g. 'x' or 'Foo'), found number (e.g. '42' or '3.14').`
- `later: Async(*await now) { name }` gives `Expected a comma, a line break, or ')', found identifier (e.g. 'x' or 'Foo').`
- `later: Async(*await, now) { name }` gives `Expected star ('*'), found identifier (e.g. 'x' or 'Foo').`
- `*await` without a field gives `Expected a selection, found nothing more.`
- A `*` in any other place gets the error of an unexpected token there. `pets(first: *)` gives `Expected a value, found star ('*').`

The validation reports an error about an enum at its name, and an error about an entry at the entry. `entry` is the text of the entry with its star.

- `later: Acess(*await) { name }` gives ``Entity `Acess` is not defined.``
- `later: Stay(*home) { name }` gives `` `Stay` cannot stand in front of a selection set. Only `Async`, `Result` and `Option` can.``
- `later: Async(*await, *now) { name }` gives ``The parentheses after an enum of a block hold exactly one name, as in `(*await)`.``
- `Async(*await) { name }` without an alias gives ``This selection needs an alias, like `details: ...`.``
- `=> Async(*await) { *awiat name }` gives `EntryError::Unknown`, and `=> Async(*await) { load: fn() => { *await name } }` gives `EntryError::OutsideFn`.

`removable_layer` returns one fact for one entity. The fact is whether a block can remove a layer of it, and for an enum which variant holds the value that stays. It reads `entity_definition` as `id_member` does, and returns `Enum` if the body is an enum and `built_in_staying_value_variant` has a variant for the name, and `None` otherwise. A key or a variant that did not parse does not change its answer.

```tsx
// Pet.nicknames: Async<Result<Array<String>>>, Pet.favoritePhrase: Async<Result<Option<String>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *catch *await nicknames
    *catch *awiat favoritePhrase
  }
`)(({ data }) => …);
```

1. The lexer gives each `*` the kind `Star`. `consume_arrow_and_selection_set` returns two `BlockEnum`s, `Async` with `Names` of `await` and `Result` with `Names` of `catch`, and the selection set. `parse_field` puts the entries `catch` and `await` into the `Selection` of `nicknames`, and `catch` and `awiat` into the one of `favoritePhrase`.
2. `iso_literal_validation_errors(db, literal)` calls `selectable_declaration_errors`. `check_block_enums` asks `removable_layer` for `Async` and for `Result`, gets `Enum(Ready)` and `Enum(Ok)`, and reports nothing.
3. `entry_errors` visits the two selections. For each, `enclosing_enums` returns `await` and `catch`, both with `NoFn`. No item introduces `awiat`, so the author gets one error at `*awiat`: ``No block around this selection introduces the name `*awiat`.``
4. With `*await` in its place, the author gets no error. `reader_item` reads no enum and no entry, so the generated files are those of the literal without them, and `data` still holds each `Async` and each `Result`.

## Why

[enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) lets a reader say in its declaration which layers of a field it does not handle itself. The explicit form is the minimum of [enum-block-prs.md](./enum-block-prs.md), and each later PR of track B reads the AST of this PR. PR 2 checks an entry against the type of its field, and PR 5 writes the type of a block and calls `removeLayers`. This PR changes no type and no plan, so the syntax, the formatter and the editor can be reviewed on their own.

## Changes

The line numbers are those of commit 5d038e111a on `i2`.

1. [token_kind.rs](../../../crates/isograph_parser/src/token_kind.rs#L71-L72) and [non_bracket_token.rs](../../../crates/isograph_parser/src/non_bracket_token.rs#L31-L32) get `Star` after `Comma`, and the `From` of the second file gets its arm after line 133. In [semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L138-L144), `leftover_token` gives `Star` the token `Content`. In [tokenize.rs](../../../crates/isograph_parser/src/tokenize.rs#L77-L90), the text of the test gets a `*` and its list gets `Star`.
2. [semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L14-L38) gets `Star` and `LayerName`. In the layouts (lines 50 to 72), `LayerName(_)` joins `Colon`, and `Star` joins the list of `Plain`. [string_key_types.rs](../../../crates/common_lang_types/src/string_key_types.rs#L28) gets `LayerName` after `SelectionName`.
3. [chunk.rs](../../../crates/isograph_parser/src/chunk.rs#L121): `first_item` returns the first item of the first chunk, because `Chunk.contents` is private (lines 44 to 50). `UnparsedChunkItemsParent` (lines 174 to 202) gets its two variants, and the pins of `Slot` (lines 211 to 225) get the new one.
4. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L75-L83) gets the types, the parent enums and the paths of "What". `SelectionItem` gets `Block`, `Selection` (lines 160 to 178) gets `entries`, and `SelectionSetParent` (lines 266 to 272) gets `Block`. [isograph_resolution_node.rs](../../../crates/isograph_parser/src/isograph_resolution_node.rs#L22-L108) gets the five variants, and [lib.rs](../../../crates/isograph_parser/src/lib.rs#L63-L82) exports each new public type and path.
5. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L425-L453): `parse_selection_item` calls `consume_block_enums` first. With an enum, it returns a `Block` with the result of `consume_selection_set`, and reports `Expectation::SelectionSet` with `report_error` if no set follows, as the arm of `when` does. `consume_block_enums` consumes nothing unless the next item is an identifier and the one after it is a parenthesis whose `first_item` is a `Star`. It records the identifier as `Type(Reference)` and reads the parentheses with `consume_list_if`, as `consume_wrapped_type` does ([types.rs](../../../crates/isograph_parser/src/types.rs#L268-L274)). An item of that list is a `Star` and an identifier, which is recorded as `LayerName(Declaration)`.
6. [selections.rs](../../../crates/isograph_parser/src/selections.rs#L487-L508): `parse_field` consumes `match` also when the token after it is a `Star`, and then calls `consume_layer_entries`. That function reads a `Star` and an identifier, recorded as `LayerName(Reference)`, as long as the next token is a `Star`. A missing identifier is the error `Expectation::Token(Identifier)`.
7. Each `match` on a `SelectionItem` in [selections.rs](../../../crates/isograph_parser/src/selections.rs#L37-L49) gets an arm for `Block` that does what the arm for `SelectionSet` does, with the selection set of the block, and nothing if the set is `Err`. The places are lines 37 to 49, 86 to 103, 105 to 115, 117 to 124, 126 to 132 and 142 to 158.
8. [parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L600-L611): `consume_arrow_and_selection_set` calls `consume_block_enums` after `require_arrow` and returns the pair, and `parse_selectable_declaration` (line 585) stores both. `SelectableDeclaration` (lines 110 to 134) gets `enums`, and `EntityNameWrapperParent` (lines 151 to 154) gets `BlockEnum`. `outer_group` (lines 84 to 102) is `Group::Block` for a `Block` with a selection set and `Group::Compact` without one, and `nested_parameters` (lines 244 to 248) has `None` for a `Block`.
9. [built_in.rs](../../../crates/iso_types/src/built_in.rs#L23-L38) gets `built_in_staying_value_variant` after `OpaqueBuiltIn`, and [lib.rs](../../../crates/iso_types/src/lib.rs#L12-L14) exports it. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L362-L384) gets `RemovableLayer` and `removable_layer` after `id_member`. An entity that is not defined is `unknown_entity_diagnostic`, as in line 370.
10. The PR adds `crates/isograph_compiler/src/enclosing_enums.rs`, with `mod enclosing_enums;` in [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L7-L8). `enclosing_enums` follows the parents of the path, as `declaration_around_item` does ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L328-L346)). It returns the enums of every block around the selection, those of the nearest block first, the enums of one block in written order, and the `enums` of the field declaration last. Each enum that it finds after a `SelectionItemParent::Loadable` has `NestedFn`. An enum gives one item for each name in its parentheses that parsed.
11. The PR adds `crates/isograph_compiler/src/validation/entries_before_field.rs`, with its `mod` in [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1-L5). `entry_errors` visits each path with `parsed.for_each_path`, as `undeclared_variable_errors` does (lines 460 to 475). For a `Selection` with an entry, it calls `enclosing_enums` once. For each entry, it takes the first item with the name of the entry and `NoFn`. Without such an item, it reports `OutsideFn` at `LiteralSpan(entry.location)` if an item with `NestedFn` has the name, and `Unknown` otherwise. `loadable_errors` (line 280) and `selectable_declaration_errors` (line 738) call it after `undeclared_variable_errors`.
12. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909) gets `check_block_enums`. For each enum, it reports the error of `removable_layer`, or the message for `Stay` if the memo returns `None`. It reports the message for the parentheses if `every_item` of the names is `Some` with another length than 1, as `check_wrapper` does ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)). `check_names_in_item` calls it in its arm for `Block` and then calls `check_names_in_set`, and `selectable_declaration_errors` calls it for `declaration.enums` before line 735. The other arms for `Block` are in `repeated_name_errors` (lines 836 to 841), `selected_set` (lines 935 to 943) and `validate_item` (lines 981 to 1028).
13. The compiler gets its other arms. In [field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L525-L526), `reader_item` makes a `ReaderSelectionItem::SelectionSet` of the set of a block, and `unparsed_selection` if the set is `Err`. In [selectable_for_path.rs](../../../crates/isograph_compiler/src/selectable_for_path.rs#L263), `SelectionSetParent::Block` returns `item_record` of the parent of the block, and in [type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L341) it returns `declaration_around_item` of that parent. In [project_graph.rs](../../../crates/isograph_compiler/src/project_graph.rs#L193-L196), `Block` joins the arm of line 195, and `SelectionSetParent::Block` (lines 267 to 276) does what `Item` does.
14. The language server changes in these places. In [semantic_tokens.rs](../../../crates/isograph_lsp/src/semantic_tokens.rs#L322-L365), `Star` joins the arm of `Operator`, and `LayerName(role)` is `(LspTokenType::Parameter, declaration_modifiers(role))`. The test of line 996 gets `Star` and both roles of `LayerName`. In [reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L91), the condition of line 87 also holds for `EntityNameWrapperParent::BlockEnum`, so that go to definition, references and rename treat the enum as a use of its type. In [definition.rs](../../../crates/isograph_lsp/src/definition.rs#L44-L49), `BlockEnum` is `None` in line 48, and `Block` joins `SelectionSet` in line 111, as in [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L79) and [references.rs](../../../crates/isograph_lsp/src/references.rs#L92). The five new nodes join the lists of `None` in [hover.rs](../../../crates/isograph_lsp/src/hover.rs#L204-L259) and [completion.rs](../../../crates/isograph_lsp/src/completion.rs#L125-L186).
15. [PetCard.tsx](../../../demos/pets/src/PetCard.tsx#L4-L11) and [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9) get the literals of "Tests and demo". `target/debug/isograph compile --config demos/pets/isograph.config.json` changes no generated file, because an overload of `iso` holds only `field Pet.PetCard` ([iso.ts](../../../demos/pets/src/__isograph/iso.ts#L14)).
16. The fixtures change. [view.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/parse-errors-in-selections/view.ts.input) gets one literal for each error of the parser above. [main.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/format-selection-items/main.ts.input) gets one literal without spaces that has a block after `=>`, a block after an alias, a `match` with an entry and an enum with two names. `scripts/regenerate-lsp-fixtures.sh` then writes `responses.expected` and the `*.expected` files of both folders.
17. In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L361-L371), the struct gets `enums: Vec<WithSpan<BlockEnum>>` before `selection_set`, and one sentence after line 384 says what it holds. No guide page changes, because a block changes nothing for an author before PR 5 of track B. [syntax-highlighting.md](../../../docs-website/docs/syntax-highlighting.md) stays, because no kind of `prismTypes` is new.
18. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line under "Compiler and language server", after the line about a chain of `fn() =>`: "The enums in front of a selection set are formatted on one line, however many they are, and a `(*name)` that crosses column 80 is printed on three lines. `crates/isograph_parser/src/layout.rs:34`". The PR deletes no line.

## Tests and demo

- `punctuation_and_sigils_are_their_kinds` asserts that `*` is the token `Star`.
- A test in `selections.rs` asserts that `later: Async(*await) { *await name }` is a `Block` with the enum `Async`, the name `await` and a field with the entry `await`, and that its tokens are `Type`, `Star`, `LayerName(Declaration)`, `Star`, `LayerName(Reference)` and `FieldName`. A second test asserts that `match *await chart { _ => {} }` has the keyword `match` and a field `chart` with one entry.
- A test in `parse_iso_literal.rs` asserts that `field Pet.Card => Async(*await) { name }` has one item in `enums`, and that a position on `await` resolves to a `LayerNameWrapper` whose path leads to that `BlockEnum`.
- The fixture `parse-errors-in-selections` shows each error of the parser with its range. The fixture `format-selection-items` shows that the formatter prints `=> Async(*await) Result(*catch) {`, `later: Async(*await) {`, `*catch *await name`, `match *await chart` and `(*await, *now)`.
- The new `crates/isograph_compiler/src/iso_type_tests/enum_blocks.rs`, with `mod enum_blocks;` in [mod.rs](../../../crates/isograph_compiler/src/iso_type_tests/mod.rs#L1-L7), has one test for each of the six errors of the validation, with its message and the text at its span, and one test that asserts no error for the example with `*await`.
- A test in `entity_definition.rs` asserts that `removable_layer` returns `Ready` for `Async`, because no reader of this PR uses the variant.

```tsx
// demos/pets/src/PetCard.tsx, before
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
  field Pet.PetCard => Async(*await) Result(*catch) {
    id
    *catch *await name
    *catch *await age
    *catch *await tagline
  }
`)(({ data }) => …);
```

`PetDetails` changes in the same way. Its first line becomes `field Pet.PetDetails => Async(*await) Result(*catch) {`, and its fields become `*catch *await nicknames` and `*catch *await favoritePhrase`, with the types of the example in "What". Nothing is written for the `Option` of `favoritePhrase`. The demo cannot show what a block does at this point. Both components still call `useCell` on each field and handle `Async.Pending` and `Result.Err` themselves, and they keep doing so until PR 5 of track B. The two declarations show only that the compiler, the formatter check of CI and the editor accept the syntax. `HomePage` and `PetPage` handle each layer with a `match` and stay as they are, and `demos/presidents` does not change.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`. After these commands, `git status` shows no file that the commit does not contain.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter @isograph/prism test
pnpm run lint --deny-warnings && pnpm run format-prettier && ./scripts/check-file-names.sh
```

## Depends on

- It depends on no PR that is not on `i2`. `Async`, `Result` and `Option` are enums of [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso) since commits 3a956dd2a4 and 55f1802aff, and each field of the GraphQL plugin is an `Async<Result<…>>` since commit 11962750b3.
- The PR for `Cell*` adds a variant to `BlockEnumForm`, so it lands after this PR.

## Approval

The owner approves it, because it grows the iso syntax. A subagent that did not write the PR reviews it first. It changes no core library. `crates/resolve_position` and `crates/resolve_position_macros` stay as they are, because the derive already accepts `Vec`, `NonEmpty` and a `Result` with `ok` ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L744)), and each new variant of an enum with the derive has exactly one unnamed field (lines 350 to 367).

## Decisions needed before the build

- Can a block stand after the `=>` of a `fn`? This is item 1 of "Not decided" in [enum-block-syntax.md](./enum-block-syntax.md#not-decided), and it blocks the PR.
  - It can. The list of changes builds this option, because `parse_fn` calls `parse_selection_item`. What a call of such a `fn` returns has to be decided before PR 5 of track B.
  - It is an error in this PR. Then `check_names_in_item` reports it at the first enum in its arm for `Loadable`, and `loadable_errors` does the same for a top-level `fn`. The owner gives the message, and changes 12 and 16 get one case more.
- Which demo gets a block? `AGENTS.md` puts everything that is not about the GraphQL plugin into `demos/presidents`, and the planning doc writes the block into `demos/pets`. This question blocks change 15 only.
  - The block goes into `demos/pets`, as this file has it.
  - The block goes into `demos/presidents`. Its only fields with layers that no `match` handles are `funFact` and `birthplace` in [RevealFunFact.tsx](../../../demos/presidents/src/application/components/RevealFunFact.tsx#L15-L19), inside a nested `fn`. They can get entries only with the first option of the question above, as `loadFacts: fn() => Async(*await) Result(*catch) { name, *catch *await funFact, *catch *await birthplace }`.
- Does this PR write the entries into the demo before the fields of the GraphQL plugin get `Cell`? This question blocks change 15 only. The order of the PRs leaves one case. The PR for `Cell*` needs `BlockEnumForm`, so it lands after this PR, and the GraphQL plugin declares `Cell` only once `Cell*` works ([cell-in-the-type-after-to.md](./cell-in-the-type-after-to.md#decisions-needed-before-the-build)). Each field of change 15 is therefore an `Async<Result<…>>` when this PR lands, and its ten entries are valid. Once such a field is a `Cell<Async<Result<…>>>`, the same entries are valid only if `Cell*` stands in front, as in `=> Cell* Async(*await) Result(*catch) {`. This PR reads no type, so it reports no error in either state.
  - This PR writes the entries. The PR that gives the fields `Cell` then writes `Cell*` in front of `PetCard` and `PetDetails`, as it does for each reader with a `match`. The enums and the entries of this PR stay as written, so this option needs no rewrite of them.
  - This PR changes no demo declaration, and the PR that gives the fields `Cell` writes each whole line once. Then change 15 moves to that PR, and this PR has no demo change, although `AGENTS.md` asks for the demo change in the PR that brings the syntax.
- Is `_` a name that an enum can introduce? This file builds the first option, as the planning doc does.
  - It is an ordinary name now, so `Async(*_) { *_ name }` has no error, and the PR for `*_` later makes `Async(*_)` an error.
  - This PR rejects it. Then `check_block_enums` reports an error at the name, whose message the owner gives, an entry `*_` is `Unknown`, and change 12 and the tests get one case more.
- Items 2 to 6 of the planning doc do not block, and this file builds these options. The first item of `enclosing_enums` counts if two enums introduce one name. A line break between the enums of a field declaration is the error of today. The declarations with a `match` stay as they are. An introduced name has the LSP type `parameter`. The three pairs of `built_in_staying_value_variant` are in `built_in.rs`.
- The payload of `RemovableLayer::Enum` has its first production reader in PR 5 of track B. This file builds it as the planning doc has it.
