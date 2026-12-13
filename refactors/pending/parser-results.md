# A parsed item is a `Result`

The iso parser records "this did not parse" with `Option` in three places: `Slot.item`, `ParsedIsoLiteral.item`, and `ListTypeAnnotation.inner`. A reader that skips `None` cannot tell an item that failed to parse from an item that was never written. After this change each of the three is a `Result`. `Ok` holds the parsed item. `Err` holds the tokens that did not parse. Every reader states what it returns for `Err`.

This doc replaces the section "`Slot<T, E>` is two independent `Option`s" of `refactors/pending/parser-minor-improvements.md`.

## What is built

### A list element is `Result<Slot<T, E>, E>`

Upstream has no result per list item. `parse_delimited_list` (`crates/isograph_lang_parser/src/parse_iso_literal.rs:364`) and `parse_optional_selection_set_inner` (`:337`) return `DiagnosticResult` and stop at the first error with `?`, so an upstream list holds only parsed items (`SelectionSet { selections: Vec<WithEmbeddedLocation<Selection>> }`, `crates/isograph_lang_types/src/declarations/client_selectable_declaration.rs:62`). The smallest unit that upstream wraps in a `Result` is one literal (`parse_iso_literal_in_source`, `crates/isograph_schema/src/validated_isograph_schema/isograph_literals.rs:57`). i2 recovers per chunk, so i2 has a result per chunk. This change gives that result the type upstream gives a literal.

Before:

```rust
// from crates/isograph_parser/src/chunk.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<IsoLiteralItem, UnparsedChunkItems>, ()),
        (<Argument, UnparsedChunkItems>, ArgumentListPath<'a>),
        (<ObjectEntry, UnparsedChunkItems>, ObjectLiteralPath<'a>),
        (<Selection, UnparsedChunkItems>, SelectionSetPath<'a>),
        (<VariableDeclaration, UnparsedChunkItems>, VariableDeclarationListPath<'a>),
        (<ListLiteralValue, UnparsedChunkItems>, ListLiteralPath<'a>),
    ]
)]
pub struct Slot<T, E> {
    /// `Some` when the form parsed.
    #[resolve_field]
    pub item: Option<WithSpan<T>>,
    /// Unread or failed tokens after the item. Span is tight to those tokens.
    #[resolve_field]
    #[parent_from]
    pub extra: Option<WithSpan<E>>,
}
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
/// A parsed item and the tokens of the same chunk that the item did not read.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<IsoLiteralItem, UnparsedChunkItems>, ()),
        (<Argument, UnparsedChunkItems>, ArgumentListPath<'a>),
        (<ObjectEntry, UnparsedChunkItems>, ObjectLiteralPath<'a>),
        (<Selection, UnparsedChunkItems>, SelectionSetPath<'a>),
        (<VariableDeclaration, UnparsedChunkItems>, VariableDeclarationListPath<'a>),
        (<ListLiteralValue, UnparsedChunkItems>, ListLiteralPath<'a>),
        (<TypeAnnotation, UnparsedChunkItems>, ListTypeAnnotationPath<'a>),
    ]
)]
pub struct Slot<T, E> {
    #[resolve_field]
    #[parent_from]
    pub item: WithSpan<T>,
    /// Unread tokens after the item. Span is tight to those tokens.
    #[resolve_field]
    #[parent_from]
    pub extra: Option<WithSpan<E>>,
}
```

`Slot` keeps its name, its two field names, and its role as a path segment. `item` is no longer optional. A chunk that did not parse has no `Slot`. The list holds `Err` for that chunk.

`Slot` has seven uses: the root, the five lists, and the interior of a list type.

`item` gains `#[parent_from]`. Six of the seven pins have an item whose `Parent` is the slot path, and for those the conversion is the reflexive `From`. The seventh pin is the interior of a list type. `TypeAnnotation::Parent` is the enum `TypeAnnotationParent`, and `#[parent_from]` converts the slot path into its `List` variant.

The five list types and the test alias `ParsedItems` change their element type. The element type is the whole change to each.

Before:

```rust
// from crates/isograph_parser/src/selections.rs
pub struct SelectionSet(#[resolve_field] pub Vec<WithSpan<Slot<Selection, UnparsedChunkItems>>>);

// from crates/isograph_parser/src/arguments.rs
pub struct ArgumentList(#[resolve_field] pub Vec<WithSpan<Slot<Argument, UnparsedChunkItems>>>);
pub struct ObjectLiteral(#[resolve_field] pub Vec<WithSpan<Slot<ObjectEntry, UnparsedChunkItems>>>);
pub struct ListLiteral(
    #[resolve_field] pub Vec<WithSpan<Slot<ListLiteralValue, UnparsedChunkItems>>>,
);

// from crates/isograph_parser/src/variables.rs
pub struct VariableDeclarationList(
    #[resolve_field] pub Vec<WithSpan<Slot<VariableDeclaration, UnparsedChunkItems>>>,
);

// from crates/isograph_parser/src/parsed_items.rs
pub(crate) type ParsedItems<P> = (
    Vec<WithSpan<Slot<P, UnparsedChunkItems>>>,
    Vec<WithSpan<AstError>>,
    Vec<CommaWithoutItem>,
);
```

After:

```rust
// from crates/isograph_parser/src/selections.rs
pub struct SelectionSet(
    #[resolve_field] pub Vec<WithSpan<Result<Slot<Selection, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

// from crates/isograph_parser/src/arguments.rs
pub struct ArgumentList(
    #[resolve_field] pub Vec<WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>>,
);
pub struct ObjectLiteral(
    #[resolve_field] pub Vec<WithSpan<Result<Slot<ObjectEntry, UnparsedChunkItems>, UnparsedChunkItems>>>,
);
pub struct ListLiteral(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

// from crates/isograph_parser/src/variables.rs
pub struct VariableDeclarationList(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

// from crates/isograph_parser/src/parsed_items.rs
pub(crate) type ParsedItems<P> = (
    Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>>,
    Vec<WithSpan<AstError>>,
    Vec<CommaWithoutItem>,
);
```

The derives and `#[resolve_position(..)]` attributes of the five list types do not change. The derive accepts the field because `Vec<WithSpan<X>>` is a supported shape and `X = Result<..>` implements `ResolvePosition` through the blanket impl below.

A list element has three states, and the parser builds all three.

- `Ok(Slot { item, extra: None })` is an item that read its whole chunk.
- `Ok(Slot { item, extra: Some(leftover) })` is an item followed by tokens it did not read.
- `Err(unparsed)` is a chunk whose form failed.

The path aliases `SelectionSlotPath`, `ArgumentSlotPath`, `ObjectEntrySlotPath`, `ListLiteralValueSlotPath`, `VariableDeclarationSlotPath` and `IsoLiteralParsePath` keep their definitions. `selection_path.parent.parent` in `crates/isograph_compiler/src/selectable_for_path.rs:20` and `selection_name_path.parent.parent.parent` in `crates/isograph_lsp/src/completion.rs:74` keep compiling, because the `Result` adds no path segment.

### `every_item` and `items_that_parsed`

Upstream has neither function, because an upstream list has no failed element.

A reader of a list calls one of two functions. The function a reader calls is that reader's statement of what it does with `Err`.

```rust
// from crates/isograph_parser/src/chunk.rs
/// The item of every slot, in source order. `Err` holds the tokens of the first slot that
/// did not parse.
pub fn every_item<T, E>(slots: &[WithSpan<Result<Slot<T, E>, E>>]) -> Result<Vec<&WithSpan<T>>, &E> {
    slots
        .iter()
        .map(|slot| slot.item.as_ref().map(|parsed| parsed.item.reference()))
        .collect()
}

/// The item of each slot that parsed, in source order. A slot that did not parse
/// contributes nothing.
pub fn items_that_parsed<T, E>(
    slots: &[WithSpan<Result<Slot<T, E>, E>>],
) -> impl Iterator<Item = &WithSpan<T>> {
    slots
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok())
        .map(|parsed| parsed.item.reference())
}
```

`every_item` collects into a `Vec` because the `Result` has to be decided before the first item is handed out. `crates/isograph_parser/src/lib.rs` exports both functions.

### `ParsedIsoLiteral.item` is a `Result`

Upstream's `parse_iso_literal` (`crates/isograph_lang_parser/src/parse_iso_literal.rs:43`) returns `DiagnosticResult<IsoLiteralExtractionResult>`. An empty literal and an unknown keyword reach the same `_ => Diagnostic::new(..)` arm (`:96`). i2 keeps the `Result` per literal and keeps the unparsed tokens in `Err`, because `resolve_offset` resolves a position inside them.

Before:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedIsoLiteral {
    pub item: Option<WithSpan<IsoLiteralParse>>,
    pub errors: Vec<WithSpan<ParseError>>,
    pub tokens: Vec<WithOptionalSpan<IsographSemanticToken>>,
}
```

After:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedIsoLiteral {
    pub item: Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral>,
    pub errors: Vec<WithSpan<ParseError>>,
    pub tokens: Vec<WithOptionalSpan<IsographSemanticToken>>,
}

/// A literal that has no declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnparsedIsoLiteral {
    /// The literal has no token other than line breaks.
    Empty,
    /// The declaration did not parse. The tokens are the ones the failed form did not read,
    /// or every token of the literal when the form read them all.
    Tokens(UnparsedChunkItems),
}
```

`IsoLiteralParse` and `IsoLiteralParsePath` keep their definitions. `IsoLiteralParse` is `Slot<IsoLiteralItem, UnparsedChunkItems>`, so `Ok` holds a declaration and its optional leftover.

`Tokens` carries no span. In a list the span of a failed element is on the `WithSpan` around the `Result`, and the list's `resolve` reads that span to pick the element. Nothing picks the root among siblings, and no reader reads a span of the failed root.

`UnparsedIsoLiteral` is one flat enum and not a `Result` nested in a `Result`. `resolve_offset` is the reader that distinguishes `Empty` from `Tokens`.

### `ListTypeAnnotation` holds one slot result

Upstream's `GraphQLListTypeAnnotation(pub WithEmbeddedLocation<GraphQLTypeAnnotation>)` (`crates/graphql_lang_types/src/graphql_type_annotation.rs:84`) always has an inner type, because `parse_type_annotation` (`crates/isograph_lang_parser/src/parse_iso_literal.rs:794`) fails the whole annotation with `?`. i2 keeps the list node when the interior fails, so that `field Query.a to [!]` still defines `Query.a` with `SelectableKind::To(Err(..))`.

