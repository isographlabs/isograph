# The parser accepts the unwraps `Type*` and `Type(*name)` and `*name` before a field, and nothing reads them yet

This PR adds three forms to the iso syntax. The compiler produces the same reader items, types and plans with them as without them. [enum-layers-in-selection-sets.md](../../pending/async-enum/enum-layers-in-selection-sets.md) says what the forms mean, also for `Cell`, and [pr-stays-entry.md](../../pending/async-enum/pr-stays-entry.md) has `*_`.

## The syntax

- A starred unwrap stands before the braces, as in `Cell* { … }`.
- An unwrap that introduces a name stands before the braces, as in `Cell(*live) { … }`.
- An entry stands before a field. It is an introduced name, as in `*live name`, or `*_`.

A selection set can have one or more unwraps. They stand in three places: after the `=>` of a field declaration, after the `=>` of a `fn`, and after an alias in a selection set.

```text
declaration = "field" … [ "=>" { type-in-front } selection-set ]
item = selection-set | unwrapped-selection-set | fn | when | field
fn = "fn" [ type-parameters ] parameters "=>" item
unwrapped-selection-set = unwrap { unwrap } selection-set
unwrap = identifier "*" | identifier "(" "*" identifier ")"
field = [ "match" ] { entry } identifier [ type-arguments ] [ arguments ] [ directives ] [ selection-set | arms ]
entry = "*" identifier
```

- An item starts with an unwrap if its first token is an identifier and the next one is `*`, or a parenthesis whose first token is `*`. The parser reads each further unwrap by the same rule, and then the braces. Spaces are no tokens, so `Async *` is `Async*`.
- The parser does not resolve the identifier of an unwrap, so `Foo* { name }` parses.
- `match` before a `*` is the keyword, as in `match *await chart { … }`. A type with the name `match` therefore cannot be starred.
- The parentheses of an unwrap are read as a list, so `Async(*await, *now)` parses.
- No line break can stand between an alias or a `=>` and the `{` of its selection set, except inside the parentheses of an unwrap.

## The parser

```rust
// crates/common_lang_types/src/string_key_types.rs
string_key_newtype!(LayerName);

// crates/isograph_parser/src, the new variants
IsographLangTokenKind::Star
NonBracketTokenKind::Star
IsographSemanticToken::{Star, LayerName(DeclarationOrReference)}
SelectionItem::UnwrappedSelectionSet(UnwrappedSelectionSet)
SelectionSetParent::UnwrappedSelectionSet(PathLink<'a, UnwrappedSelectionSetPath<'a>>)
EntityNameWrapperParent::Unwrap(UnwrapPath<'a>)
UnparsedChunkItemsParent::{IntroducedNames(IntroducedNamesPath<'a>), IntroducedNameSlot(IntroducedNameSlotPath<'a>)}
IsographResolutionNode::{UnwrappedSelectionSet, Unwrap, Starred, IntroducedNames, IntroducedNameSlot, LayerNameWrapper, Stays}

// crates/isograph_parser/src/selections.rs
pub struct UnwrappedSelectionSet {
    pub unwraps: NonEmpty<WithSpan<Unwrap>>,
    pub selection_set: Result<WithSpan<SelectionSet>, ()>,
}
pub struct Unwrap {
    pub name: WithSpan<EntityNameWrapper>,
    pub form: WithSpan<UnwrapForm>,
}
pub enum UnwrapForm {
    Starred(Starred),       // `Async*`
    Names(IntroducedNames), // `Async(*await)`
}
pub struct Starred;
pub struct IntroducedNames(
    pub Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>,
);
pub struct LayerNameWrapper(pub LayerName);
pub enum LayerEntry {
    Name(LayerNameWrapper), // `*await`
    Stays(Stays),           // `*_`
}
pub struct Stays;
pub struct Selection {
    pub entries: Vec<WithSpan<LayerEntry>>,
    // name, type_arguments, arguments, directive_set and selection_set
}
pub enum UnwrapParent<'a> {
    UnwrappedSelectionSet(UnwrappedSelectionSetPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}
pub enum LayerNameWrapperParent<'a> {
    IntroducedNameSlot(IntroducedNameSlotPath<'a>),
    Selection(SelectionPath<'a>),
}
pub(crate) fn consume_unwraps(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<Unwrap>>;
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Result<Vec<WithSpan<LayerEntry>>, Diagnostic<LiteralSpan>>;
fn consume_keyword_before(cursor: &mut ItemCursor<'_>, word: &'static str, following: NonBracketTokenKind) -> Option<Span>;

// crates/isograph_parser/src/parse_iso_literal.rs
pub struct SelectableDeclaration {
    pub unwraps: Vec<WithSpan<Unwrap>>,
    // the other fields
}
fn consume_arrow_and_selection_set(cursor: &mut ItemCursor<'_>) -> (Vec<WithSpan<Unwrap>>, Option<WithSpan<SelectionSet>>);

// crates/isograph_parser/src/chunk.rs
impl ChunkedLevel {
    pub(crate) fn first_item(&self) -> Option<&ChunkContentItem>;
}

// crates/isograph_parser/src/chunk_stream.rs
impl<'a> ItemCursor<'a> {
    pub(crate) fn peek_keyword(&mut self, word: &'static str) -> Option<CursorPeek<'_, 'a>>;
}
```

