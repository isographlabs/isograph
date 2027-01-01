# The parser accepts an enum in front of a selection set and entries before a field

This PR makes the parser and the AST accept a block, which is a selection set with one or more enums in front of it, and the entries `*name` and `*_` before a field. It validates what needs no type of a field, puts a block into two declarations of `demos/pets`, and changes no generated type, no plan and no run-time behavior. It changes the iso syntax, so the owner approves it. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, which this doc calls the main doc, and [enum-block-declaration.md](./enum-block-declaration.md) is the PR before this one. Nothing in this doc is built, and nothing has run.

## The code today

- `*` is no token. The lexer gives it the kind `Error` ([token_kind.rs](../../../crates/isograph_parser/src/token_kind.rs#L15-L20)), so a selection that starts with `*` is the error `Expected a selection, found unsupported character.`
- The selection set of a field declaration is `SelectableDeclaration.selection_set` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L108-L134)), and `consume_arrow_and_selection_set` reads it after the `=>` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L600-L611)). A selection set after an alias is `SelectionItem::SelectionSet` ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L75-L83)).
- `parse_selection_item` reads what follows an alias ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L425-L453)), and also the selection after the `=>` of a `fn` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L550-L551)). In it, `fn` is a keyword only if `=>` follows its parameters, and `match` is a keyword only if an identifier follows ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L455-L485)).
- Inside braces and parentheses, a comma or a line break ends an item ([chunk.rs](../../../crates/isograph_parser/src/chunk.rs#L418-L424)).
- The formatter prints the recorded tokens, each with the layout of its kind ([format_iso_literal.rs](../../../crates/isograph_parser/src/format_iso_literal.rs#L126-L136), [semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L48-L74)).
- The recorded tokens are the only source of colors. `lsp_token` gives each kind an LSP token type ([semantic_tokens.rs](../../../crates/isograph_lsp/src/semantic_tokens.rs#L322-L365)), and `prismTypes` gives each LSP type a Prism name for the docs website ([prismTypes.ts](../../../libs/isograph-prism/src/prismTypes.ts#L2-L15)). The VS Code extension and the Zed extension contain no grammar ([package.json](../../../vscode-extension/package.json#L25-L37), [config.toml](../../../zed-extension/languages/isograph/config.toml)).
- `reader_item` turns a selection set after an alias into a `ReaderSelectionItem::SelectionSet` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L525-L526)). The plan and the generated types are computed from the reader items.
- The SWC plugin and the Babel plugin read a literal only up to the name of the field ([keyword.rs](../../../crates/iso_calls/src/keyword.rs#L15-L21)), so they do not change.

## The grammar

```text
declaration = "field" … [ "=>" { enum } selection-set ]
selection   = [ alias ":" ] item
item        = selection-set | block | fn | when | field
block       = enum { enum } selection-set
enum        = identifier "*" | identifier "(" "*" identifier ")"
field       = [ "match" ] { entry } identifier [ type-arguments ] [ arguments ] [ directives ] [ selection-set | arms ]
entry       = "*" identifier
```

- An item is a block if its first token is an identifier and the next one is `*`, or a parenthesis whose first token is `*`. The parser reads each further enum by the same rule, and then the braces. The same tokens after the `=>` of a field declaration are the enums of the field's block.
- The lexer reads `_` as an identifier, so `*_` is an entry, and `Async(*_)` parses.
- `match` is a keyword also when `*` follows it, as in `match *await chart { … }`.
- After an alias, everything from the alias to the `{` is on one line, because a line break ends a selection. The lexer drops spaces, so `Async *` is `Async*`.

## The AST and the parser

```rust
// crates/isograph_parser/src/selections.rs
pub enum SelectionItem {
    Block(Block), // new; Field, Variant, SelectionSet and Loadable as today
}
pub struct Block {
    pub enums: NonEmpty<WithSpan<BlockEnum>>,
    pub selection_set: Result<WithSpan<SelectionSet>, ()>, // `Err` when no selection set follows the enums
}
pub struct BlockEnum {
    pub name: WithSpan<EntityNameWrapper>,
    pub form: WithSpan<BlockEnumForm>,
}
pub enum BlockEnumForm {
    Starred,                // `Async*`
    Names(IntroducedNames), // `Async(*await)`; validation requires exactly one name
}
pub struct IntroducedNames(pub Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>);
pub struct LayerNameWrapper(pub LayerName); // `LayerName` is new in `common_lang_types`
pub enum LayerEntry {
    Name(LayerNameWrapper), // `*await`
    Stays,                  // `*_`
}
pub struct Selection {
    pub entries: Vec<WithSpan<LayerEntry>>, // new; in written order, so the last one is nearest to the field
    // the other fields as today
}
pub(crate) fn consume_block_enums(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<BlockEnum>>;
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<LayerEntry>>;

// crates/isograph_parser/src/parse_iso_literal.rs
pub struct SelectableDeclaration {
    pub enums: Vec<WithSpan<BlockEnum>>, // new, empty without a block
    pub selection_set: Option<WithSpan<SelectionSet>>,
    // the other fields as today
}
// was -> Option<WithSpan<SelectionSet>>
fn consume_arrow_and_selection_set(cursor: &mut ItemCursor<'_>) -> (Vec<WithSpan<BlockEnum>>, Option<WithSpan<SelectionSet>>);
```

- `IsographLangTokenKind` and `NonBracketTokenKind` get `Star`, which an error shows as `star ('*')`.
- `consume_block_enums` consumes nothing and returns an empty list if the next tokens do not begin an enum of a block. `parse_selection_item` calls it first and returns a `SelectionItem::Block` if the list has an item. `consume_arrow_and_selection_set` calls it after the `=>`, and `parse_field` calls `consume_layer_entries` between the keyword `match` and the name of the field.
- `IntroducedNames` has the form of `WrappedType`, whose parentheses are also read as a list and hold one item ([types.rs](../../../crates/isograph_parser/src/types.rs#L48-L53), [the check](../../../crates/isograph_compiler/src/declaration.rs#L331-L348)).
- Each new struct and enum derives `ResolvePosition`, so a position resolves to a `BlockEnum`, a `LayerNameWrapper` or a `LayerEntry`. `EntityNameWrapperParent` gets a variant for the name of a `BlockEnum`.

## The errors of the parser

Each error has the form `Expected …, found ….` of the parser, and no `Expectation` is new.

- `later: Async* Result*` gives `Expected a selection set, like '{ name }' or '{}', found nothing more.`, and the same enums after the `=>` of a field declaration give the same error.
- `later: Async(*) { name }` gives `Expected identifier (e.g. 'x' or 'Foo'), found nothing more.`
- `*42 name` gives `Expected identifier (e.g. 'x' or 'Foo'), found number (e.g. '42' or '3.14').`
- `later: Async(*await now) { name }` gives `Expected a comma, a line break, or ')', found identifier (e.g. 'x' or 'Foo').`
- `later: Async(*await, now) { name }` gives `Expected star ('*'), found identifier (e.g. 'x' or 'Foo').`
- `*await` without a field gives `Expected a selection, found nothing more.`
- A `*` in any other place gets the error that an unexpected token gets there today. `pets(first: *)` gives `Expected a value, found star ('*').`

## The validation

The PR validates each rule of the main doc that needs no type of a field. `check_names_in_set` and `check_names_in_item` report the errors, because they walk the selections without types today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L876-L909)). An error about an enum is at its name, and an error about an entry is at the entry.

- `later: Acess* { name }` gives ``Entity `Acess` is not defined.``, which is the message of today ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L27-L29)).
- `later: Stay* { name }`, where no variant of `Stay` has `@block`, gives ``The enum `Stay` cannot stand in front of a selection set. Only an enum that has a variant with `@block` can.``
- `later: Async(*await, *now) { name }` gives ``The parentheses after an enum of a block hold exactly one name, as in `(*await)`.``
- `later: Async(*_) { name }` gives ``No enum can introduce the name `_`. `*_` before a field marks a layer that stays.``
- `Async* { name }` without an alias gives ``This selection needs an alias, like `details: ...`.``, which is the message of today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L918-L923)).
- `=> Async(*await) { *awiat name }` gives ``No block around this selection introduces the name `*awiat`.``
- `=> Async(*await) { load: fn() => { *await name } }` gives ``A block outside of this `fn` introduces `*await`. A nested `fn` cannot use a name of a block around it.``
- `=> Async(*await) { later: Async* { *await name } }` gives ``The nearest block with `Async` has `Async*`, which removes every layer of `Async` from this selection, so `*await` has no layer to remove.``

The second check needs one fact about the enum. `EntityDefinitionBody::Enum` holds an `EnumBody` with the variants and `block: Result<Option<VariantName>, ()>`, in the form of `StructBody` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L66-L72)). The new memo `block_variant(db, client, entity: EntityName) -> DiagnosticResult<Option<VariantName>>` returns the fact, in the form of `id_member` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L363-L384)).