Before:

```rust
// from crates/isograph_parser/src/variables.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListTypeAnnotation {
    #[resolve_field]
    #[parent_variant(List)]
    pub inner: Option<WithSpan<TypeAnnotation>>,
    #[resolve_field]
    #[parent_from]
    pub extra: Option<WithSpan<UnparsedChunkItems>>,
}

#[derive(Debug)]
pub enum TypeAnnotationParent<'a> {
    Variable(VariableDeclarationPath<'a>),
    List(Box<ListTypeAnnotationPath<'a>>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Union(Box<UnionTypeAnnotationPath<'a>>),
}
```

After:

```rust
// from crates/isograph_parser/src/variables.rs
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListTypeAnnotation(
    #[resolve_field] pub WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>,
);

#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    Variable(VariableDeclarationPath<'a>),
    #[from(TypeAnnotationSlotPath<'a>)]
    List(Box<TypeAnnotationSlotPath<'a>>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Union(Box<UnionTypeAnnotationPath<'a>>),
}

pub type TypeAnnotationSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeAnnotation, UnparsedChunkItems>,
    ListTypeAnnotationPath<'a>,
>;
```

The interior of `[ .. ]` is the same parse as a list chunk (`parse_one_chunk`), so it has the same type as a list element. The pair `inner: None, extra: None` stops being representable. `ListTypeAnnotation` stays a node of its own, so a failed interior still has a list to belong to.

`derive_more::From` derives one impl, `From<TypeAnnotationSlotPath<'a>>`, which boxes the path into `List`. A variant without `#[from]` gets no impl once one variant has the attribute. `Slot.item`'s `#[parent_from]` calls that impl. The `#[parent_variant(Variable)]`, `#[parent_variant(Union)]` and `SelectableDeclaration` construction sites do not change.

Empty brackets `[]` still fail the whole annotation, as they do today (`crates/isograph_parser/src/variables.rs:243`). `Err` holds a `NonEmpty` of tokens, and empty brackets have none.

### Parents of unparsed tokens, and the new leaf

Upstream has no unparsed node.

Before:

```rust
// from crates/isograph_parser/src/chunk.rs
#[derive(Debug, derive_more::From)]
pub enum UnparsedChunkItemsParent<'a> {
    IsoLiteralSlot(IsoLiteralParsePath<'a>),
    ArgumentSlot(ArgumentSlotPath<'a>),
    ObjectEntrySlot(ObjectEntrySlotPath<'a>),
    SelectionSlot(SelectionSlotPath<'a>),
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    ListTypeAnnotation(ListTypeAnnotationPath<'a>),
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
}
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
/// Where unparsed tokens sit. A `*Slot` variant is the leftover of a parsed item. Every
/// other variant is the container of a chunk that did not parse.
#[derive(Debug, derive_more::From)]
pub enum UnparsedChunkItemsParent<'a> {
    #[from(skip)]
    IsoLiteral,
    IsoLiteralSlot(IsoLiteralParsePath<'a>),
    ArgumentList(ArgumentListPath<'a>),
    ArgumentSlot(ArgumentSlotPath<'a>),
    ObjectLiteral(ObjectLiteralPath<'a>),
    ObjectEntrySlot(ObjectEntrySlotPath<'a>),
    SelectionSet(SelectionSetPath<'a>),
    SelectionSlot(SelectionSlotPath<'a>),
    VariableDeclarationList(VariableDeclarationListPath<'a>),
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    ListLiteral(ListLiteralPath<'a>),
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
    ListTypeAnnotation(ListTypeAnnotationPath<'a>),
    TypeAnnotationSlot(TypeAnnotationSlotPath<'a>),
}
```

A failed chunk no longer has a slot, so its tokens have the list as their parent. `ListTypeAnnotation(..)` already exists and becomes the parent of a failed interior only. `IsoLiteral` is the parent of the tokens of a failed root. The root's parent is `()`, so `IsoLiteral` has no payload, and `resolve_offset` constructs it by name.

`IsographResolutionNode` gains one variant, next to `ListTypeAnnotation`:

```rust
// from crates/isograph_parser/src/isograph_resolution_node.rs
    #[from]
    TypeAnnotationSlot(TypeAnnotationSlotPath<'a>),
```

`Slot`'s `on_unmatched_span = from_path` needs a `From<path>` for every pin, and this variant is that impl for the seventh pin. The six existing slot leaves follow the same pattern.

### `impl ResolvePosition for Result<T, E>`

Upstream's `resolve_position` has no impl for a wrapper type. Its derive reads `Vec` and `Option` field shapes only (`crates/resolve_position_macros/src/resolve_position_macro.rs:250`). i2 already adds blanket impls for `WithGenericLocation<T, L>` and `Box<T>` in `crates/resolve_position/src/lib.rs`. The i2 derive already supports the enum shape. `crates/resolve_position_macros/tests/generic_slot.rs` derives `enum Slot<T> { Parsed(Parsed<T>), Unparsed(#[parent_from] Unparsed) }`. `Result` is a std enum, the derive cannot be applied to it, and the orphan rule places the impl in `resolve_position`. The derive macro itself needs no change.

```rust
// from crates/resolve_position/src/lib.rs
/// A `Result` resolves as the side it holds. `Ok` receives the parent unchanged. `Err`
/// receives the parent converted with `From`.
impl<T, E> ResolvePosition for Result<T, E>
where
    T: ResolvePosition + 'static,
    E: ResolvePosition + 'static,
    for<'a> E: ResolvePosition<ResolvedNode<'a> = T::ResolvedNode<'a>>,
    for<'a> E::Parent<'a>: From<T::Parent<'a>>,
{
    type Parent<'a>
        = T::Parent<'a>
    where
        Self: 'a;
    type ResolvedNode<'a>
        = T::ResolvedNode<'a>
    where
        Self: 'a;

    fn resolve<'a>(&'a self, parent: Self::Parent<'a>, position: Span) -> Self::ResolvedNode<'a> {
        match self {
            Ok(item) => item.resolve(parent, position),
            Err(error) => error.resolve(parent.to(), position),
        }
    }
}
```

The `'static` bounds are required. Without them rustc rejects the impl with E0311. The higher-ranked bounds mention `E::Parent<'a>` and `T::Parent<'a>` for every `'a`, each needs `Self: 'a`, and rustc implements that as `'static` ("due to a current limitation of the type system, this implies a `'static` lifetime"). Every AST type is owned data, so `Slot<T, UnparsedChunkItems>` and `UnparsedChunkItems` are `'static`.

