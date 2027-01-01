# The parser accepts an enum that introduces a name in front of a selection set, and the name before a field

This PR makes the parser and the AST accept a block, which is a selection set with one or more enums in front of it, each with a name that it introduces, and the entries `*name` before a field: `Async(*await) Result(*catch) { *catch *await name }`. It validates what needs no type of a field, puts a block into two declarations of `demos/pets`, and changes no generated type, no plan and no run-time behavior. It is the first PR of track B in [enum-block-prs.md](./enum-block-prs.md) and depends on no other PR. It changes the iso syntax, so the owner approves it. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, which this doc calls the main doc. The starred enum `Async*` and the entry `*_` are in [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) and are no part of this PR. Nothing in this doc is built, and nothing has run.

## The code today

- `*` is no token. The lexer gives it the kind `Error` ([token_kind.rs](../../../crates/isograph_parser/src/token_kind.rs#L15-L20)).
- `consume_arrow_and_selection_set` reads the selection set of a field declaration after the `=>` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L600-L611)). `parse_selection_item` reads what follows an alias ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L425-L453)), and also the selection after the `=>` of a `fn` ([parse_iso_literal.rs](../../../crates/isograph_parser/src/parse_iso_literal.rs#L550-L551)). Inside braces and parentheses, a comma or a line break ends an item ([chunk.rs](../../../crates/isograph_parser/src/chunk.rs#L418-L424)).
- The formatter prints the recorded tokens, each with the layout of its kind ([semantic_token.rs](../../../crates/isograph_parser/src/semantic_token.rs#L48-L74)). The colors come from the same tokens: `lsp_token` gives each kind an LSP token type ([semantic_tokens.rs](../../../crates/isograph_lsp/src/semantic_tokens.rs#L322-L365)).
- The plan and the generated types are computed from the reader items, which `reader_item` makes from a `SelectionItem` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L486-L531)).
- The compiler knows a fact about a built-in entity by its name: `OpaqueBuiltIn` lists the provided entities, and `native_type` gives each its TypeScript type ([built_in.rs](../../../crates/iso_types/src/built_in.rs#L23-L38), [native_type.rs](../../../crates/typescript_artifacts/src/native_type.rs#L16-L24)).

## The grammar

```text
declaration = "field" … [ "=>" { enum } selection-set ]
selection = [ alias ":" ] item
item = selection-set | block | fn | when | field
block = enum { enum } selection-set
enum = identifier "(" "*" identifier ")"
field = [ "match" ] { entry } identifier [ type-arguments ] [ arguments ] [ directives ] [ selection-set | arms ]
entry = "*" identifier
```

- An item is a block if its first token is an identifier and the next one is a parenthesis whose first token is `*`. The parser reads each further enum by the same rule, and then the braces. The same tokens after the `=>` of a field declaration are the enums of the field's block.
- `match` is a keyword also when `*` follows it, as in `match *await chart { … }`.
- After an alias, everything from the alias to the `{` is on one line, because a line break ends a selection.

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
    pub names: WithSpan<IntroducedNames>, // `(*await)`; validation requires exactly one name
}
pub struct IntroducedNames(pub Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>);
pub struct LayerNameWrapper(pub LayerName); // `LayerName` is new in `common_lang_types`
pub struct Selection {
    pub entries: Vec<WithSpan<LayerNameWrapper>>, // new; in written order, so the last one is nearest to the field
    // the other fields as today
}
pub(crate) fn consume_block_enums(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<BlockEnum>>;
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<LayerNameWrapper>>;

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
- Each new struct derives `ResolvePosition`, and `EntityNameWrapperParent` gets a variant for the name of a `BlockEnum`. A position on a name in the parentheses or on an entry resolves to a `LayerNameWrapper`, whose path leads to the `BlockEnum` or to the `Selection`. The span of a name and of an entry contains its star. `resolve_position` does not change.
- The lexer reads `_` as an identifier, so `_` is a name like every other one, until [starred-enum-and-stays-entry.md](./starred-enum-and-stays-entry.md) gives `*_` its meaning.

## The errors of the parser

Each error has the form `Expected …, found ….` of the parser, and no `Expectation` is new.

- `later: Async(*await)` gives `Expected a selection set, like '{ name }' or '{}', found nothing more.`, and the same enum after the `=>` of a field declaration gives the same error.
- `later: Async(*) { name }` gives `Expected identifier (e.g. 'x' or 'Foo'), found nothing more.`
- `*42 name` gives `Expected identifier (e.g. 'x' or 'Foo'), found number (e.g. '42' or '3.14').`
- `later: Async(*await now) { name }` gives `Expected a comma, a line break, or ')', found identifier (e.g. 'x' or 'Foo').`
- `later: Async(*await, now) { name }` gives `Expected star ('*'), found identifier (e.g. 'x' or 'Foo').`
- `*await` without a field gives `Expected a selection, found nothing more.`
- A `*` in any other place gets the error that an unexpected token gets there today. `pets(first: *)` gives `Expected a value, found star ('*').`, and `later: Async* { name }` gets such an error until the starred enum is built.

## The validation

The PR validates each rule of the main doc that needs no type of a field. [enum-name-usage-validation.md](./enum-name-usage-validation.md) has the rules that need the type. An error about an enum is at its name, and an error about an entry is at the entry.

```rust
// crates/iso_types/src/built_in.rs
pub fn built_in_staying_value_variant(name: EntityName) -> Option<&'static str>;

// crates/isograph_compiler/src/entity_definition.rs
pub enum RemovableLayer {
    /// The variant holds the value that stays when a layer of the enum is
    /// removed.
    Enum(VariantName),
}
#[memo]
pub fn removable_layer<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName) -> DiagnosticResult<Option<RemovableLayer>>;

// crates/isograph_compiler/src/enclosing_enums.rs
pub(crate) struct EnclosingEnum {
    pub introduced: WithSpan<LayerName>,
    pub outside_fn: bool,
}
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
```

`check_names_in_set` and `check_names_in_item` report the errors about an enum, because they walk the selections without types today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L876-L909)).

- `later: Acess(*await) { name }` gives ``Entity `Acess` is not defined.``, which is the message of today ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L27-L29)).
- `later: Stay(*home) { name }` gives `` `Stay` cannot stand in front of a selection set. Only `Async`, `Result` and `Option` can.`` `Array` is no enum, so it cannot stand there either.
- `later: Async(*await, *now) { name }` gives ``The parentheses after an enum of a block hold exactly one name, as in `(*await)`.``
- `Async(*await) { name }` without an alias gives ``This selection needs an alias, like `details: ...`.``, which is the message of today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L918-L923)).