[enum-name-usage-validation.md](./enum-name-usage-validation.md) has every rule that needs the type of the field: which layer an entry is for, an entry whose layer is of another enum, an entry without a layer, and the enum that a `match` handles.

## The formatter and the colors

- `IsographSemanticToken` gets `Star` with the layout `Plain`, and `LayerName(DeclarationOrReference)` with the layout `SpaceAfter`. The name of the enum is a `Type(Reference)`, which has a space before it today.
- With these layouts the formatter prints `Async* Result(*catch) {` and `*catch *await name`. It prints one space between two enums, between two entries and before the field, and no space around a `*` or inside the parentheses.
- The `_` of `*_` is recorded as `LayerName(Reference)`. The `_` of a `match` arm is a `Keyword`, which has a space on both sides, so that kind would print `* _`.
- `lsp_token` gives `Star` the type `operator` and `LayerName` the type `parameter`, with the modifier `declaration` in the parentheses. No LSP type is new, so `prismTypes` and the two extensions do not change.

## The demos

`PetCard` and `PetDetails` of `demos/pets` select fields with layers and handle none of them with a `match`. Both get the two enums, and each field with layers gets both names. [PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9) today:

```tsx
export const PetDetails = iso(`
  field Pet.PetDetails => {
    nicknames
    favoritePhrase
  }