For a list element, `T` is `Slot<P, UnparsedChunkItems>` with the list path as `Parent`, and `E` is `UnparsedChunkItems`. The bound `E::Parent<'a>: From<T::Parent<'a>>` is `UnparsedChunkItemsParent<'a>: From<SelectionSetPath<'a>>` for a selection set, and the same bound with the list's path for the other four lists. The new variants above provide the five impls. For the interior of a list type the bound is `From<ListTypeAnnotationPath<'a>>`, which exists today.

This impl with these bounds, the `Slot` above, a `Vec<WithSpan<Result<Slot<..>, ..>>>` list, the `ListTypeAnnotation` newtype and the `TypeAnnotationParent` derive were compiled and run against the i2 derive macro in a throwaway crate outside the repository. `generic_slot.rs` with `type Slot<T> = Result<Parsed<T>, Unparsed>` in place of its enum passes its three tests unchanged.

The prefactor adds `crates/resolve_position_macros/tests/result_field.rs`, which builds a list of `WithSpan<Result<Child, Unparsed>>` and asserts four facts:

- A position inside an `Ok` element resolves to the child, and the child's parent is the list path.
- A position inside an `Err` element resolves to the unparsed node, and that node's parent is the `From` conversion of the list path.
- A position outside every element resolves to the list.
- An empty list resolves to the list.

### What `Err` holds

`Err` holds `UnparsedChunkItems` and nothing else. The one reader of the payload is `resolve_offset`. A position inside a failed chunk resolves to a token of that chunk, and hover prints that leaf (`crates/isograph_lsp/src/hover.rs:48`). No reader needs the reason. The reason is an `AstError`, and the flat list `ParsedIsoLiteral.errors` stays the single home of every `AstError`, with its span. Diagnostics read `errors`. A compiler reader that receives `Err` either reports nothing or returns its own error that names the item (`UnparsedTargetTypeError`, `UnparsedSelectionError`, `UnparsedDirectiveArgumentError`).

The rule for a reader is as follows.

- A plain function propagates `Err` with `?`. Its error type is `&UnparsedChunkItems`.
- A memo converts with `map_err` to an owned error that names the item, because a memo's value is owned and compared. `SelectableKind::To(Result<EntityName, UnparsedTargetTypeError>)` in `crates/isograph_compiler/src/schema.rs:47` is the existing case.
- A reader that reports one fact per parsed item calls `items_that_parsed`. An item that did not parse has a parse error in `errors` and contributes no fact.
- A reader that concludes something from the absence of an item (unknown, undefined, missing) calls `every_item` and concludes nothing when it receives `Err`.

### New error types in `isograph_compiler`

Upstream reports a parse failure as the literal's `Diagnostic` and has no error type per reader.

```rust
// from crates/isograph_compiler/src/validation.rs
/// A selection in the selection set of this field did not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the selection set of `{0}` did not parse.")]
pub struct UnparsedSelectionError(pub SelectableKey);
```

```rust
// from crates/isograph_compiler/src/directive_set.rs
/// An argument of this directive did not parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("An argument of the directive `@{0}` did not parse.")]
pub struct UnparsedDirectiveArgumentError(pub IsographDirectiveName);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum DirectiveSetError {
    #[error("{0}")]
    UnparsedArgument(UnparsedDirectiveArgumentError),
    #[error("{0}")]
    Deserialization(DeserializationError),
}
```

`DeserializationError` lives in `common_lang_types`, which i2 keeps unchanged from upstream, so the new case is a variant of a new enum in `isograph_compiler`.

### Parser functions

Upstream's grammar functions return `DiagnosticResult<T>` and the caller uses `?`. i2's `parse_stream` is the function that turns a grammar function's `Result<P, WithSpan<AstError>>` into a slot, and after the change it returns a `Result`.

`record_leftover_extra` takes the tokens and not an `Option` of them.

Before:

```rust
// from crates/isograph_parser/src/chunk.rs
fn record_leftover_extra(
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
    extra: &Option<WithSpan<UnparsedChunkItems>>,
) {
    if let Some(extra) = extra {
        for item in extra.item.0.iter() {
            record_leftover_item(tokens, item);
        }
    }
}
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
fn record_leftover_extra(
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
    extra: &UnparsedChunkItems,
) {
    extra
        .0
        .iter()
        .for_each(|item| record_leftover_item(tokens, item));
}
```

`parse_stream` before:

```rust
// from crates/isograph_parser/src/chunk.rs
pub(crate) fn parse_stream<'a, P>(
    stream: &mut ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
    failed_extra: impl FnOnce() -> NonEmpty<WithSpan<ChunkContentItem>>,
) -> WithSpan<Slot<P, UnparsedChunkItems>> {
    let result = stream.cursor().spanning(parse);
    let slot = match result {
        Ok(item) => {
            let extra = match stream.remaining_contents() {
                None => None,
                Some(remaining) => {
                    stream.cursor().report_error(
                        AstError::expected(
                            leftover,
                            Found::from(remaining.first().item.reference()),
                        )
                        .with_span(remaining.first().location),
                    );
                    let leftover_span =
                        Span::join(remaining.first().location, remaining.last().location);
                    UnparsedChunkItems(remaining)
                        .with_span(leftover_span)
                        .wrap_some()
                }
            };
            let location = match extra.as_ref() {
                None => item.location,
                Some(extra) => Span::join(item.location, extra.location),
            };
            Slot {
                item: item.wrap_some(),
                extra,
            }
            .with_span(location)
        }
        Err(reason) => {
            stream.cursor().report_error(reason);
            let extra = match stream.remaining_contents() {
                Some(remaining) => remaining,
                None => failed_extra(),
            };
            let location = Span::join(extra.first().location, extra.last().location);
            Slot {
                item: None,
                extra: UnparsedChunkItems(extra).with_span(location).wrap_some(),
            }
            .with_span(location)
        }
    };
    record_leftover_extra(stream.tokens(), &slot.item.extra);
    slot
}
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
pub(crate) fn parse_stream<'a, P>(
    stream: &mut ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
    failed_extra: impl FnOnce() -> NonEmpty<WithSpan<ChunkContentItem>>,
) -> WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>> {
    match stream.cursor().spanning(parse) {
        Ok(item) => {
            let extra = match stream.remaining_contents() {
                None => None,
                Some(remaining) => {
                    stream.cursor().report_error(
                        AstError::expected(
                            leftover,
                            Found::from(remaining.first().item.reference()),
                        )
                        .with_span(remaining.first().location),
                    );
                    let leftover_span =
                        Span::join(remaining.first().location, remaining.last().location);
                    let extra = UnparsedChunkItems(remaining);
                    record_leftover_extra(stream.tokens(), extra.reference());
                    extra.with_span(leftover_span).wrap_some()
                }
            };
            let location = match extra.as_ref() {
                None => item.location,
                Some(extra) => Span::join(item.location, extra.location),
            };
            Slot { item, extra }.wrap_ok().with_span(location)
        }
        Err(reason) => {
            stream.cursor().report_error(reason);
            let unparsed = UnparsedChunkItems(match stream.remaining_contents() {
                Some(remaining) => remaining,
                None => failed_extra(),
            });
            let location = Span::join(unparsed.0.first().location, unparsed.0.last().location);
            record_leftover_extra(stream.tokens(), unparsed.reference());
            unparsed.wrap_err().with_span(location)
        }
    }
}
```

The errors reported, the tokens recorded and every span are the same as before. In the `Err` arm the span on the outer `WithSpan` is the span of the unparsed tokens, as it is today.

`parse_one_chunk` before:

```rust
// from crates/isograph_parser/src/chunk.rs
pub(crate) fn parse_one_chunk<'a, P>(
    chunk: &'a WithSpan<Chunk>,
    mut stream: ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
) -> WithSpan<Slot<P, UnparsedChunkItems>> {
    let mut slot = parse_stream(&mut stream, leftover, parse, || chunk.item.contents.clone());
    match leftover {
        Expectation::Separator(_) => slot,
        _ => match slot.item.item.as_ref() {
            None => slot,
            Some(_) => {
                slot.item.extra = extra_plus_trailing_separator(
                    slot.item.extra,
                    chunk.item.trailing_separator.as_ref(),
                );
                if let Some(extra) = slot.item.extra.as_ref() {
                    slot.location = Span::join(slot.location, extra.location);
                }
                record_leftover_extra(stream.tokens(), &slot.item.extra);
                slot
            }
        },
    }
}
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
pub(crate) fn parse_one_chunk<'a, P>(
    chunk: &'a WithSpan<Chunk>,
    mut stream: ChunkStream<'a>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
) -> WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>> {
    let slot = parse_stream(&mut stream, leftover, parse, || chunk.item.contents.clone());
    match leftover {
        Expectation::Separator(_) => slot,
        _ => match slot.item {
            Err(unparsed) => unparsed.wrap_err().with_span(slot.location),
            Ok(parsed) => {
                let extra = extra_plus_trailing_separator(
                    parsed.extra,
                    chunk.item.trailing_separator.as_ref(),
                );
                let location = match extra.as_ref() {
                    None => slot.location,
                    Some(extra) => {
                        record_leftover_extra(stream.tokens(), extra.item.reference());
                        Span::join(slot.location, extra.location)
                    }
                };
                Slot {
                    item: parsed.item,
                    extra,
                }
                .wrap_ok()
                .with_span(location)
            }
        },
    }
}
```

`extra_plus_trailing_separator` does not change.

`parse_each_chunk` changes its return type and one condition.

Before:

```rust
// from crates/isograph_parser/src/chunk.rs
    ) -> Vec<WithSpan<Slot<P, UnparsedChunkItems>>> {
        // ...
                if slot.item.item.is_some() {
```

After:

```rust
// from crates/isograph_parser/src/chunk.rs
    ) -> Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>> {
        // ...
                if slot.item.is_ok() {
```

The five call sites (`selections.rs:60`, `variables.rs:125`, `arguments.rs:251`, `:349` and `:396`) pass that `Vec` into their newtype and do not change.

`parse_chunked_iso_literal` before:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub(crate) fn parse_chunked_iso_literal(
    text: &str,
    root: WithSpan<ChunkedRoot>,
    errors: &mut Vec<WithSpan<AstError>>,
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
) -> Option<WithSpan<IsoLiteralParse>> {
    let location = root.location;
    let Some((head, tail)) = root.item.0.split_first() else {
        errors.push(AstError::EmptyLiteral.with_span(location));
        return None;
    };
    let failed_extra = NonEmpty {
        head: head.clone(),
        tail: tail.to_vec(),
    };
    let mut stream = ChunkStream::new(root.item.0.as_slice(), text, tokens, errors);
    stream.cursor().consume_line_breaks();
    if stream.require_end().is_ok() {
        errors.push(AstError::EmptyLiteral.with_span(location));
        return None;
    }
    let slot = parse_stream(
        &mut stream,
        Expectation::EndOfDeclaration,
        parse_iso_literal_item,
        || failed_extra,
    );
    slot.item.with_span(location).wrap_some()
}
```

After:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub(crate) fn parse_chunked_iso_literal(
    text: &str,
    root: WithSpan<ChunkedRoot>,
    errors: &mut Vec<WithSpan<AstError>>,
    tokens: &mut Vec<WithOptionalSpan<IsographSemanticToken>>,
) -> Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral> {
    let location = root.location;
    let Some((head, tail)) = root.item.0.split_first() else {
        errors.push(AstError::EmptyLiteral.with_span(location));
        return UnparsedIsoLiteral::Empty.wrap_err();
    };
    let failed_extra = NonEmpty {
        head: head.clone(),
        tail: tail.to_vec(),
    };
    let mut stream = ChunkStream::new(root.item.0.as_slice(), text, tokens, errors);
    stream.cursor().consume_line_breaks();
    if stream.require_end().is_ok() {
        errors.push(AstError::EmptyLiteral.with_span(location));
        return UnparsedIsoLiteral::Empty.wrap_err();
    }
    parse_stream(
        &mut stream,
        Expectation::EndOfDeclaration,
        parse_iso_literal_item,
        || failed_extra,
    )
    .item
    .map(|parse| parse.with_span(location))
    .map_err(UnparsedIsoLiteral::Tokens)
}
```

`parse_iso_literal` does not change. It stores what `parse_chunked_iso_literal` returns in `ParsedIsoLiteral.item`. The `Ok` side keeps the span of the whole literal on its `WithSpan`, as it has today.

The list type before:

```rust
// from crates/isograph_parser/src/variables.rs
        if let Some(parsed) = cursor.consume_group_if(
            BracketKind::Bracket,
            IsographSemanticToken::GraphQLTypeName,
            |cursor, children| parse_bracket_interior_type(cursor, children),
        ) {
            let parsed = parsed.item?;
            return NamedOrList::List(
                ListTypeAnnotation {
                    inner: parsed.item,
                    extra: parsed.extra,
                }
                .boxed(),
            )
            .wrap_ok();
        }

struct BracketInteriorType {
    item: Option<WithSpan<TypeAnnotation>>,
    extra: Option<WithSpan<UnparsedChunkItems>>,
}

fn parse_bracket_interior_type(
    cursor: &mut ItemCursor<'_>,
    level: &WithSpan<ChunkedLevel>,
) -> Result<BracketInteriorType, WithSpan<AstError>> {
    // ...
    BracketInteriorType {
        item: slot.item.item.map(|wrapped| wrapped.item),
        extra: slot.item.extra,
    }
    .wrap_ok()
}
```

After:

```rust
// from crates/isograph_parser/src/variables.rs
        if let Some(parsed) = cursor.consume_group_if(
            BracketKind::Bracket,
            IsographSemanticToken::GraphQLTypeName,
            |cursor, children| parse_bracket_interior_type(cursor, children),
        ) {
            return NamedOrList::List(ListTypeAnnotation(parsed.item?).boxed()).wrap_ok();
        }

fn parse_bracket_interior_type(
    cursor: &mut ItemCursor<'_>,
    level: &WithSpan<ChunkedLevel>,
) -> Result<
    WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>,
    WithSpan<AstError>,
> {
    // ...
    slot.map(|interior| {
        interior.map(|parsed| Slot {
            item: parsed.item.item,
            extra: parsed.extra,
        })
    })
    .wrap_ok()
}
```

`BracketInteriorType` is deleted. The elided body of `parse_bracket_interior_type` (the empty-brackets error, the `parse_one_chunk` call, the boundary-comma error and the error for the chunks after the first) does not change. `parse_type_annotation` returns a `WithSpan<TypeAnnotation>` and `parse_stream` adds a second span, so the closure takes `parsed.item.item` to keep one span on the item, as the `map(|wrapped| wrapped.item)` does today. The outer `Result` of `parse_bracket_interior_type` is the grammar function's own result (empty brackets). The inner `Result` is the interior.

## Readers

Every function in the workspace that reads `Slot.item`, `ParsedIsoLiteral.item` or `ListTypeAnnotation.inner` has a subsection. `typescript_artifacts` and `isograph_cli` have no production reader of the three. `crates/isograph_parser/src/format.rs`, `crates/isograph_lsp/src/semantic_tokens.rs`, `file_semantic_tokens.rs:22`, `document_highlight.rs:48` and `crates/isograph_cli/src/adapter.rs:396` read `ParsedIsoLiteral.tokens` and `.errors` only and do not change. `crates/isograph_compiler/src/host_language.rs:74` declares `literal_errors(extraction, parsed: &ParsedIsoLiteral)` and passes the value through unread.

### `resolve_offset` (`crates/isograph_parser/src/parse_iso_literal.rs:169`)

Upstream resolves a position only when the literal parsed. Its handlers begin with `if let Ok((result, _)) = process_iso_literal_extraction(..)` (`crates/isograph_lsp/src/hover.rs:65`, `completion.rs:46` and `goto_definition.rs:62`). i2 also resolves inside text that did not parse. That deviation already exists and stays.

Before:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub fn resolve_offset(parsed: &ParsedIsoLiteral, span: Span) -> Option<IsographResolutionNode<'_>> {
    parsed.item.as_ref().map(|item| item.resolve((), span))
}
```

After:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub fn resolve_offset(parsed: &ParsedIsoLiteral, span: Span) -> Option<IsographResolutionNode<'_>> {
    match parsed.item.reference() {
        Ok(parse) => parse.resolve((), span).wrap_some(),
        Err(UnparsedIsoLiteral::Empty) => None,
        Err(UnparsedIsoLiteral::Tokens(tokens)) => tokens
            .resolve(UnparsedChunkItemsParent::IsoLiteral, span)
            .wrap_some(),
    }
}
```

For `Err(Empty)` the function returns `None`, as it does today for an empty literal. For `Err(Tokens)` it resolves inside the tokens.

A user observes one difference. In `fieldd Query.foo` the failed form read `fieldd`, so the unparsed tokens are `Query.foo`. Hover on `fieldd` prints `UnparsedChunkItems` where it prints `IsoLiteralSlot` today, because a failed literal has no slot. Hover on `Query` still prints the token leaf. The callers `crates/isograph_lsp/src/hover.rs:86`, `completion.rs:26` and `references.rs:61` do not change.

### `iso_literal_validation_errors_in_file` (`crates/isograph_compiler/src/validation.rs:123`)

Upstream's `validate_entire_schema` (`crates/isograph_schema/src/validate.rs:32`) reports the parse error of a literal that failed and validates the literals that parsed.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
            parsed
                .item
                .iter()
                .filter_map(|parse| parse.item.item.as_ref())
                .flat_map(move |item| item_validation_errors(db, client, item.item.reference()))
                .map(move |error| error.item.with_span(error.location.with_offset(offset)))
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
            parsed
                .item
                .as_ref()
                .map(|parse| item_validation_errors(db, client, parse.item.item.item.reference()))
                .unwrap_or_else(|_| std::iter::empty().boxed())
                .map(move |error| error.item.with_span(error.location.with_offset(offset)))
```

For `Err` the literal has no validation errors. Its parse error is in `errors`. A user observes no difference.

### `named_types` and `list_named_types` (`crates/isograph_compiler/src/validation.rs:291`, `:307`)

Upstream has no list type with a failed interior.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
fn list_named_types(list: &ListTypeAnnotation) -> Vec<WithSpan<EntityNameWrapper>> {
    list.inner
        .iter()
        .flat_map(|inner| named_types(inner.item.reference()))
        .collect()
}
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
fn list_named_types(list: &ListTypeAnnotation) -> Vec<WithSpan<EntityNameWrapper>> {
    list.0
        .item
        .as_ref()
        .map(|parsed| named_types(parsed.item.item.reference()))
        .unwrap_or_default()
}
```

`named_types` does not change. For `Err` the list names no type (`unwrap_or_default` returns the empty `Vec`), so `pointer_target_error` checks nothing for it. Each name is one positive fact (this written name is not defined). A user observes no difference.

### `validate_selection_set` (`crates/isograph_compiler/src/validation.rs:340`)

Upstream reports a duplicate response name in `crates/isograph_schema/src/validate_selection_sets.rs:82`, over a selection set that parsed completely.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
    let selections = || {
        selection_set
            .0
            .iter()
            .filter_map(|slot| slot.item.item.as_ref())
    };
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
    let selections = || items_that_parsed(selection_set.0.reference());
```

The rest of the function does not change. For `Err` the slot contributes nothing. `DuplicateResponseName` is a fact about two selections that both parsed, and the errors of one selection are facts about that selection. Neither is a conclusion from an absence. A user observes no difference.

### `field_argument_errors` (`crates/isograph_compiler/src/validation.rs:439`)

Upstream's `validate_no_extraneous_arguments` (`crates/isograph_schema/src/validate_use_of_arguments.rs:390`) runs over a declaration that parsed completely, so its set of declared variables is always whole.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
    let field_variables = declaration.declaration.variable_definitions.as_ref();
    let declared: Vec<&str> = field_variables
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .map(|variable| variable.item.name.item.0.item.0.lookup())
        .collect();
    let unknown = selection
        .arguments
        .iter()
        .flat_map(|arguments| arguments.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .filter(|argument| !declared.contains(&argument.item.name.item.0.lookup()))
        .map(|argument| {
            ValidationError::UnknownFieldArgument(UnknownFieldArgument {
                field,
                argument: argument.item.name.item.0,
            })
            .with_span(argument.item.name.location)
        });
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
    let field_variables = declaration.declaration.variable_definitions.as_ref();
    let unknown: Vec<WithSpan<ValidationError>> = declared_variables(field_variables).map_or_else(
        |_| Vec::new(),
        |declared| {
            selection
                .arguments
                .iter()
                .flat_map(|arguments| items_that_parsed(arguments.item.0.reference()))
                .filter(|argument| {
                    declared.iter().all(|variable| {
                        variable.item.name.item.0.item.0.lookup()
                            != argument.item.name.item.0.lookup()
                    })
                })
                .map(|argument| {
                    ValidationError::UnknownFieldArgument(UnknownFieldArgument {
                        field,
                        argument: argument.item.name.item.0,
                    })
                    .with_span(argument.item.name.location)
                })
                .collect()
        },
    );

/// The variables that `variables` declares, in source order. `Err` holds the tokens of the
/// first declaration that did not parse.
fn declared_variables(
    variables: Option<&WithSpan<VariableDeclarationList>>,
) -> Result<Vec<&WithSpan<VariableDeclaration>>, &UnparsedChunkItems> {
    variables.map_or_else(
        || Vec::new().wrap_ok(),
        |list| every_item(list.item.0.reference()),
    )
}
```

The chain that follows (`missing_field_arguments(..)`, `.chain(unknown)`, `.chain(argument_value_errors(..))`) does not change. The declared variables are a set, and `UnknownFieldArgument` is a conclusion from a name being absent from that set. For `Err` the function reports no `UnknownFieldArgument`. The arguments are walked with `items_that_parsed`, because each reported argument is one that parsed.

A user observes this difference. `field Query.a($x: ID!, $y ID!)` has a second declaration that does not parse. For the selection `a(x: 1, y: 2)` the compiler reports "`Query.a` declares no variable `$y`." today, next to the parse error. After the change it reports the parse error only, until the declaration parses.

### `missing_field_arguments` (`crates/isograph_compiler/src/validation.rs:622`)

Upstream's `validate_use_of_arguments_impl` (`crates/isograph_schema/src/validate_use_of_arguments.rs:248`) computes missing arguments from an argument list that parsed completely.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
    let passed: Vec<&str> = selection
        .arguments
        .iter()
        .flat_map(|arguments| arguments.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .map(|argument| argument.item.name.item.0.lookup())
        .collect();
    declaration
        .declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .filter(|variable| variable.item.default_value.is_none())
        .map(|variable| variable.item.name.item.0.item.0)
        .filter(|name| !passed.contains(&name.lookup()))
        .map(|variable| MissingFieldArgument { field, variable })
        .collect()
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
    let Ok(passed) = selection.arguments.as_ref().map_or_else(
        || Vec::new().wrap_ok(),
        |arguments| every_item(arguments.item.0.reference()),
    ) else {
        return Vec::new();
    };
    declaration
        .declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .filter(|variable| variable.item.default_value.is_none())
        .map(|variable| variable.item.name.item.0.item.0)
        .filter(|name| {
            passed
                .iter()
                .all(|argument| argument.item.name.item.0.lookup() != name.lookup())
        })
        .map(|variable| MissingFieldArgument { field, variable })
        .collect()
```

The passed arguments are a set, and `MissingFieldArgument` is a conclusion from a name being absent from that set. For `Err` the function returns no missing argument. The declared variables are walked with `items_that_parsed`, because each reported variable is one that parsed.

A user observes this difference. `Query.a` declares `$x` and `$y` without defaults. For the selection `a(x: 1, y 2)`, whose second argument does not parse, the compiler reports "`Query.a` declares `$y` with no default, and this selection does not pass it." today, next to the parse error. After the change it reports the parse error only.

### `Scope::of` (`crates/isograph_compiler/src/validation.rs:491`)

Upstream reads variable definitions from a declaration that parsed completely.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
/// The variables of a `field` declaration, with their types when they converted.
struct Scope(Vec<(VariableName, Option<VariableType>)>);

impl Scope {
    fn of(variables: Option<&WithSpan<VariableDeclarationList>>) -> Self {
        Scope(
            variables
                .iter()
                .flat_map(|list| list.item.0.iter())
                .filter_map(|slot| slot.item.item.as_ref())
                .map(|variable| {
                    (
                        variable.item.name.item.0.item.0,
                        variable_type(variable.item.type_.reference()),
                    )
                })
                .collect(),
        )
    }
}
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
/// The variables of a `field` declaration, with their types.
struct Scope<'a>(Vec<(VariableName, Result<Option<VariableType>, &'a UnparsedChunkItems>)>);

impl<'a> Scope<'a> {
    /// `Err` holds the tokens of the first declaration that did not parse.
    fn of(
        variables: Option<&'a WithSpan<VariableDeclarationList>>,
    ) -> Result<Self, &'a UnparsedChunkItems> {
        Scope(
            declared_variables(variables)?
                .into_iter()
                .map(|variable| {
                    (
                        variable.item.name.item.0.item.0,
                        variable_type(variable.item.type_.reference()),
                    )
                })
                .collect(),
        )
        .wrap_ok()
    }
}
```

For `Err` in the list, `Scope::of` returns `Err`. Each entry stores what `variable_type` returns, so a variable whose list type has a failed interior is in the scope with an `Err` type. The two readers of a scope are the next two subsections.

### `argument_value_errors` (`crates/isograph_compiler/src/validation.rs:513`)

Upstream's `variable_type_satisfies_argument_type` (`crates/isograph_schema/src/validate_argument_types.rs:54`) compares types from declarations that parsed completely.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
    let declared = Scope::of(field_variables);
    let scope = Scope::of(variables);
    arguments
        .into_iter()
        .flat_map(|arguments| arguments.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .flat_map(|argument| {
            let expected = declared.0.iter().find_map(|(name, type_)| {
                (name.lookup() == argument.item.name.item.0.lookup())
                    .then_some(type_.as_ref())
                    .flatten()
            });
            match expected {
                None => Vec::new(),
                Some(expected) => {
                    value_errors(scope.reference(), argument.item.value.reference(), expected)
                }
            }
        })
        .collect()
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
    let Ok(declared) = Scope::of(field_variables) else {
        return Vec::new();
    };
    let scope = Scope::of(variables);
    arguments
        .into_iter()
        .flat_map(|arguments| items_that_parsed(arguments.item.0.reference()))
        .flat_map(|argument| {
            let expected = declared.0.iter().find_map(|(name, type_)| match type_ {
                Ok(Some(type_)) if name.lookup() == argument.item.name.item.0.lookup() => {
                    type_.wrap_some()
                }
                Ok(Some(_)) | Ok(None) | Err(_) => None,
            });
            match expected {
                None => Vec::new(),
                Some(expected) => {
                    value_errors(scope.reference(), argument.item.value.reference(), expected)
                }
            }
        })
        .collect()
```