The second check reads `removable_layer`. This memo returns, for one entity, which kind of layer a block can remove for it, and `None` for an entity that cannot stand in front of a selection set. For an enum, the kind is `RemovableLayer::Enum` with the variant that holds the value that stays when a layer of the enum is removed. `Cell` is a further kind of layer that can stand in front of a selection set, and [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md) has its rules and adds its variant of `RemovableLayer`. Every rule of the series reads the memo, and no rule reads the name of an enum.

- The memo returns `Enum` with `Ready` for `Async`, with `Ok` for `Result` and with `Some` for `Option`, if the entity is the enum that `built_ins.iso` declares, and `None` for every other entity. `built_in_staying_value_variant` has the three pairs, next to `OpaqueBuiltIn`. The error is the one of `id_member` for an entity that is not defined ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L363-L384)).
- No syntax sets the fact, so only `Async`, `Result` and `Option` can stand in front of a selection set until [enum-block-declaration.md](./enum-block-declaration.md) lands.

`selectable_declaration_errors` and `loadable_errors` call `entry_errors` where they call `undeclared_variable_errors`. It visits each path of the parse, as that function does ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L460-L475)), and calls `enclosing_enums` for each selection with an entry. `entry` is the text of the entry with its star.

- `enclosing_enums` follows the parents of the path, as `undeclared_variable` does for a variable ([type_parameter_for_path.rs](../../../crates/isograph_compiler/src/type_parameter_for_path.rs#L89-L106)). It returns the enums of every block around the selection, those of the nearest block first, and the enums of one block in written order. `outside_fn` is true if a nested `fn` stands between the block and the selection.
- An entry refers to the first item that introduces its name and has `outside_fn` false, in whichever block that item is. The main doc states this as rule 1 of "Which block removes a layer".
- `=> Async(*await) { *awiat name }` is `Unknown`, because no item introduces the name.
- `=> Async(*await) { load: fn() => { *await name } }` is `OutsideFn`, because only an item with `outside_fn` true introduces the name.

## The formatter and the colors

- `IsographSemanticToken` gets `Star` with the layout `Plain`, and `LayerName(DeclarationOrReference)` with the layout `SpaceAfter`. The name of the enum is a `Type(Reference)`, which has a space before it today.
- With these layouts the formatter prints `Async(*await) Result(*catch) {` and `*catch *await name`. It prints one space between two enums, between two entries and before the field, and no space after a `*` or inside the parentheses.
- `lsp_token` gives `Star` the type `operator` and `LayerName` the type `parameter`, with the modifier `declaration` in the parentheses. No LSP type is new, so `prismTypes` of the docs website does not change.
- The formatter has no line break to insert between the enums of a block, so a line with several enums can be longer than 80 columns. The parentheses of an enum are a group like those of arguments ([chunk_stream.rs](../../../crates/isograph_parser/src/chunk_stream.rs#L53-L63)), so a `(*name)` that crosses column 80 is printed on three lines.

## The demo

`PetCard` and `PetDetails` of `demos/pets` select fields with layers and handle none of them with a `match` ([PetDetails.tsx](../../../demos/pets/src/PetDetails.tsx#L4-L9)). Both get the two enums, and each field with layers gets both names.

```tsx
// Pet.nicknames has the type Async<Result<Array<String>>>, and Pet.favoritePhrase has Async<Result<Option<String>>>.
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *catch *await nicknames
    *catch *await favoritePhrase
  }
`)(({ data }) => …);
```

- The declaration has two items in `enums`, and the `Selection` of `nicknames` has the entries `catch` and `await`. `reader_item` and the reader of a field declaration read neither, so the type of `data` and the component stay as they are.
- `*await` is nearest to the field and is for the `Async`. The entries of `favoritePhrase` end at its `Result`, so nothing is written for its `Option`.
- No declaration of a demo has a use for a block after an alias. The fixtures of the parser and of `isograph format` cover that place.

## The PR

- It adds `Block`, `BlockEnum`, `IntroducedNames`, `LayerNameWrapper`, `LayerName`, `Selection.entries`, `SelectableDeclaration.enums`, the token `Star`, the semantic token `LayerName`, `consume_block_enums`, `consume_layer_entries`, `built_in_staying_value_variant`, `RemovableLayer`, `removable_layer`, `EnclosingEnum`, `enclosing_enums`, `EntryError` and `entry_errors`.
- It changes these files. In `crates/isograph_parser/src`: `token_kind.rs`, `chunk.rs`, `selections.rs`, `parse_iso_literal.rs` and `semantic_token.rs`. In `crates/isograph_compiler/src`: `entity_definition.rs`, `validation.rs`, `field_declaration.rs`, and the new `enclosing_enums.rs` and `validation/entries_before_field.rs`. Also `crates/common_lang_types` for `LayerName`, `crates/iso_types/src/built_in.rs`, `crates/isograph_lsp/src/semantic_tokens.rs` and `reference_index.rs`, and `PetCard.tsx` and `PetDetails.tsx` of `demos/pets`.
- Each `match` on a `SelectionItem` gets an arm for `Block` that does what the arm for `SelectionSet` does, with the selection set of the block. The reader items hold no enum and no entry, so the plan, the generated types and the run time are those of the same literal without them, and the generated files of both demos do not change.
- Go to definition, references and rename treat the enum in front of a block as a use of its type, through the new variant of `EntityNameWrapperParent` ([reference_index.rs](../../../crates/isograph_lsp/src/reference_index.rs#L86-L87)). The SWC plugin and the Babel plugin read a literal only up to the name of the field ([keyword.rs](../../../crates/iso_calls/src/keyword.rs#L15-L21)), so they do not change.
- The tests show the following. The fixtures of the parser have a block in a field declaration and after an alias, and each error of the parser above. The fixtures of `isograph format` print both forms. A unit test of `iso_literal_validation_errors` has each error of the validation above, and one of `removable_layer` has the three built-in enums and an enum of a project.

## Not decided

1. It is not decided whether a block can stand after the `=>` of a `fn`. The parser reads one there, because `parse_selection_item` reads that place too. One option reports an error for it in this PR. The other option accepts the block and stores it as in the other two places, and it then has to be decided what a call of the `fn` returns. This item blocks the build, because the doc builds neither option.
2. It is not decided which enum an entry refers to if two enums around its selection introduce its name, in one block or in a block inside another block. This doc builds the first option, so the PR can be built: the first item of `enclosing_enums` counts, as the nearest declaration counts for a variable of a nested `fn` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L443-L445)). The other option is an error at the second enum.
3. It is not decided whether a line break can stand between the enums of a field declaration. This doc builds the parser of today, which ends an item at a line break only inside braces and parentheses, so the PR can be built. The formatter prints the enums on one line in both cases.
4. It is not decided what the declarations get that handle each layer with a `match`: `PetPage` and `HomePage` of `demos/pets`, and the declarations of `demos/presidents`. This doc builds the first option, so the PR can be built.
   - They stay as they are until [enum-block-transformation.md](./enum-block-transformation.md) replaces the `match`. `demos/presidents` then has no block after this PR.
   - They get enums that introduce names, and no field has a name while the `match` handles all layers. [unused-enum-name-warning.md](./unused-enum-name-warning.md) later warns about each of them.
5. The LSP type of an introduced name is not decided. This doc builds `parameter`, because a name is declared in parentheses and used below, as a parameter is, so the PR can be built. A type of its own needs a new entry in `LspTokenType` and in `prismTypes`.
6. It is not decided where the compiler holds the variant that `removable_layer` returns for an enum. This doc builds the three pairs in `built_in.rs`, which adds one function, so the PR can be built. The other option is a field of the definition of an enum, which `entity_definition` sets where it reads the declaration of `built_ins.iso`. [enum-block-declaration.md](./enum-block-declaration.md) adds that field in both cases, because a declaration then gives the fact.