`)(({ data }) => …);
```

After the PR:

```tsx
// Pet.nicknames Async<Result<Array<String>>>, Pet.favoritePhrase Async<Result<Option<String>>>
// data, before and after the PR: nicknames is read as Async<Result<ReadonlyArray<string>>>, favoritePhrase as Async<Result<Option<string>>>
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *catch *await nicknames
    *catch *await favoritePhrase
  }
`)(({ data }) => …);
```

- The declaration has two items in `enums`, and the `Selection` of `nicknames` has the entries `Name(catch)` and `Name(await)`. `reader_item` and the reader of a field declaration read neither, so the generated type and the component stay as they are.
- The text is already the one that the main doc accepts. `*await` is nearest to the field and is for the `Async`. The entries of `favoritePhrase` end at its `Result`, so nothing is written for its `Option`. In `PetCard`, `id` has no layer and no entry.
- No declaration of a demo has a use for a block after an alias. The fixtures of the parser and of `isograph format` cover that place.

## What follows

- Each `match` on a `SelectionItem` gets an arm for `Block` that does what the arm for `SelectionSet` does, with the selection set of the block. The reader items hold no enum and no entry, so the plan, the generated types and the run time are those of the same literal without them.
- Go to definition, references and rename treat the enum in front of a block as a use of its type, through the new variant of `EntityNameWrapperParent` ([reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L87)). Hover is in [enum-block-hover.md](./enum-block-hover.md).
- An introduced name that no field uses is accepted without a message. [unused-enum-name-warning.md](./unused-enum-name-warning.md) adds the warning.
- The formatter has no line break to insert between the enums of a block, so a line with several enums can be longer than 80 columns. The parentheses of an enum are a group like those of arguments ([chunk_stream.rs](../../../crates/isograph_parser/src/chunk_stream.rs#L53-L63)), so a `(*name)` that crosses column 80 is printed on three lines.

## Not decided

- The main doc does not decide whether a block can stand after the `=>` of a `fn`. The parser reads one there, because `parse_selection_item` reads that place too. One option reports an error for it in this PR. The other option accepts the block and stores it as in the other two places, and [enum-block-transformation.md](./enum-block-transformation.md) then has to say what a call of the `fn` returns.
- It is not decided whether two enums can introduce the same name, in one block or in a block inside another block. The main doc has no rule. One option is an error at the second enum. The other option resolves a name to the nearest enum that introduces it. The check needs no type with either option.
- The main doc does not decide whether a `*_` furthest from the field is an error. The check needs no type, so it would be a check of this PR.
- It is not decided whether a line break can stand between the enums of a field declaration. After an alias it cannot. If it can, the formatter still prints the enums on one line, unless it gets a rule for a long line.
- It is not decided what the declarations get that handle each layer with a `match`: `PetPage` and `HomePage` of `demos/pets`, and the declarations of `demos/presidents`. A block changes nothing yet, so each option is a no-op in this PR.
  - They stay as they are until [enum-block-transformation.md](./enum-block-transformation.md) replaces the `match`. `demos/presidents` then has no block after this PR.
  - They get enums that introduce names, and no field has a name while the `match` handles all layers. [unused-enum-name-warning.md](./unused-enum-name-warning.md) then warns about each of them.
  - They get starred enums around the `match`. The text then says that the layers are removed, while the arms `Pending` and `Ready` still handle them, and the transformation PR makes each such `match` an error.
- The LSP type of an introduced name is not decided. This doc uses `parameter`, because a name is declared in parentheses and used below, as a parameter is. A type of its own needs a new entry in `LspTokenType` and in `prismTypes`.