The function reads two scopes. `declared` is the scope of the field the selection selects. When `declared` is `Err` the function returns no error, because it would look up the expected type of an argument in a set that is not whole. `scope` is the scope of the enclosing declaration, and it is passed on as a `Result`. The arguments are walked with `items_that_parsed`.

A user observes this difference. When the selected field's variable list has a declaration that does not parse, `VariableTypeMismatch` and `NullForNonNull` are not reported for any argument of a selection of that field until the declaration parses. Today they are reported for the arguments whose declarations parsed.

### `value_errors` (`crates/isograph_compiler/src/validation.rs:565`)

Upstream reports "This variable is not defined" in `crates/isograph_schema/src/validate_argument_types.rs:476`, against variable definitions that parsed completely.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
fn value_errors(
    scope: &Scope,
    value: &WithSpan<NonConstantValue>,
    expected: &VariableType,
) -> Vec<WithSpan<ValidationError>> {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let name = variable.0.item.0.item.0;
            match scope.0.iter().find(|(declared, _)| *declared == name) {
                None => ValidationError::UndefinedVariable(name)
                    .with_span(value.location)
                    .wrap_vec(),
                Some((_, None)) => Vec::new(),
                Some((_, Some(variable_type))) => {
                    // ...
                }
            }
        }
        // ...
        NonConstantValue::List(list) => match expected {
            VariableType::NonNull(NonNullVariableType::List(item_type))
            | VariableType::Nullable(NonNullVariableType::List(item_type)) => list
                .0
                .iter()
                .filter_map(|slot| slot.item.item.as_ref())
                .flat_map(|item| value_errors(scope, item.item.value.reference(), item_type))
                .collect(),
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
fn value_errors(
    scope: &Result<Scope<'_>, &UnparsedChunkItems>,
    value: &WithSpan<NonConstantValue>,
    expected: &VariableType,
) -> Vec<WithSpan<ValidationError>> {
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let name = variable.0.item.0.item.0;
            let Ok(scope) = scope else {
                return Vec::new();
            };
            match scope.0.iter().find(|(declared, _)| *declared == name) {
                None => ValidationError::UndefinedVariable(name)
                    .with_span(value.location)
                    .wrap_vec(),
                Some((_, Err(_))) | Some((_, Ok(None))) => Vec::new(),
                Some((_, Ok(Some(variable_type)))) => {
                    // ...
                }
            }
        }
        // ...
        NonConstantValue::List(list) => match expected {
            VariableType::NonNull(NonNullVariableType::List(item_type))
            | VariableType::Nullable(NonNullVariableType::List(item_type)) => {
                items_that_parsed(list.0.reference())
                    .flat_map(|item| value_errors(scope, item.item.value.reference(), item_type))
                    .collect()
            }
```

The two elided bodies do not change. `UndefinedVariable` is a conclusion from a name being absent from the scope. For an `Err` scope the `Variable` arm reports nothing. The `Null` arm does not read the scope and still reports `NullForNonNull`. The `List` arm walks the values that parsed, because each error is a fact about one value.

A user observes this difference. In `field Query.b($id ID!) { a(x: $id) }` the declaration `$id ID!` does not parse. The compiler reports "This variable is not defined: $id" today, next to the parse error. After the change it reports the parse error only. `VariableTypeMismatch` for a variable of that declaration is also not reported until the list parses.

### `variable_type` (`crates/isograph_compiler/src/variable_type.rs:22`)

Upstream has no variable type with a failed interior.

Before:

```rust
// from crates/isograph_compiler/src/variable_type.rs
/// `annotation` as a variable type: `T` is non-null, `T | null` is nullable. `None` when the
/// annotation has a list whose inner type did not parse, or a union that is not one type and
/// `null`.
pub(crate) fn variable_type(annotation: &WithSpan<TypeAnnotation>) -> Option<VariableType> {
    match annotation.item.reference() {
        TypeAnnotation::Named(named) => {
            VariableType::NonNull(NonNullVariableType::Named(named.name.item.0)).wrap_some()
        }
        TypeAnnotation::List(list) => VariableType::NonNull(NonNullVariableType::List(
            variable_type(list.inner.as_ref()?)?.boxed(),
        ))
        .wrap_some(),
        TypeAnnotation::Union(union) => {
            // ...
            match (null_count, non_nulls.as_slice()) {
                (1, [variant]) => VariableType::Nullable(match variant {
                    NonNullUnionVariant::Named(named) => {
                        NonNullVariableType::Named(named.name.item.0)
                    }
                    NonNullUnionVariant::List(list) => {
                        NonNullVariableType::List(variable_type(list.inner.as_ref()?)?.boxed())
                    }
                })
                .wrap_some(),
                _ => None,
            }
        }
    }
}
```

After:

```rust
// from crates/isograph_compiler/src/variable_type.rs
/// `annotation` as a variable type: `T` is non-null, `T | null` is nullable. `Err` when the
/// annotation has a list whose inner type did not parse. `Ok(None)` when it has a union that
/// is not one type and `null`.
pub(crate) fn variable_type(
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<Option<VariableType>, &UnparsedChunkItems> {
    match annotation.item.reference() {
        TypeAnnotation::Named(named) => {
            VariableType::NonNull(NonNullVariableType::Named(named.name.item.0))
                .wrap_some()
                .wrap_ok()
        }
        TypeAnnotation::List(list) => list_item_type(list)?
            .map(|item| VariableType::NonNull(NonNullVariableType::List(item.boxed())))
            .wrap_ok(),
        TypeAnnotation::Union(union) => {
            // ...
            match (null_count, non_nulls.as_slice()) {
                (1, [variant]) => match variant {
                    NonNullUnionVariant::Named(named) => {
                        VariableType::Nullable(NonNullVariableType::Named(named.name.item.0))
                            .wrap_some()
                    }
                    NonNullUnionVariant::List(list) => list_item_type(list)?
                        .map(|item| VariableType::Nullable(NonNullVariableType::List(item.boxed()))),
                }
                .wrap_ok(),
                _ => None.wrap_ok(),
            }
        }
    }
}

/// The type of the items of `list`.
fn list_item_type(list: &ListTypeAnnotation) -> Result<Option<VariableType>, &UnparsedChunkItems> {
    variable_type(list.0.item.as_ref()?.item.reference())
}
```

The elided code computes `null_count` and `non_nulls` and does not change. For `Err` in a list interior the function returns that `Err` with `?`. The `Ok(None)` case exists today as the `_ => None` arm. The type `UnionTypeAnnotation(Vec<..>)` admits a union that is not one type and `null`, and the parser never builds one. This doc does not change that arm. The one reader is `Scope::of`. A user observes no difference from this function alone.

### `wrapper_of_type_annotation` and `wrapper_of_list` (`crates/isograph_compiler/src/wrapper.rs:47`, `:70`)

Upstream has no wrapper of a type that did not parse.

Before:

```rust
// from crates/isograph_compiler/src/wrapper.rs
/// The wrapper `annotation` writes. `None` when a list's inner type did not parse.
pub fn wrapper_of_type_annotation(annotation: &TypeAnnotation) -> Option<Wrapper<EntityName>> {
    match annotation {
        TypeAnnotation::Named(named) => Wrapper::Inner(named.name.item.0).wrap_some(),
        TypeAnnotation::List(list) => Wrapper::List(wrapper_of_list(list)?.boxed()).wrap_some(),
        TypeAnnotation::Union(union) => Wrapper::Union(UnionWrapper(
            union
                .0
                .iter()
                .map(|variant| match variant.item.reference() {
                    UnionVariant::Named(named) => {
                        WrapperVariant::Inner(named.name.item.0).wrap_some()
                    }
                    UnionVariant::List(list) => {
                        WrapperVariant::List(wrapper_of_list(list)?.boxed()).wrap_some()
                    }
                    UnionVariant::Null(_) => WrapperVariant::Null.wrap_some(),
                })
                .collect::<Option<Vec<_>>>()?,
        ))
        .wrap_some(),
    }
}

fn wrapper_of_list(list: &ListTypeAnnotation) -> Option<Wrapper<EntityName>> {
    wrapper_of_type_annotation(list.inner.as_ref()?.item.reference())
}
```

After:

```rust
// from crates/isograph_compiler/src/wrapper.rs
/// The wrapper `annotation` writes. `Err` holds the tokens of a list interior that did not
/// parse.
pub fn wrapper_of_type_annotation(
    annotation: &TypeAnnotation,
) -> Result<Wrapper<EntityName>, &UnparsedChunkItems> {
    match annotation {
        TypeAnnotation::Named(named) => Wrapper::Inner(named.name.item.0).wrap_ok(),
        TypeAnnotation::List(list) => Wrapper::List(wrapper_of_list(list)?.boxed()).wrap_ok(),
        TypeAnnotation::Union(union) => Wrapper::Union(UnionWrapper(
            union
                .0
                .iter()
                .map(|variant| match variant.item.reference() {
                    UnionVariant::Named(named) => {
                        WrapperVariant::Inner(named.name.item.0).wrap_ok()
                    }
                    UnionVariant::List(list) => {
                        WrapperVariant::List(wrapper_of_list(list)?.boxed()).wrap_ok()
                    }
                    UnionVariant::Null(_) => WrapperVariant::Null.wrap_ok(),
                })
                .collect::<Result<Vec<_>, &UnparsedChunkItems>>()?,
        ))
        .wrap_ok(),
    }
}

fn wrapper_of_list(list: &ListTypeAnnotation) -> Result<Wrapper<EntityName>, &UnparsedChunkItems> {
    wrapper_of_type_annotation(list.0.item.as_ref()?.item.item.reference())
}
```

For `Err` in a list interior the function returns that `Err` with `?`. The test `wrapper_of_to("[!]")` asserts `is_err()` where it asserts `None` today. A user observes no difference.

### `selectable_of_declaration` (`crates/isograph_compiler/src/schema.rs:354`)

Upstream defines no selectable for a literal that failed to parse (`crates/isograph_schema/src/memoized/client_declaration_access.rs:77`). i2 defines the selectable and records the failed `to` type in `SelectableKind::To(Err(..))`. That deviation already exists and stays.

Before:

```rust
// from crates/isograph_compiler/src/schema.rs
        kind: match declaration.target_type.as_ref() {
            None => SelectableKind::Opaque,
            Some(target_type) => SelectableKind::To(
                wrapper_of_type_annotation(target_type.item.reference())
                    .and_then(|wrapper| wrapper.inner_values().next().copied())
                    .ok_or(UnparsedTargetTypeError(SelectableKey {
                        entity: parent_entity,
                        selectable: name,
                    })),
            ),
        },
```

After:

```rust
// from crates/isograph_compiler/src/schema.rs
        kind: match declaration.target_type.as_ref() {
            None => SelectableKind::Opaque,
            Some(target_type) => {
                let unparsed = UnparsedTargetTypeError(SelectableKey {
                    entity: parent_entity,
                    selectable: name,
                });
                SelectableKind::To(
                    wrapper_of_type_annotation(target_type.item.reference())
                        .map_err(|_| unparsed)
                        .and_then(|wrapper| {
                            wrapper.inner_values().next().copied().ok_or(unparsed)
                        }),
                )
            }
        },
```

For `Err` the kind is `SelectableKind::To(Err(UnparsedTargetTypeError(..)))`, as it is today. The `ok_or` for a wrapper with no inner value exists today inside the `and_then` and stays. The parser never builds such a wrapper, since every union it builds has one written type. A user observes no difference. `selection_set_target` (`schema.rs:185`) and the arm `(Some(_), Some(Err(_)))` in `validate_selection` (`validation.rs:404`) already read this `Err` and do not change.

### `source_iso_literal_items` (`crates/isograph_compiler/src/schema.rs:332`)

Upstream skips a literal that failed to parse when it collects declarations. The arm is `Err(_) => {}` with the comment "we can only ignore these errors" (`crates/isograph_schema/src/memoized/client_declaration_access.rs:77`), and entrypoints use `if let Ok(..)` (`crates/isograph_schema/src/memoized/entrypoint_access.rs:24`).

Before:

```rust
// from crates/isograph_compiler/src/schema.rs
            .filter_map(move |(extraction, parsed)| {
                let item = parsed.item.as_ref()?.item.item.as_ref()?;
                SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index.0 as u32,
                    item: item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some()
            })
```

After:

```rust
// from crates/isograph_compiler/src/schema.rs
            .filter_map(move |(extraction, parsed)| match parsed.item.reference() {
                Ok(parse) => SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index.0 as u32,
                    item: parse.item.item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
```

For `Err` the literal contributes no item, as upstream does and as i2 does today. A user observes no difference. The first open question is about this reader.

### `references_in_file` (`crates/isograph_compiler/src/references.rs:25`)

Upstream has no memo of references. Its LSP handlers resolve only a literal that parsed (`crates/isograph_lsp/src/goto_definition.rs:62`).

Before:

```rust
// from crates/isograph_compiler/src/references.rs
            parsed
                .item
                .iter()
                .filter_map(|parse| parse.item.item.as_ref())
                .flat_map(move |item| item_references(db, client, item.item.reference()))
```

After:

```rust
// from crates/isograph_compiler/src/references.rs
            parsed
                .item
                .as_ref()
                .map(|parse| item_references(db, client, parse.item.item.item.reference()))
                .unwrap_or_else(|_| std::iter::empty().boxed())
```

For `Err` the literal has no references. A reference is a fact about one written name. A user observes no difference.

### `selectable_declaration_references` (`crates/isograph_compiler/src/references.rs:88`)

Upstream has no equivalent.

Before:

```rust
// from crates/isograph_compiler/src/references.rs
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.item.as_ref())
        .flat_map(|variable| type_annotation_references(variable.item.type_.item.reference()));
```

After:

```rust
// from crates/isograph_compiler/src/references.rs
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|variable| type_annotation_references(variable.item.type_.item.reference()));
```

For `Err` the declaration contributes no reference. A user observes no difference.

### `list_type_annotation_references` (`crates/isograph_compiler/src/references.rs:138`)

Upstream has no equivalent.

Before:

```rust
// from crates/isograph_compiler/src/references.rs
fn list_type_annotation_references(list: &ListTypeAnnotation) -> ReferenceIter<'_> {
    list.inner
        .iter()
        .flat_map(|inner| type_annotation_references(inner.item.reference()))
        .boxed()
}
```

After:

```rust
// from crates/isograph_compiler/src/references.rs
fn list_type_annotation_references(list: &ListTypeAnnotation) -> ReferenceIter<'_> {
    list.0
        .item
        .as_ref()
        .map(|parsed| type_annotation_references(parsed.item.item.reference()))
        .unwrap_or_else(|_| std::iter::empty().boxed())
}
```

For `Err` the list has no reference. A user observes no difference.

### `selection_set_references` (`crates/isograph_compiler/src/references.rs:146`)

Upstream has no equivalent.

Before:

```rust
// from crates/isograph_compiler/src/references.rs
    selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.item.as_ref())
        .flat_map(move |selection| {
            selection_references(db, client, parent, selection.item.reference())
        })
        .boxed()