- `SelectableDeclaration.unwraps` is empty without an unwrap, and `UnwrappedSelectionSet.selection_set` is `Err` if no selection set follows the types.
- The entries of a `Selection` are in written order, so the last one is nearest to the field.
- The span of an `Unwrap` is from its identifier to the `*` or the `)`. The span of a `LayerNameWrapper` and of a `LayerEntry` contains the `*`.
- `parse_fn` calls `parse_selection_item`, so the selection set after the `=>` of a top-level `fn` or of a nested `fn` is a `SelectionItem::UnwrappedSelectionSet`, as after an alias.
- The lexer reads `_` as an identifier. `consume_layer_entries` stores it as `LayerEntry::Stays`.

## The errors

```text
later: Async*
later: Async(*await)
field Pet.Card => Async*
  Expected a selection set, like '{ name }' or '{}', found nothing more.
field Pet.Card => Async*⏎{ name }
  Expected a selection set, like '{ name }' or '{}', found line break.
  Expected the end of the declaration, found a group opened by '{'.
later: Async(*) { name }
  Expected identifier (e.g. 'x' or 'Foo'), found nothing more.
*await
  Expected a selection, found nothing more.
*42 name
  Expected identifier (e.g. 'x' or 'Foo'), found number (e.g. '42' or '3.14').
later: Async(*await now) { name }
  Expected a comma, a line break, or ')', found identifier (e.g. 'x' or 'Foo').
later: Async(*await, now) { name }
  Expected star ('*'), found identifier (e.g. 'x' or 'Foo').
pets(1, *)
  Expected a value, found star ('*').
```

Unwraps without an alias in a selection set are the error ``This selection needs an alias, like `details: ...`.``, as braces without an alias are.

## The formatter and the editor

- The formatter prints the recorded tokens. `Star` has the layout `Plain`, and `LayerName` has the layout `SpaceAfter`. The result is `=> Cell* Async(*await) Result(*catch) {`, `later: Async* {`, `*catch *await name`, `*_ name` and `match *await chart`.
- The identifier of an unwrap is a `Type(Reference)`. An introduced name is a `LayerName(Declaration)`, and the name of an entry, also the `_` of `*_`, is a `LayerName(Reference)`.
- `lsp_token` gives `Star` the type `operator` and `LayerName` the type `parameter`, with the modifier `declaration` for an introduced name. `isograph tokens` returns no new kind of token.
- Hover on the identifier of an unwrap shows the entity with this name, if the project has one. Hover on a `*`, on an introduced name and on an entry shows nothing.

## The compiler

Each place that handles a `SelectionItem::SelectionSet` handles a `SelectionItem::UnwrappedSelectionSet` in the same way, with the selection set after the unwraps. `reader_item` makes a `ReaderSelectionItem::SelectionSet` of it. `UnwrappedSelectionSet.unwraps`, `SelectableDeclaration.unwraps` and `Selection.entries` have no reader in the compiler.

## The example

```tsx
// demos/pets/src/PetDetails.tsx
// Pet.nicknames: Async<Result<Array<String>>>. Pet.favoritePhrase: Async<Result<Option<String>>>.
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *catch *await nicknames
    *catch *await favoritePhrase
  }
`)(({ data }) => …);
```

1. `consume_arrow_and_selection_set` returns two `Unwrap`s, `Async` with the name `await` and `Result` with the name `catch`, and the selection set. `parse_field` puts the entries `Name(catch)` and `Name(await)` into the `Selection` of `nicknames` and into the one of `favoritePhrase`.
2. `selectable_reader_selection_set` passes the selection set of the declaration to `reader_selection_set`, which reads no unwrap and no entry.
3. The plan and the generated files of `Pet.PetDetails` are those of the literal without the unwraps and the entries, and `data` still holds each `Async` and each `Result`.

`PetCard` of `demos/pets` has the starred form, `=> Async* Result* {`. `RevealFunFact` of `demos/presidents` has unwraps after the `=>` of a nested `fn`, `loadFacts: fn() => Async(*await) Result(*catch) {`.

## What follows

- The unwraps and the entries get no validation. [pr-unwrap-validation.md](./pr-unwrap-validation.md) validates an unwrap, and [pr-entry-validation.md](./pr-entry-validation.md) validates an entry.
- Find references and rename do not include the identifier of an unwrap. [pr-unwrap-validation.md](./pr-unwrap-validation.md) adds it.
- [pr-unwraps-in-types-and-plans.md](./pr-unwraps-in-types-and-plans.md) makes the unwraps and the entries change the type and the plan.