```

After:

```rust
// from crates/isograph_compiler/src/references.rs
    items_that_parsed(selection_set.0.reference())
        .flat_map(move |selection| {
            selection_references(db, client, parent, selection.item.reference())
        })
        .boxed()
```

For `Err` the slot contributes no reference. A user observes no difference.

### `selectable_reader_selection_set`, `reader_selection_set` and `reader_selection` (`crates/isograph_compiler/src/field_declaration.rs:85`, `:107`, `:118`)

Upstream's `selectable_reader_selection_set` (`crates/isograph_schema/src/memoized/selection_set_access.rs:99`) returns `DiagnosticResult`, and a literal with a parse error has `Err`. After this change i2 does the same for a selection set with a selection that did not parse.

Before:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// The braces of `field entity.selectable` as written. `None`: the declaration has no
/// braces. `Err` only when the field is not defined exactly once.
#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<ReaderSelectionSet>> {
    field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .clone_err()?
    .declaration
    .selection_set
    .as_ref()
    .map(|selection_set| reader_selection_set(selection_set.item.reference()))
    .wrap_ok()
}

fn reader_selection_set(selection_set: &SelectionSet) -> ReaderSelectionSet {
    ReaderSelectionSet(
        selection_set
            .0
            .iter()
            .filter_map(|slot| slot.item.item.as_ref())
            .map(|selection| reader_selection(selection.item.reference()))
            .collect(),
    )
}

fn reader_selection(selection: &Selection) -> ReaderSelection {
    ReaderSelection {
        alias: selection
            .reader_alias
            .as_ref()
            .map_or(selection.name.item.0, |alias| alias.item.0),
        name: selection.name.item.0.unchecked_conversion(),
        arguments: match selection.arguments.as_ref() {
            None => SelectionArguments::NotPassed,
            Some(_) => SelectionArguments::Passed,
        },
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| reader_selection_set(nested.item.reference())),
    }
}
```

After:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
/// The braces of `field entity.selectable` as written. `None`: the declaration has no
/// braces. `Err` when the field is not defined exactly once, and when a selection inside
/// the braces did not parse.
#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<ReaderSelectionSet>> {
    field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .clone_err()?
    .declaration
    .selection_set
    .as_ref()
    .map(|selection_set| reader_selection_set(selection_set.item.reference()))
    .transpose()
    .map_err(|_| {
        Diagnostic::new(
            UnparsedSelectionError(SelectableKey { entity, selectable }).to_string(),
            None,
        )
    })
}

fn reader_selection_set(
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet, &UnparsedChunkItems> {
    selection_set
        .0
        .iter()
        .map(|slot| reader_selection(slot.item.as_ref()?.item.item.reference()))
        .collect::<Result<Vec<_>, _>>()
        .map(ReaderSelectionSet)
}

fn reader_selection(selection: &Selection) -> Result<ReaderSelection, &UnparsedChunkItems> {
    ReaderSelection {
        alias: selection
            .reader_alias
            .as_ref()
            .map_or(selection.name.item.0, |alias| alias.item.0),
        name: selection.name.item.0.unchecked_conversion(),
        arguments: match selection.arguments.as_ref() {
            None => SelectionArguments::NotPassed,
            Some(_) => SelectionArguments::Passed,
        },
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| reader_selection_set(nested.item.reference()))
            .transpose()?,
    }
    .wrap_ok()
}
```

A `ReaderSelectionSet` is the set of what a field reads. For `Err` in the set or in any nested set, the two plain functions return that `Err` with `?`, and the memo returns `Err(Diagnostic)` built from `UnparsedSelectionError`. A `ReaderSelection` records only whether arguments were passed, so an argument that did not parse does not make the selection `Err`. A slot with leftover is `Ok` and its item is read, as today. `refactors/pending/slot-stages.md` covers leftover.

A user observes no difference at this commit, because the memo has no production caller yet. Its planned callers are the artifact memos of `refactors/pending/execution-plan-generation/10-artifact-memos.md`. With them, a field whose selection set has a selection that did not parse produces no reader artifact. Without this change the artifact would omit the failed selection without any signal.

### `directive_set`, `from_directives` and `DirectiveDeserializer` (`crates/isograph_compiler/src/directive_set.rs:41`, `:66`, `:78`)

Upstream's `from_isograph_field_directives` (`crates/isograph_lang_types/src/isograph_directives.rs:19`) returns `Result<T, Diagnostic>` and reads directives whose arguments all parsed.

Before:

```rust
// from crates/isograph_compiler/src/directive_set.rs
pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DeserializationError> {
    from_directives(directives.0.iter())
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DeserializationError> {
    T::deserialize(MapDeserializer::new(directives.map(|directive| {
        (
            directive.item.name.item.0.lookup(),
            DirectiveDeserializer(directive.item.reference()),
        )
    })))
}

/// One directive, as the map of its arguments.
struct DirectiveDeserializer<'de>(&'de IsographFieldDirective);

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_map(MapDeserializer::new(
            self.0
                .arguments
                .iter()
                .flat_map(|list| list.item.0.iter())
                .filter_map(|slot| slot.item.item.as_ref())
                .map(|argument| {
                    (
                        argument.item.name.item.0.lookup(),
                        ValueDeserializer(argument.item.value.item.reference()),
                    )
                }),
        ))
    }
```

After:

```rust
// from crates/isograph_compiler/src/directive_set.rs
pub fn directive_set<'de, T: Deserialize<'de>>(
    directives: &'de IsographFieldDirectiveList,
) -> Result<T, DirectiveSetError> {
    from_directives(directives.0.iter())
}

fn from_directives<'de, T: Deserialize<'de>>(
    directives: impl Iterator<Item = &'de WithSpan<IsographFieldDirective>>,
) -> Result<T, DirectiveSetError> {
    let directives = directives
        .map(|directive| {
            let name = directive.item.name.item.0;
            directive
                .item
                .arguments
                .as_ref()
                .map_or_else(
                    || Vec::new().wrap_ok(),
                    |list| every_item(list.item.0.reference()),
                )
                .map(|arguments| (name.lookup(), DirectiveDeserializer(arguments)))
                .map_err(|_| UnparsedDirectiveArgumentError(name))
        })
        .collect::<Result<Vec<_>, _>>()?;
    T::deserialize(MapDeserializer::new(directives.into_iter()))
        .map_err(DirectiveSetError::Deserialization)
}

/// One directive, as the map of its arguments.
struct DirectiveDeserializer<'de>(Vec<&'de WithSpan<Argument>>);

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_map(MapDeserializer::new(self.0.into_iter().map(|argument| {
            (
                argument.item.name.item.0.lookup(),
                ValueDeserializer(argument.item.value.item.reference()),
            )
        })))
    }
```

A directive set is deserialized from the whole argument map. Serde reports an unknown argument and a missing required argument by the presence and absence of keys. `from_directives` reads every argument with `every_item` before serde runs. For `Err` it returns `DirectiveSetError::UnparsedArgument` naming the directive, and serde does not run. `deserialize_any` stays inside serde's `Result<_, DeserializationError>`, so it cannot return the new variant, and it no longer reads a slot. `ValueDeserializer` does not change.

`field_directive_set` (`directive_set.rs:50`) keeps its body. Its `.map_err(|error| Diagnostic::new(error.to_string(), None))` now receives a `DirectiveSetError`.

A user observes this difference. For `field Query.x @disposable(b 2)` the memo `field_directive_set` returns `Ok` with the `@disposable` set today, built from an argument map that omits the failed argument. After the change it returns `Err` with "An argument of the directive `@disposable` did not parse." The memo has no production caller at this commit.

### `directive_set_error` (`crates/isograph_compiler/src/validation.rs:178`)

Upstream reports the `Diagnostic` of `from_isograph_field_directives` for a literal that parsed.

Before:

```rust
// from crates/isograph_compiler/src/validation.rs
    let list = directives?;
    directive_set::<T>(list.item.reference())
        .err()
        .map(|error| ValidationError::DirectiveSet(error).with_span(list.location))
```

After:

```rust
// from crates/isograph_compiler/src/validation.rs
    let list = directives?;
    match directive_set::<T>(list.item.reference()) {
        Ok(_) | Err(DirectiveSetError::UnparsedArgument(_)) => None,
        Err(DirectiveSetError::Deserialization(error)) => ValidationError::DirectiveSet(error)
            .with_span(list.location)
            .wrap_some(),
    }
```

`ValidationError::DirectiveSet(DeserializationError)` keeps its payload. For `UnparsedArgument` the function reports nothing, because the parse error of the argument is in `errors`.

A user observes this difference. For `field Query.x @disposable(a: 1, b 2)` the compiler reports `ValidationError::DirectiveSet` today, next to the parse error, because `@disposable` accepts no argument `a`. After the change it reports the parse error only, until the argument list parses.

### `completion_items` (`crates/isograph_lsp/src/completion.rs:66`)

Upstream offers no completion in a literal with a parse error (`crates/isograph_lsp/src/completion.rs:46`), and it does not remove already selected fields from the list (`:57`). i2 offers completions next to a selection that did not parse. That deviation already exists and stays.

Before:

```rust
// from crates/isograph_lsp/src/completion.rs
    let selected: BTreeSet<SelectableName> = selection_set_path
        .inner
        .0
        .iter()
        .filter_map(|slot| slot.item.item.as_ref())
        .filter(|selection| {
```

After:

```rust
// from crates/isograph_lsp/src/completion.rs
    let selected: BTreeSet<SelectableName> = items_that_parsed(selection_set_path.inner.0.reference())
        .filter(|selection| {
```

The exhaustive `match` above it gains `| IsographResolutionNode::TypeAnnotationSlot(_)` in the arm that returns `None`.

`selected` is a set, and this reader still calls `items_that_parsed`. A name absent from `selected` is offered as a completion. A failed selection is usually the one under the caret while the user types, and returning no completion for the set would remove completion in the case it serves. Offering a name that the failed text may contain is the correct result. For `Err` the slot removes nothing from the offered list. A user observes no difference.

### `entity_or_selectable_of_node` (`crates/isograph_lsp/src/entity_or_selectable.rs:41`)

Upstream has no equivalent leaf.

The exhaustive `match` gains `| IsographResolutionNode::TypeAnnotationSlot(_)` next to `| IsographResolutionNode::ListTypeAnnotation(_)` (`:99`), in the arm that returns `None`. The function reads no slot. `hover_markdown` (`crates/isograph_lsp/src/hover.rs:39`) prints the name of a leaf that has no entity or selectable.

A user observes one difference. In `[String 42]`, hover on the space between `String` and `42` prints `TypeAnnotationSlot` where it prints `ListTypeAnnotation` today.

### `literal_errors` and `item_of` (`crates/isograph_extract_typescript/src/lib.rs:96`, `:149`)

Upstream reports a missing export from inside `parse_iso_literal`, after the declaration's name parsed (`crates/isograph_lang_parser/src/parse_iso_literal.rs:201`), so a literal that failed earlier has no missing-export error.

Before:

```rust
// from crates/isograph_extract_typescript/src/lib.rs
        let (missing_export, missing_associated_function) =
            match parsed.item.as_ref().and_then(item_of) {
                Some(IsoLiteralItem::Selectable(selectable)) => (
                    // ...
                ),
                Some(IsoLiteralItem::Entity(entity)) => (
                    // ...
                ),
                Some(IsoLiteralItem::Entrypoint(_)) | None => (None, None),
            };

fn item_of(parse: &span::WithSpan<IsoLiteralParse>) -> Option<&IsoLiteralItem> {
    parse.item.item.as_ref().map(|item| item.item.reference())
}
```

After:

```rust
// from crates/isograph_extract_typescript/src/lib.rs
        let (missing_export, missing_associated_function) =
            match parsed.item.as_ref().map(item_of) {
                Ok(IsoLiteralItem::Selectable(selectable)) => (
                    // ...
                ),
                Ok(IsoLiteralItem::Entity(entity)) => (
                    // ...
                ),
                Ok(IsoLiteralItem::Entrypoint(_)) => (None, None),
                Err(_) => (None, None),
            };

fn item_of(parse: &span::WithSpan<IsoLiteralParse>) -> &IsoLiteralItem {
    parse.item.item.item.reference()
}
```

The two elided tuples do not change. For `Err` the literal has no missing-export error and no missing-function error, because which export it needs is not known. The `Err` arm is separate from the `Entrypoint` arm so that the two reasons stay distinct. `MissingParentheses` does not read the item and is still reported. A user observes no difference.

### Test code

Tests read the three fields in these places. Each rewrite is mechanical.

- `crates/isograph_parser/src/chunk.rs` (from line 1325), `arguments.rs` (from line 460), `selections.rs` (from line 138), `variables.rs` and `parse_iso_literal.rs` (helpers at lines 426 to 490, list types at lines 2389 to 3018). `assert!(items[0].item.item.is_none())` becomes `assert!(items[0].item.is_err())`. `items[0].item.extra` becomes a read through `Ok`.
- `parse_iso_literal.rs:573` and `:586` assert `parsed.item == UnparsedIsoLiteral::Empty.wrap_err()` where they assert `is_none()`.
- `parse_iso_literal.rs:4912` (`resolve_offset_of_an_unknown_keyword_is_the_slot`) and `crates/isograph_cli/src/state.rs:2298` (`hover_on_an_unknown_keyword_is_the_slot`) expect `UnparsedChunkItems` where they expect `IsoLiteralSlot`, and each is renamed for what it asserts.
- `parse_iso_literal.rs:3166` matches `UnparsedChunkItemsParent::SelectionSet(_)` for a failed selection where it matches `SelectionSlot(_)`. `:4101` reads `list.parent` of `TypeAnnotationParent::List` one segment further.
- `crates/isograph_compiler/src/wrapper.rs:88`, `directive_set.rs:194` and `:225`, and `crates/isograph_extract_typescript/src/lib.rs:439`, `:638` and `:647` read the root through `Ok`.

The parser test helpers change as follows.

Before:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    fn parsed_item(parse: &WithSpan<IsoLiteralParse>) -> Option<&IsoLiteralItem> {
        first_slot(parse)
            .item
            .as_ref()
            .map(|wrapped| wrapped.item.reference())
    }

    fn as_selection(slot: &Slot<Selection, UnparsedChunkItems>) -> &Selection {
        slot.item
            .as_ref()
            .map(|wrapped| wrapped.item.reference())
            .expect("expected a selection")
    }
```

After:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    fn parsed_item(parse: &WithSpan<IsoLiteralParse>) -> &IsoLiteralItem {
        first_slot(parse).item.item.reference()
    }

    fn as_selection(
        slot: &Result<Slot<Selection, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &Selection {
        slot.as_ref()
            .expect("the fixture's selection parses")
            .item
            .item
            .reference()
    }
```

`as_declared`, `as_entry`, `as_argument` and `as_list_value` change the same way as `as_selection`. `as_entrypoint`, `as_selectable` and `as_entity` drop their `.expect(..)` on `parsed_item`.

## Properties the change alters

- `Slot.item` is `WithSpan<T>` and no longer `Option<WithSpan<T>>`. A `Slot` always has an item.
- A list element, the interior of a list type, and the root are `Result`s. The states `item: None, extra: None` and "failed form inside a `Slot`" are not representable.
- `ListTypeAnnotation` is a newtype. Its fields `inner` and `extra` no longer exist.
- `TypeAnnotationParent::List` holds `Box<TypeAnnotationSlotPath>` and no longer `Box<ListTypeAnnotationPath>`. The path from an inner type to its list has one more segment.
- `IsographResolutionNode` has the new leaf `TypeAnnotationSlot`. A position between an inner type and its leftover resolves to that leaf and no longer to `ListTypeAnnotation`.
- The parent of the tokens of a failed chunk is the list (`SelectionSet`, `ArgumentList`, `ObjectLiteral`, `VariableDeclarationList`, `ListLiteral`) and no longer a slot. `UnparsedChunkItemsParent` has seven new variants.
- A position on a token that the failed form of a root read resolves to `UnparsedChunkItems` and no longer to `IsoLiteralSlot`.
- A failed root has no span of its own. Today its `WithSpan` holds the span of the whole literal, and only tests read it.
- `ParsedIsoLiteral.item` distinguishes an empty literal from a failed declaration. Today a failed declaration is `Some`.
- `directive_set` returns `Result<T, DirectiveSetError>`. `wrapper_of_type_annotation` returns `Result<Wrapper<EntityName>, &UnparsedChunkItems>`. `variable_type` returns `Result<Option<VariableType>, &UnparsedChunkItems>`. `reader_selection_set` and `reader_selection` return `Result`. `Scope` has a lifetime and `Scope::of` returns `Result`. `value_errors` takes `&Result<Scope, &UnparsedChunkItems>`.
- `UnknownFieldArgument` is not reported while a declaration in the selected field's variable list does not parse.
- `MissingFieldArgument` is not reported for a selection while one of its arguments does not parse.
- `UndefinedVariable` and `VariableTypeMismatch` are not reported while a declaration in the enclosing field's variable list does not parse.
- `VariableTypeMismatch` and `NullForNonNull` are not reported for the arguments of a selection while a declaration in the selected field's variable list does not parse.
- `ValidationError::DirectiveSet` is not reported while an argument of a directive in that list does not parse, and `field_directive_set` is `Err` in that case.
- `selectable_reader_selection_set` is `Err` when a selection in the field's selection set, at any depth, did not parse.

The change keeps the following properties, which a reader may expect it to alter: the flat `errors` list and every `AstError` in it, the recorded semantic tokens, every span on an item and on leftover, the six slot path aliases, the six existing slot leaves, the failure of the whole annotation on `[]`, and the `Ok(Slot)` treatment of leftover.

## Changes in order

Each change compiles and passes on its own. The first three are prefactors and change no behavior.

1. This change adds `impl ResolvePosition for Result<T, E>` to `crates/resolve_position/src/lib.rs`, with `crates/resolve_position_macros/tests/result_field.rs`. Nothing uses the impl yet.
2. `record_leftover_extra` takes `&UnparsedChunkItems`. Its two callers in `parse_stream` and `parse_one_chunk` call it inside `if let Some(extra) = slot.item.extra.as_ref()`.
3. `items_that_parsed` is added over today's element type, and every list reader in the compiler and the LSP calls it in place of `.iter().filter_map(|slot| slot.item.item.as_ref())`. The thirteen call sites are `validation.rs:351`, `:460`, `:467`, `:499`, `:523`, `:607`, `:642`, `:650`, `references.rs:97`, `:155`, `field_declaration.rs:112`, `directive_set.rs:100` and `completion.rs:128`. Its interim form is below.
4. The slot change in `isograph_parser` ships as one change. `Slot.item` is not optional, the five list types hold `Result<Slot<..>, ..>`, and `ParsedIsoLiteral.item` is a `Result`. The change includes `UnparsedIsoLiteral`, the new `UnparsedChunkItemsParent` variants, `parse_stream`, `parse_one_chunk`, `parse_each_chunk`, `parse_chunked_iso_literal`, `resolve_offset`, `every_item`, and `items_that_parsed` over the new element type. The root readers (`iso_literal_validation_errors_in_file`, `references_in_file`, `source_iso_literal_items`, `literal_errors`) and the tests change with it. `ListTypeAnnotation` keeps its two fields in this change, and `parse_bracket_interior_type` converts the `Result` it receives from `parse_one_chunk` into `BracketInteriorType { item, extra }`. The root cannot ship separately from the lists, because the root's type is `Slot` and both go through `parse_stream`. The user-visible difference is the hover leaf in a failed literal.
5. `ListTypeAnnotation` becomes the newtype, with the seventh pin, `TypeAnnotationSlotPath`, `TypeAnnotationParent`'s `#[from]`, and the leaf `TypeAnnotationSlot`. `BracketInteriorType` is deleted. `wrapper_of_type_annotation`, `wrapper_of_list` and `variable_type` return `Result`, and `selectable_of_declaration`, `Scope`'s entries, `list_named_types` and `list_type_annotation_references` read them. `Scope::of` still returns `Self` in this change.
6. `field_argument_errors` reads `declared_variables`, and `UnknownFieldArgument` is not reported for `Err`.
7. `missing_field_arguments` reads the passed arguments with `every_item`, and `MissingFieldArgument` is not reported for `Err`.
8. `Scope::of` returns `Result`, and `argument_value_errors` and `value_errors` read it.
9. `reader_selection_set` and `reader_selection` return `Result`, with `UnparsedSelectionError`.
10. `directive_set` and `from_directives` return `DirectiveSetError`, `DirectiveDeserializer` holds parsed arguments, and `directive_set_error` reports nothing for `UnparsedArgument`.
11. The section "`Slot<T, E>` is two independent `Option`s" is removed from `refactors/pending/parser-minor-improvements.md`.

The interim form of `items_that_parsed` in change 3:

```rust
// from crates/isograph_parser/src/chunk.rs
/// The item of each slot that parsed, in source order. A slot that did not parse
/// contributes nothing.
pub fn items_that_parsed<T, E>(
    slots: &[WithSpan<Slot<T, E>>],
) -> impl Iterator<Item = &WithSpan<T>> {
    slots.iter().filter_map(|slot| slot.item.item.as_ref())
}
```

Changes 6 to 10 are independent of each other. Each one moves one reader off `items_that_parsed` and onto a `Result`, and carries the behavior difference that its reader subsection names.

## Open questions

### The name `Slot`

Upstream has no slot.

- Option A is held. `Slot<T, E>` stays the struct and is the `Ok` payload. A list element is written `Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>` in the five list types, `ListTypeAnnotation`, `ParsedItems`, and four parser function signatures. No existing name changes its meaning, and the six `*SlotPath` aliases keep pointing at `Slot`.
- Option B makes `Slot` the name of the `Result`: `pub type Slot<T, E> = Result<ParsedSlot<T, E>, E>`, and the struct is renamed (`ParsedSlot` is a placeholder). The list types keep `Vec<WithSpan<Slot<T, UnparsedChunkItems>>>` unchanged. The six `*SlotPath` aliases and six `IsographResolutionNode::*Slot` leaves then name a path to a struct that is no longer called `Slot`, or they are renamed as well.

Option A is held because a rename needs the owner's request, and because Option B changes what every existing use of the word `Slot` refers to.

### A literal that did not parse, and "is not defined"

Upstream skips an unparsed literal when it collects declarations (`crates/isograph_schema/src/memoized/client_declaration_access.rs:77`) and still reports undefined entities and selectables in the other literals. Its comment says the declaration's parent and name should be recovered in the future.

`UnknownEntity` and `UnknownSelectable` are conclusions from an absence in the set of all declarations, and `source_iso_literal_items` computes that set. Under the rule of this doc, that set is `Err` when any literal in any file is `Err`. A literal is `Err` only when its declaration form failed (`fieldd Query.foo`, or a missing name). A declaration whose selection set has a failed selection is `Ok` and is in the set.

- Option A is held. `source_iso_literal_items` skips `Err`, as upstream does and as it does today. A selection of a field whose literal is `Err` is reported as unknown, next to the parse error in the declaring file. No code changes beyond the subsection above.
- In Option B `source_iso_literal_items` yields `Result`s, `entity_definitions` and `selectable_definitions` return an error when any literal is `Err`, and `UnknownEntity`, `UnknownSelectable` and go-to-definition decline in that case. The cost is that one `Err` literal, anywhere in the project, removes every "is not defined" diagnostic in every file until it is fixed, and the definition memos gain a dependency on whether every literal parsed.
- In Option C the parser recovers the name of a failed declaration (`field Query.foo` followed by text that did not parse), `UnparsedIsoLiteral::Tokens` gains that name, and the set marks the name as declared with an unparsed body. This is the restructuring upstream's comment asks for. It needs a partial-declaration type and is a separate doc.

Option A is held because it is upstream's behavior and because Option B's cost is paid whenever any literal in the project is `Err`. Option C removes the false "is not defined" report without that cost, and it is larger than this doc.
