use common_lang_types::{Diagnostic, LiteralSpan};
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::{PathLink, PositionResolutionPath};
use resolve_position_macros::ResolvePosition;
use safe_peekable::{IntoSafePeekable, SafePeekable};
use span::{Span, WithSpan, WithSpanPostfix};
use thiserror::Error;

use crate::{
    AliasedSelection, Argument, ArgumentListPath, ArgumentSlotPath, BracketItem, BracketKind,
    BracketToken, Bracketed, CloseBracket, Expectation, IsoLiteralItem, IsoLiteralParsePath,
    IsographResolutionNode, IsographSemanticToken, ListLiteralPath, ListLiteralValue,
    ListLiteralValueSlotPath, MatchArm, MatchArmSlotPath, MatchArmsPath, MatchedBrackets,
    NonBracketToken, NonBracketTokenKind, ObjectEntry, ObjectEntrySlotPath, ObjectLiteralPath,
    OpenBracket, PayloadValue, PayloadValueSlotPath, RecordDeclarationPath, RecordKeyDeclaration,
    RecordKeyDeclarationSlotPath, RecordedToken, SelectionSetPath, SelectionSlotPath, SplitToken,
    TypeAnnotation, TypeArgumentListPath, TypeArgumentSlotPath, TypeParameterListPath,
    TypeParameterNameWrapper, TypeParameterSlotPath, VariableDeclaration,
    VariableDeclarationListPath, VariableDeclarationSlotPath, VariantDeclaration,
    VariantDeclarationSlotPath, VariantListPath, WrappedTypeItem, WrappedTypeItemSlotPath,
    WrappedTypePath, WrappedValuePath,
    chunk_stream::{ChunkStream, ItemCursor, NextLine},
    leftover_token,
};

/// The items of an iso literal. The root level is not split into chunks.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    parent_type = (),
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
)]
pub struct ChunkedRoot(
    #[resolve_field]
    #[parent_variant(Root)]
    pub Vec<WithSpan<ChunkContentItem>>,
);

/// The chunks of a group's interior, in order. Line breaks at the start of the
/// interior are dropped. A comma with no item before it is reported as a
/// `CommaWithoutItem` error and is not part of the level.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkedGroupPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ChunkedLevel(#[resolve_field] pub Vec<WithSpan<Chunk>>);

/// A maximal run of a level's items that contains no separator, and the
/// separator, if any, that ends the run.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkedLevelPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Chunk {
    #[resolve_field]
    #[parent_variant(Chunk, recursive)]
    contents: NonEmpty<WithSpan<ChunkContentItem>>,
    #[resolve_field]
    trailing_separator: Option<WithSpan<ChunkSeparator>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum ChunkContentItem {
    NonBracket(NonBracketToken),
    Group(ChunkedGroup),
    UnclosedAngle(UnclosedAngle),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct UnclosedAngle(pub Span);
pub type UnclosedAnglePath<'a> =
    PositionResolutionPath<&'a UnclosedAngle, ChunkContentItemParent<'a>>;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkContentItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ChunkedGroup {
    #[resolve_field]
    pub opening: WithSpan<OpenBracket>,
    #[resolve_field]
    pub children: WithSpan<ChunkedLevel>,
    #[resolve_field]
    pub closing: Option<WithSpan<CloseBracket>>,
}

/// Line breaks and at most one comma, in source order. A position on any of
/// these tokens resolves to the separator.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ChunkPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ChunkSeparator(pub NonEmpty<WithSpan<SeparatorToken>>);

impl ChunkSeparator {
    fn has_blank_line(&self) -> bool {
        self.0.iter().zip(self.0.tail()).any(|(left, right)| {
            left.item == SeparatorToken::LineBreak && right.item == SeparatorToken::LineBreak
        })
    }

    fn only_line_breaks(&self) -> bool {
        self.0
            .iter()
            .all(|token| token.item == SeparatorToken::LineBreak)
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SeparatorToken {
    Comma,
    LineBreak,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
#[error("A comma with no item before it.")]
pub(crate) struct CommaWithoutItem(pub Span);

#[derive(Debug)]
pub enum ChunkContentItemParent<'a> {
    Root(ChunkedRootPath<'a>),
    Chunk(PathLink<'a, ChunkPath<'a>>),
    Unparsed(UnparsedChunkItemsPath<'a>),
}

pub type ChunkedRootPath<'a> = PositionResolutionPath<&'a ChunkedRoot, ()>;

pub type ChunkedGroupPath<'a> =
    PositionResolutionPath<&'a ChunkedGroup, ChunkContentItemParent<'a>>;

pub type ChunkedLevelPath<'a> = PositionResolutionPath<&'a ChunkedLevel, ChunkedGroupPath<'a>>;

pub type ChunkPath<'a> = PositionResolutionPath<&'a Chunk, ChunkedLevelPath<'a>>;

pub type ChunkSeparatorPath<'a> = PositionResolutionPath<&'a ChunkSeparator, ChunkPath<'a>>;

pub type NonBracketTokenPath<'a> =
    PositionResolutionPath<&'a NonBracketToken, ChunkContentItemParent<'a>>;

pub type OpenBracketPath<'a> = PositionResolutionPath<&'a OpenBracket, ChunkedGroupPath<'a>>;
pub type CloseBracketPath<'a> = PositionResolutionPath<&'a CloseBracket, ChunkedGroupPath<'a>>;

type LevelItems<'a> = SafePeekable<std::slice::Iter<'a, WithSpan<BracketItem>>>;

impl ChunkedLevel {
    pub(crate) fn parse_each_chunk<P>(
        &self,
        parent: &mut ItemCursor<'_>,
        leftover: Expectation,
        parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, Diagnostic<LiteralSpan>>,
    ) -> Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>> {
        self.parse_chunks_with_continuation(parent, leftover, parse_item, |_| false)
    }

    /// Each item can end with a description, which can stand on the next line.
    pub(crate) fn parse_described_chunks<P>(
        &self,
        parent: &mut ItemCursor<'_>,
        bracket: BracketKind,
        parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, Diagnostic<LiteralSpan>>,
    ) -> Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>> {
        self.parse_chunks_with_continuation(
            parent,
            Expectation::Separator(bracket),
            parse_item,
            starts_with_string,
        )
    }

    fn parse_chunks_with_continuation<P>(
        &self,
        parent: &mut ItemCursor<'_>,
        leftover: Expectation,
        parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, Diagnostic<LiteralSpan>>,
        continues_line: impl Fn(&ChunkContentItem) -> bool,
    ) -> Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>> {
        let mut chunks = self.0.iter().peekable();
        let mut slots = Vec::with_capacity(self.0.len());
        while let Some(chunk) = chunks.next() {
            let chunk = chunk.item.reference();
            let next_line = chunks
                .peek()
                .copied()
                .filter(|next| {
                    continues_line(next.item.contents.first().item.reference())
                        && chunk
                            .trailing_separator
                            .as_ref()
                            .is_some_and(|separator| separator.item.only_line_breaks())
                })
                .map(|next| next.item.reference());
            let next_contents = next_line.map(|next| next.contents.reference());
            let mut stream = parent.stream_chunk(chunk.contents.reference(), next_contents);
            let slot = parse_stream(&mut stream, leftover, &parse_item, || {
                let mut items = chunk.contents.clone();
                items.extend(next_contents.into_iter().flatten().cloned());
                items
            });
            let continuation = match stream.next_line() {
                NextLine::PartOfItem => next_line,
                NextLine::ItsOwnItem => None,
            };
            if continuation.is_some() {
                chunks.next();
            }
            let separator = continuation.unwrap_or(chunk).trailing_separator.as_ref();
            if slot.item.is_ok() && chunks.peek().is_some() {
                let token = if separator.is_some_and(|separator| separator.item.has_blank_line()) {
                    RecordedToken::blank_line()
                } else {
                    RecordedToken::separator()
                };
                parent.tokens().push(token);
            }
            slots.push(slot);
        }
        slots
    }
}

fn starts_with_string(item: &ChunkContentItem) -> bool {
    matches!(
        item,
        ChunkContentItem::NonBracket(NonBracketToken(
            NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral
        ))
    )
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnparsedChunkItemsParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct UnparsedChunkItems(
    #[resolve_field]
    #[parent_variant(Unparsed)]
    pub NonEmpty<WithSpan<ChunkContentItem>>,
);

impl UnparsedChunkItems {
    pub(crate) fn span(&self) -> Span {
        Span::join(self.0.first().location, self.0.last().location)
    }
}

/// A `*Slot` holds the suffix after a parsed item. Other variants hold
/// unread items after a failure, or the whole chunk if none remain.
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
    MatchArms(MatchArmsPath<'a>),
    MatchArmSlot(MatchArmSlotPath<'a>),
    VariableDeclarationList(VariableDeclarationListPath<'a>),
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    WrappedValue(WrappedValuePath<'a>),
    PayloadValueSlot(PayloadValueSlotPath<'a>),
    ListLiteral(ListLiteralPath<'a>),
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
    TypeArgumentList(TypeArgumentListPath<'a>),
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    TypeParameterList(TypeParameterListPath<'a>),
    TypeParameterSlot(TypeParameterSlotPath<'a>),
    WrappedType(WrappedTypePath<'a>),
    WrappedTypeItemSlot(WrappedTypeItemSlotPath<'a>),
    RecordDeclaration(RecordDeclarationPath<'a>),
    RecordKeyDeclarationSlot(RecordKeyDeclarationSlotPath<'a>),
    VariantList(VariantListPath<'a>),
    VariantDeclarationSlot(VariantDeclarationSlotPath<'a>),
}

pub type UnparsedChunkItemsPath<'a> =
    PositionResolutionPath<&'a UnparsedChunkItems, UnparsedChunkItemsParent<'a>>;

/// A parsed item and the tokens of the same chunk that the item did not read.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<IsoLiteralItem, UnparsedChunkItems>, ()),
        (<Argument, UnparsedChunkItems>, ArgumentListPath<'a>),
        (<ObjectEntry, UnparsedChunkItems>, ObjectLiteralPath<'a>),
        (<AliasedSelection, UnparsedChunkItems>, SelectionSetPath<'a>),
        (<MatchArm, UnparsedChunkItems>, MatchArmsPath<'a>),
        (<VariableDeclaration, UnparsedChunkItems>, VariableDeclarationListPath<'a>),
        (<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>),
        (<ListLiteralValue, UnparsedChunkItems>, ListLiteralPath<'a>),
        (<TypeAnnotation, UnparsedChunkItems>, TypeArgumentListPath<'a>),
        (<TypeParameterNameWrapper, UnparsedChunkItems>, TypeParameterListPath<'a>),
        (<WrappedTypeItem, UnparsedChunkItems>, WrappedTypePath<'a>),
        (<RecordKeyDeclaration, UnparsedChunkItems>, RecordDeclarationPath<'a>),
        (<VariantDeclaration, UnparsedChunkItems>, VariantListPath<'a>),
    ]
)]
pub struct Slot<T, E> {
    #[resolve_field]
    #[parent_from]
    pub item: WithSpan<T>,
    #[resolve_field]
    #[parent_from]
    pub extra: Option<WithSpan<E>>,
    pub end: SlotEnd,
}

/// What ends the text of a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotEnd {
    /// A separator, or the end of the list.
    Separator,
    /// An unclosed bracket, which holds the items after it.
    UnclosedBracket,
}

/// Returns the item of every slot in source order. `None` when a slot did not
/// parse, or when an unclosed bracket can hold more items of the list.
pub fn every_item<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> Option<Vec<&'a WithSpan<T>>> {
    slots
        .into_iter()
        .map(|slot| match slot.item.reference() {
            Ok(Slot {
                item,
                end: SlotEnd::Separator,
                ..
            }) => item.wrap_some(),
            Ok(Slot {
                end: SlotEnd::UnclosedBracket,
                ..
            })
            | Err(_) => None,
        })
        .collect()
}

pub fn items_that_parsed<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> impl Iterator<Item = &'a WithSpan<T>> {
    slots
        .into_iter()
        .filter_map(|slot| slot.item.as_ref().ok())
        .map(|parsed| parsed.item.reference())
}

/// The items whose position in the list is known. Text that did not parse can
/// hold an item, so an item in front of such text is the last one.
pub fn positioned_items<T, E>(
    slots: &[WithSpan<Result<Slot<T, E>, E>>],
) -> impl Iterator<Item = &WithSpan<T>> {
    let known = slots
        .split_inclusive(|slot| {
            !slot
                .item
                .as_ref()
                .is_ok_and(|parsed| parsed.extra.is_none())
        })
        .next();
    items_that_parsed(known.into_iter().flatten())
}

fn record_leftover_item(tokens: &mut Vec<RecordedToken>, item: &WithSpan<ChunkContentItem>) {
    match item.item.reference() {
        ChunkContentItem::NonBracket(token) => {
            record_leftover_span(
                tokens,
                leftover_token(SplitToken::NonBracket(token.0)),
                item.location,
            );
        }
        ChunkContentItem::UnclosedAngle(opening) => record_leftover_span(
            tokens,
            IsographSemanticToken::AngleBracket.wrap_some(),
            opening.0,
        ),
        ChunkContentItem::Group(group) => {
            record_leftover_span(
                tokens,
                leftover_token(SplitToken::Bracket(BracketToken::Open(
                    group.opening.item.0,
                ))),
                group.opening.location,
            );
            for chunk in group.children.item.0.reference() {
                record_leftover_items(tokens, chunk.item.contents.reference());
            }
            if let Some(closing) = group.closing {
                record_leftover_span(
                    tokens,
                    leftover_token(SplitToken::Bracket(BracketToken::Close(closing.item.0))),
                    closing.location,
                );
            }
        }
    }
}

fn record_leftover_items(
    tokens: &mut Vec<RecordedToken>,
    items: &NonEmpty<WithSpan<ChunkContentItem>>,
) {
    for item in items.iter() {
        record_leftover_item(tokens, item);
    }
}

fn record_leftover_span(
    tokens: &mut Vec<RecordedToken>,
    role: Option<IsographSemanticToken>,
    span: Span,
) {
    if let Some(role) = role {
        tokens.push(RecordedToken::new(role, span));
    }
}

pub(crate) fn parse_stream<P>(
    stream: &mut ChunkStream<'_>,
    leftover: Expectation,
    parse: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, Diagnostic<LiteralSpan>>,
    failed_extra: impl FnOnce() -> NonEmpty<WithSpan<ChunkContentItem>>,
) -> WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>> {
    match stream.cursor().spanning(parse) {
        Ok(item) => {
            let extra = match stream.remaining_contents() {
                None => None,
                Some(remaining) => {
                    stream.cursor().report_leftover(leftover, remaining.first());
                    let extra = UnparsedChunkItems(remaining);
                    let leftover_span = extra.span();
                    record_leftover_items(stream.tokens(), extra.0.reference());
                    extra.with_span(leftover_span).wrap_some()
                }
            };
            let location = match extra.as_ref() {
                None => item.location,
                Some(extra) => Span::join(item.location, extra.location),
            };
            let end = match extra.as_ref() {
                None => stream.cursor().slot_end(),
                Some(extra) => SlotEnd::after(extra.item.0.last().item.reference()),
            };
            Slot { item, extra, end }.wrap_ok().with_span(location)
        }
        Err(reason) => {
            stream.cursor().report_error(reason);
            let unparsed = match stream.remaining_contents() {
                Some(remaining) => {
                    let extra = UnparsedChunkItems(remaining);
                    record_leftover_items(stream.tokens(), extra.0.reference());
                    extra
                }
                None => UnparsedChunkItems(failed_extra()),
            };
            let location = unparsed.span();
            unparsed.wrap_err().with_span(location)
        }
    }
}

pub(crate) fn chunk(
    tree: &WithSpan<MatchedBrackets>,
) -> (WithSpan<ChunkedRoot>, Vec<CommaWithoutItem>) {
    let mut errors = Vec::new();
    let contents = tree
        .item
        .0
        .iter()
        .filter_map(|item| {
            to_content(item, &mut errors).map(|content| content.with_span(item.location))
        })
        .collect();
    (ChunkedRoot(contents).with_span(tree.location), errors)
}

pub(crate) fn chunk_level(
    level: &MatchedBrackets,
    errors: &mut Vec<CommaWithoutItem>,
) -> ChunkedLevel {
    let mut items = level.0.iter().safe_peekable();
    let mut out = Vec::new();
    while let Some(absorbed) = absorb_chunk(&mut items, errors) {
        match absorbed {
            Absorbed::Chunk(chunk) => out.push(chunk),
            Absorbed::CommaWithoutItem(comma) => errors.push(CommaWithoutItem(comma)),
        }
    }
    ChunkedLevel(out)
}

fn separator_token(kind: NonBracketTokenKind) -> Option<SeparatorToken> {
    match kind {
        NonBracketTokenKind::Comma => SeparatorToken::Comma.wrap_some(),
        NonBracketTokenKind::LineBreak => SeparatorToken::LineBreak.wrap_some(),
        _ => None,
    }
}

fn separator_of(item: &WithSpan<BracketItem>) -> Option<SeparatorToken> {
    match item.item.reference() {
        BracketItem::Raw(token) => separator_token(token.0),
        BracketItem::Bracketed(_) | BracketItem::UnclosedAngle(_) | BracketItem::UnmatchedClose => {
            None
        }
    }
}

enum Absorbed {
    Chunk(WithSpan<Chunk>),
    CommaWithoutItem(Span),
}

/// Returns `None` at the end of the level. A chunk's separator ends before a
/// second comma, so that comma becomes the next `CommaWithoutItem`.
fn absorb_chunk(
    items: &mut LevelItems<'_>,
    errors: &mut Vec<CommaWithoutItem>,
) -> Option<Absorbed> {
    let first = loop {
        let peek = items.peek()?;
        match separator_of(peek.view()) {
            Some(SeparatorToken::Comma) => {
                let comma = peek.commit().location;
                drain_dropped_boundary(items);
                return Absorbed::CommaWithoutItem(comma).wrap_some();
            }
            Some(SeparatorToken::LineBreak) => {
                peek.commit();
            }
            None => {
                let item = peek.commit();
                if let Some(content) = to_content(item, errors) {
                    break content.with_span(item.location);
                }
            }
        }
    };
    let mut span = first.location;
    let mut contents = NonEmpty::new(first);
    while let Some(peek) = items.peek() {
        let Some(content_item) = as_content(peek.view(), errors) else {
            break;
        };
        let item = peek.commit();
        span = Span::join(span, item.location);
        contents.push(content_item.with_span(item.location));
    }

    let mut separators: Option<NonEmpty<WithSpan<SeparatorToken>>> = None;
    while let Some(peek) = items.peek() {
        if matches!(peek.view().item, BracketItem::UnmatchedClose) {
            peek.commit();
            continue;
        }
        let Some(separator) = separator_of(peek.view()) else {
            break;
        };
        if separator == SeparatorToken::Comma
            && separators.as_ref().is_some_and(|absorbed| {
                absorbed
                    .iter()
                    .any(|token| token.item == SeparatorToken::Comma)
            })
        {
            break;
        }
        let item = peek.commit();
        let token = separator.with_span(item.location);
        match &mut separators {
            None => separators = NonEmpty::new(token).wrap_some(),
            Some(absorbed) => absorbed.push(token),
        }
    }

    let trailing_separator = separators.map(|separators| {
        let location = Span::join(separators.first().location, separators.last().location);
        ChunkSeparator(separators).with_span(location)
    });
    let span = match trailing_separator.reference() {
        Some(separator) => Span::join(span, separator.location),
        None => span,
    };
    Absorbed::Chunk(
        Chunk {
            contents,
            trailing_separator,
        }
        .with_span(span),
    )
    .wrap_some()
}

fn to_content(
    item: &WithSpan<BracketItem>,
    errors: &mut Vec<CommaWithoutItem>,
) -> Option<ChunkContentItem> {
    match item.item.reference() {
        BracketItem::Raw(token) => ChunkContentItem::NonBracket(token.dereference()),
        BracketItem::UnclosedAngle(opening) => {
            ChunkContentItem::UnclosedAngle(UnclosedAngle(opening.dereference()))
        }
        BracketItem::Bracketed(group) => ChunkContentItem::Group(chunk_group(group, errors)),
        BracketItem::UnmatchedClose => return None,
    }
    .wrap_some()
}

fn as_content(
    item: &WithSpan<BracketItem>,
    errors: &mut Vec<CommaWithoutItem>,
) -> Option<ChunkContentItem> {
    match separator_of(item) {
        Some(_) => None,
        None => to_content(item, errors),
    }
}

/// Drops the line breaks after a comma that has no item before it. A further
/// comma is left for the next `CommaWithoutItem`.
fn drain_dropped_boundary(items: &mut LevelItems<'_>) {
    while let Some(peek) = items.peek() {
        if separator_of(peek.view()) != SeparatorToken::LineBreak.wrap_some() {
            break;
        }
        peek.commit();
    }
}

fn chunk_group(group: &Bracketed, errors: &mut Vec<CommaWithoutItem>) -> ChunkedGroup {
    ChunkedGroup {
        opening: group.opening,
        children: chunk_level(group.children.item.reference(), errors)
            .with_span(group.children.location),
        closing: group.closing,
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;
    use resolve_position::ResolvePosition;

    use super::*;
    use crate::{
        BracketError, BracketKind, DeclarationOrReference, Expectation, Found,
        IsographSemanticToken, NonBracketTokenKind,
        chunk_stream::ItemCursor,
        match_brackets,
        parsed_items::{ParsedItems, as_parsed, expected, parsed_items, span_of},
        tokenize,
    };
    use BracketKind::Brace;
    use Expectation::Separator;
    use NonBracketTokenKind::{Comma, Identifier, LineBreak, Period};

    fn tree(literal: &str) -> (WithSpan<MatchedBrackets>, Vec<BracketError>) {
        match_brackets(tokenize(literal), literal.len() as u32)
    }

    fn chunked(literal: &str) -> WithSpan<ChunkedRoot> {
        let (brackets, bracket_errors) = tree(literal);
        assert_eq!(bracket_errors, vec![]);
        let (chunked, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![]);
        chunked
    }

    fn chunked_with_commas(literal: &str) -> (WithSpan<ChunkedRoot>, Vec<CommaWithoutItem>) {
        let (brackets, bracket_errors) = tree(literal);
        assert_eq!(bracket_errors, vec![]);
        chunk(brackets.reference())
    }

    fn chunk_span(chunk: &Chunk) -> Span {
        let contents = Span::join(
            chunk.contents.first().location,
            chunk.contents.last().location,
        );
        match chunk.trailing_separator.reference() {
            Some(separator) => Span::join(contents, separator.location),
            None => contents,
        }
    }

    fn render_chunk<'a>(literal: &'a str, chunk: &Chunk) -> &'a str {
        let span = chunk_span(chunk);
        &literal[span.start as usize..span.end as usize]
    }

    fn content_item(chunk: &Chunk, index: usize) -> &ChunkContentItem {
        chunk.contents[index].item.reference()
    }

    fn root_kinds(chunked: &WithSpan<ChunkedRoot>) -> Vec<NonBracketTokenKind> {
        chunked
            .item
            .0
            .iter()
            .map(|item| as_non_bracket(item.item.reference()).0)
            .collect()
    }

    fn rendered_chunks<'a>(literal: &'a str, group: &ChunkedGroup) -> Vec<&'a str> {
        group
            .children
            .item
            .0
            .iter()
            .map(|chunk| render_chunk(literal, chunk.item.reference()))
            .collect()
    }

    fn as_group(item: &ChunkContentItem) -> &ChunkedGroup {
        match item {
            ChunkContentItem::Group(group) => group,
            other => panic!("expected a group, got {other:?}"),
        }
    }

    fn as_non_bracket(item: &ChunkContentItem) -> NonBracketToken {
        match item {
            ChunkContentItem::NonBracket(token) => *token,
            other => panic!("expected a non-bracket token, got {other:?}"),
        }
    }

    #[test]
    fn comma_without_item_displays() {
        assert_eq!(
            CommaWithoutItem(Span::new(0, 1)).to_string(),
            "A comma with no item before it.",
        );
    }

    #[test]
    fn a_selection_set_splits_on_commas_and_line_breaks() {
        let text = "foo { bar, baz\nqux }";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 2);
        as_non_bracket(&tree.item.0[0].item);
        let brace = as_group(&tree.item.0[1].item);
        let interior = brace.children.item.0.reference();
        assert_eq!(interior.len(), 3);
        assert_eq!(render_chunk(text, interior[0].item.reference()), "bar,");
        assert_eq!(render_chunk(text, interior[1].item.reference()), "baz\n");
        assert_eq!(render_chunk(text, interior[2].item.reference()), "qux");
    }

    #[test]
    fn a_comma_inside_angle_brackets_does_not_split_a_chunk() {
        let text = "(r: Result<A, B>)";
        let tree = chunked(text);
        let interior = as_group(&tree.item.0[0].item).children.item.0.reference();
        assert_eq!(interior.len(), 1);
        assert_eq!(
            render_chunk(text, interior[0].item.reference()),
            "r: Result<A, B>"
        );
    }

    #[test]
    fn multiple_groups_share_one_chunk_and_empty_interiors_are_zero_chunks() {
        let text = "foo { } { }";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 3);
        as_non_bracket(&tree.item.0[0].item);
        assert_eq!(as_group(&tree.item.0[1].item).children.item.0.len(), 0);
        assert_eq!(as_group(&tree.item.0[2].item).children.item.0.len(), 0);
    }

    #[test]
    fn an_empty_brace_group_has_an_empty_interior_level() {
        let text = "{}";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 1);
        let brace = as_group(&tree.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 0);
        assert_eq!(
            brace.children.location,
            Span::new(span_of(text, "{").end, span_of(text, "}").start)
        );
    }

    #[test]
    fn commas_and_line_breaks_are_equivalent_separators() {
        let comma = chunked("a, b");
        let linebreak = chunked("a\nb");
        assert_eq!(comma.item.0.len(), 3);
        assert_eq!(linebreak.item.0.len(), 3);
        as_non_bracket(&comma.item.0[0].item);
        assert_eq!(
            as_non_bracket(&comma.item.0[1].item).0,
            NonBracketTokenKind::Comma
        );
        as_non_bracket(&comma.item.0[2].item);
        as_non_bracket(&linebreak.item.0[0].item);
        assert_eq!(
            as_non_bracket(&linebreak.item.0[1].item).0,
            NonBracketTokenKind::LineBreak
        );
        as_non_bracket(&linebreak.item.0[2].item);
    }

    #[test]
    fn captured_line_breaks_make_no_chunk() {
        let text = "\n\na, b\n";
        let tree = chunked(text);
        assert_eq!(
            root_kinds(tree.reference()),
            vec![
                LineBreak, LineBreak, Identifier, Comma, Identifier, LineBreak
            ]
        );
        assert_eq!(tree.location, Span::from_usize(0, text.len()));

        let interior = "foo {\n bar\n}";
        let tree = chunked(interior);
        let brace = as_group(&tree.item.0[1].item);
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(
            render_chunk(interior, brace.children.item.0[0].item.reference()),
            "bar\n"
        );
    }

    #[test]
    fn a_comma_before_the_first_item_is_an_error() {
        let text = "\n, a";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, vec![]);
        assert_eq!(chunked.item.0.len(), 3);
        assert_eq!(
            as_non_bracket(&chunked.item.0[0].item).0,
            NonBracketTokenKind::LineBreak
        );
        assert_eq!(
            as_non_bracket(&chunked.item.0[1].item).0,
            NonBracketTokenKind::Comma
        );
        as_non_bracket(&chunked.item.0[2].item);
    }

    #[test]
    fn a_second_comma_after_line_breaks_is_an_error() {
        let text = "a,\n\n,b";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, vec![]);
        assert_eq!(
            root_kinds(chunked.reference()),
            vec![Identifier, Comma, LineBreak, LineBreak, Comma, Identifier]
        );
    }

    #[test]
    fn a_dropped_boundarys_line_break_goes_with_its_comma() {
        let text = "a,,\nb";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, vec![]);
        assert_eq!(
            root_kinds(chunked.reference()),
            vec![Identifier, Comma, Comma, LineBreak, Identifier]
        );
        match chunked.resolve((), span_of(text, "\n")) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::LineBreak);
                match token.parent.reference() {
                    ChunkContentItemParent::Root(_) => {}
                    parent => panic!("expected a root parent, got {parent:?}"),
                }
            }
            node => panic!("expected the line break, got {node:?}"),
        }
    }

    #[test]
    fn doubled_leading_commas_are_two_errors_in_order() {
        let text = ",,a";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, vec![]);
        assert_eq!(
            root_kinds(chunked.reference()),
            vec![Comma, Comma, Identifier]
        );
    }

    #[test]
    fn a_trailing_doubled_comma_keeps_the_item() {
        let text = "a, ,";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, vec![]);
        assert_eq!(
            root_kinds(chunked.reference()),
            vec![Identifier, Comma, Comma]
        );
    }

    #[test]
    fn an_interior_comma_without_item_resolves_to_its_level() {
        let text = "foo {,}";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, CommaWithoutItem(span_of(text, ",")).wrap_vec());
        assert_eq!(chunked.item.0.len(), 2);
        let brace = as_group(&chunked.item.0[1].item);
        assert_eq!(brace.children.item.0.len(), 0);
        match chunked.resolve((), span_of(text, ",")) {
            IsographResolutionNode::ChunkedLevel(level) => {
                assert_eq!(level.parent.inner.opening.item.0, Brace);
            }
            node => panic!("expected the interior level, got {node:?}"),
        }
    }

    #[test]
    fn an_interior_comma_then_an_item_keeps_the_item() {
        let text = "{, a }";
        let (chunked, errors) = chunked_with_commas(text);
        assert_eq!(errors, CommaWithoutItem(span_of(text, ",")).wrap_vec());
        assert_eq!(chunked.item.0.len(), 1);
        let brace = as_group(&chunked.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(
            render_chunk(text, brace.children.item.0[0].item.reference()),
            "a"
        );
    }

    #[test]
    fn a_list_trailing_comma_is_not_a_chunking_error() {
        let text = "foo { a, }";
        let chunked = chunked(text);
        let brace = as_group(&chunked.item.0[1].item);
        assert_eq!(rendered_chunks(text, brace), "a,".wrap_vec());
    }

    #[test]
    fn an_interior_splits_on_commas_and_line_breaks_the_same_way() {
        let text = "{ a, b }";
        let comma = chunked(text);
        let brace = as_group(&comma.item.0[0].item);
        assert_eq!(rendered_chunks(text, brace), vec!["a,", "b"]);

        let text = "{ a\nb }";
        let linebreak = chunked(text);
        let brace = as_group(&linebreak.item.0[0].item);
        assert_eq!(rendered_chunks(text, brace), vec!["a\n", "b"]);
    }

    #[test]
    fn an_interior_line_break_before_a_group_splits_the_selection() {
        let text = "{ foo\n{ bar } }";
        let tree = chunked(text);
        let brace = as_group(&tree.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 2);
        as_non_bracket(content_item(brace.children.item.0[0].item.reference(), 0));
        as_group(content_item(brace.children.item.0[1].item.reference(), 0));
    }

    #[test]
    fn an_interior_non_separator_run_stays_in_one_chunk() {
        let text = "{ bar, baz watttt, qux }";
        let tree = chunked(text);
        let brace = as_group(&tree.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 3);
        let middle = brace.children.item.0[1].item.reference();
        assert_eq!(middle.contents.len(), 2);
        assert_eq!(render_chunk(text, middle), "baz watttt,");
    }

    #[test]
    fn an_interior_dropped_boundarys_line_break_goes_with_its_comma() {
        let text = "{ a,,\nb }";
        let (chunked, errors) = chunked_with_commas(text);
        let commas = span_of(text, ",,");
        assert_eq!(
            errors,
            CommaWithoutItem(Span::new(commas.start + 1, commas.end)).wrap_vec()
        );
        let brace = as_group(&chunked.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 2);
        assert_eq!(
            render_chunk(text, brace.children.item.0[0].item.reference()),
            "a,"
        );
        assert_eq!(
            render_chunk(text, brace.children.item.0[1].item.reference()),
            "b"
        );
    }

    #[test]
    fn an_interior_trailing_doubled_comma_keeps_the_item() {
        let text = "{ a, , }";
        let (chunked, errors) = chunked_with_commas(text);
        let anchor = span_of(text, ", ,");
        assert_eq!(
            errors,
            CommaWithoutItem(Span::new(anchor.end - 1, anchor.end)).wrap_vec()
        );
        let brace = as_group(&chunked.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(
            render_chunk(text, brace.children.item.0[0].item.reference()),
            "a,"
        );
    }

    #[test]
    fn an_interior_doubled_leading_commas_are_two_errors_in_order() {
        let text = "{,,a }";
        let (chunked, errors) = chunked_with_commas(text);
        let commas = span_of(text, ",,");
        assert_eq!(
            errors,
            vec![
                CommaWithoutItem(Span::new(commas.start, commas.start + 1)),
                CommaWithoutItem(Span::new(commas.start + 1, commas.end)),
            ]
        );
        let brace = as_group(&chunked.item.0[0].item);
        assert_eq!(brace.children.item.0.len(), 1);
        assert_eq!(
            render_chunk(text, brace.children.item.0[0].item.reference()),
            "a"
        );
    }

    #[test]
    fn a_captured_line_break_resolves_to_its_level() {
        let text = "\nfoo {\n bar }";
        let tree = chunked(text);
        match tree.resolve((), Span::new(0, 1)) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::LineBreak);
                match token.parent.reference() {
                    ChunkContentItemParent::Root(_) => {}
                    parent => panic!("expected a root parent, got {parent:?}"),
                }
            }
            node => panic!("expected the line break, got {node:?}"),
        }
    }

    #[test]
    fn a_line_break_before_a_group_stays_in_the_unpartitioned_sequence() {
        let text = "foo\n{ bar }";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 3);
        as_non_bracket(&tree.item.0[0].item);
        assert_eq!(
            as_non_bracket(&tree.item.0[1].item).0,
            NonBracketTokenKind::LineBreak
        );
        as_group(&tree.item.0[2].item);
    }

    #[test]
    fn a_stray_closer_keeps_the_following_root_item() {
        let text = "a ) b";
        let (brackets, errors) = tree(text);
        match errors.as_slice() {
            [BracketError::UnmatchedClose(close)] => {
                assert_eq!(close.item.0, BracketKind::Parenthesis);
                assert_eq!(close.location, span_of(text, ")"));
            }
            errors => panic!("expected exactly the unmatched close, got {errors:?}"),
        }
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![]);
        assert_eq!(tree.item.0.len(), 2);
        assert_eq!(tree.item.0[1].location, span_of(text, "b"));
        assert_eq!(
            as_non_bracket(&tree.item.0[0].item).0,
            NonBracketTokenKind::Identifier
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "a"));
    }

    #[test]
    fn an_unclosed_brace_keeps_its_contents() {
        let text = "foo { bar";
        let (brackets, errors) = tree(text);
        match errors.as_slice() {
            [BracketError::UnmatchedOpen(open)] => {
                assert_eq!(open.item.0, Brace);
                assert_eq!(open.location, span_of(text, "{"));
            }
            errors => panic!("expected exactly the unmatched open, got {errors:?}"),
        }
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![]);
        assert_eq!(tree.item.0.len(), 2);
        let brace = as_group(tree.item.0[1].item.reference());
        assert_eq!(brace.closing, None);
        assert_eq!(rendered_chunks(text, brace), "bar".wrap_vec());
        assert_eq!(
            as_non_bracket(&tree.item.0[0].item).0,
            NonBracketTokenKind::Identifier
        );
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
    }

    #[test]
    fn whitespace_only_and_empty_literals_are_empty_levels() {
        for text in ["   ", "", "\n\n"] {
            let tree = chunked(text);
            assert_eq!(
                tree.item.0.len(),
                if text == "\n\n" { 2 } else { 0 },
                "for literal {text:?}"
            );
            assert_eq!(tree.location, Span::from_usize(0, text.len()));
        }
    }

    #[test]
    fn chunk_spans_are_tight_to_their_parts() {
        let text = "foo { bar, baz }";
        let tree = chunked(text);
        assert_eq!(tree.item.0[0].location, span_of(text, "foo"));
        assert_eq!(
            tree.item.0[1].location,
            Span::new(span_of(text, "{").start, span_of(text, "}").end)
        );
        let interior = as_group(&tree.item.0[1].item).children.item.0.reference();
        assert_eq!(interior[0].location, span_of(text, "bar,"));
        assert_eq!(interior[1].location, span_of(text, "baz"));
    }

    #[test]
    fn a_matched_pair_resolves_with_its_group_as_parent() {
        let text = "foo { bar }";
        let tree = chunked(text);
        match tree.resolve((), span_of(text, "{")) {
            IsographResolutionNode::OpenBracket(open) => {
                assert_eq!(
                    open.parent.inner.closing.map(|close| close.item.0),
                    Brace.wrap_some()
                );
                match open.parent.parent.reference() {
                    ChunkContentItemParent::Root(_) => {}
                    parent => panic!("expected a root parent, got {parent:?}"),
                }
            }
            node => panic!("expected the open bracket leaf, got {node:?}"),
        }
        match tree.resolve((), span_of(text, "}")) {
            IsographResolutionNode::CloseBracket(close) => {
                assert_eq!(close.parent.inner.opening.item.0, Brace);
            }
            node => panic!("expected the close bracket leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_span_straddling_a_groups_own_parts_resolves_to_the_group() {
        let text = "foo { bar }";
        let tree = chunked(text);
        let straddle = Span::new(span_of(text, "{").start, span_of(text, "bar").end);
        match tree.resolve((), straddle) {
            IsographResolutionNode::ChunkedGroup(group) => {
                assert_eq!(group.inner.opening.item.0, Brace);
            }
            node => panic!("expected the group leaf, got {node:?}"),
        }
    }

    #[test]
    fn an_ordinary_token_resolves_to_its_own_leaf() {
        let text = "foo { bar }";
        let tree = chunked(text);
        match tree.resolve((), span_of(text, "bar")) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::Identifier);
                match token.parent.reference() {
                    ChunkContentItemParent::Chunk(chunk) => {
                        assert_eq!(chunk.parent.inner.0.len(), 1);
                        assert_eq!(chunk.parent.parent.inner.opening.item.0, Brace);
                    }
                    parent => panic!("expected a chunk parent, got {parent:?}"),
                }
            }
            node => panic!("expected the token leaf, got {node:?}"),
        }
    }

    #[test]
    fn whitespace_inside_a_chunk_resolves_to_the_chunk() {
        let text = "foo { bar }";
        let tree = chunked(text);
        let gap = Span::new(span_of(text, "foo").end, span_of(text, "{").start);
        match tree.resolve((), gap) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected the unpartitioned sequence, got {node:?}"),
        }
    }

    #[test]
    fn resolution_walks_ancestry_against_source_text() {
        let text = "foo { bar, baz }";
        let tree = chunked(text);

        match tree.resolve((), span_of(text, "bar")) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::Identifier);
                match token.parent.reference() {
                    ChunkContentItemParent::Chunk(chunk) => {
                        assert_eq!(render_chunk(text, chunk.inner), "bar,");
                        assert_eq!(chunk.parent.parent.inner.opening.item.0, Brace);
                    }
                    parent => panic!("expected a chunk parent, got {parent:?}"),
                }
            }
            node => panic!("expected the token leaf, got {node:?}"),
        }

        match tree.resolve((), span_of(text, "{")) {
            IsographResolutionNode::OpenBracket(open) => match open.parent.parent.reference() {
                ChunkContentItemParent::Root(_) => {}
                parent => panic!("expected a root parent, got {parent:?}"),
            },
            node => panic!("expected the open bracket leaf, got {node:?}"),
        }

        match tree.resolve((), span_of(text, ",")) {
            IsographResolutionNode::ChunkSeparator(separator) => {
                assert_eq!(render_chunk(text, separator.parent.inner), "bar,");
                assert_eq!(
                    as_non_bracket(content_item(separator.parent.inner, 0)).0,
                    NonBracketTokenKind::Identifier
                );
            }
            node => panic!("expected the separator, got {node:?}"),
        }

        let gap_in_chunk = Span::new(span_of(text, "foo").end, span_of(text, "{").start);
        match tree.resolve((), gap_in_chunk) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected the unpartitioned sequence, got {node:?}"),
        }

        let gap_between = Span::new(span_of(text, "bar,").end, span_of(text, "baz").start);
        match tree.resolve((), gap_between) {
            IsographResolutionNode::ChunkedLevel(level) => {
                assert_eq!(level.parent.inner.opening.item.0, Brace);
            }
            node => panic!("expected the interior level, got {node:?}"),
        }

        let text_ws = " foo { bar, baz }";
        let tree_ws = chunked(text_ws);
        let leading_ws = Span::new(0, span_of(text_ws, "foo").start);
        match tree_ws.resolve((), leading_ws) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected the unpartitioned sequence, got {node:?}"),
        }
    }

    #[test]
    fn an_empty_interior_resolves_to_the_interior_level() {
        // In `foo {}`, every position in the interior is also the end of the
        // opening brace or the start of the closing brace, so this test asks
        // about the space in `foo { }`. That level has no chunks, so the
        // position resolves to the level.
        let text = "foo { }";
        let tree = chunked(text);
        let space = Span::new(span_of(text, "{").end, span_of(text, "}").start);
        match tree.resolve((), space) {
            IsographResolutionNode::ChunkedLevel(level) => {
                assert_eq!(level.parent.inner.opening.item.0, Brace);
            }
            node => panic!("expected the interior level, got {node:?}"),
        }
    }

    #[test]
    fn whitespace_only_resolves_to_the_root_level() {
        let text = "   ";
        let tree = chunked(text);
        match tree.resolve((), Span::new(1, 2)) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected ChunkedRoot, got {node:?}"),
        }
        let empty = chunked("");
        match empty.resolve((), Span::new(0, 0)) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected ChunkedRoot, got {node:?}"),
        }
        let newline = chunked("\n");
        match newline.resolve((), Span::new(0, 1)) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::LineBreak);
                match token.parent.reference() {
                    ChunkContentItemParent::Root(_) => {}
                    parent => panic!("expected a root parent, got {parent:?}"),
                }
            }
            node => panic!("expected the line break, got {node:?}"),
        }
    }

    #[test]
    fn only_the_dropped_close_resolves_to_the_root_level() {
        let text = "a ) b";
        let (brackets, errors) = tree(text);
        match errors.as_slice() {
            [BracketError::UnmatchedClose(close)] => {
                assert_eq!(close.location, span_of(text, ")"));
            }
            errors => panic!("expected exactly the unmatched close, got {errors:?}"),
        }
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![]);
        match tree.resolve((), span_of(text, ")")) {
            IsographResolutionNode::ChunkedRoot(_) => {}
            node => panic!("expected ChunkedRoot, got {node:?}"),
        }
        match tree.resolve((), span_of(text, "b")) {
            IsographResolutionNode::NonBracketToken(token) => assert_eq!(token.inner.0, Identifier),
            node => panic!("expected the identifier, got {node:?}"),
        }
    }

    #[test]
    fn an_unclosed_parenthesis_inside_a_matched_brace_resolves_to_the_opening() {
        let text = "foo { ( }";
        let (brackets, errors) = tree(text);
        match errors.as_slice() {
            [BracketError::UnmatchedOpen(open)] => {
                assert_eq!(open.location, span_of(text, "("));
            }
            errors => panic!("expected exactly the unmatched open, got {errors:?}"),
        }
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![]);
        match tree.resolve((), span_of(text, "(")) {
            IsographResolutionNode::OpenBracket(open) => {
                assert_eq!(open.inner.0, BracketKind::Parenthesis);
                assert_eq!(open.parent.inner.closing, None);
            }
            node => panic!("expected the opening parenthesis, got {node:?}"),
        }
    }

    fn parse_identifier(cursor: &mut ItemCursor<'_>) -> Result<Span, Diagnostic<LiteralSpan>> {
        cursor
            .require_token(
                Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .map_err(|()| cursor.expected(Expectation::Token(Identifier)))
            .map(|token| token.location)
    }

    fn parsed_each(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedItems<Span> {
        parsed_items(
            text,
            Separator(BracketKind::Parenthesis),
            parse_identifier,
            expected_tokens,
        )
    }

    #[test]
    fn parse_each_chunk_on_an_empty_level_is_no_slots_and_no_errors() {
        for text in ["", "   ", "\n\n"] {
            let (items, errors, comma_errors) = parsed_each(text, &[]);
            assert_eq!(items, vec![], "for literal {text:?}");
            assert_eq!(errors, vec![], "for literal {text:?}");
            assert_eq!(comma_errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn parse_each_chunk_parses_one_identifier_per_chunk() {
        let text = "foo, bar";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
        assert_eq!(
            items[1].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "bar").wrap_ok(),
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_none());
        assert!(as_parsed(items[1].item.reference()).extra.is_none());
    }

    #[test]
    fn a_list_trailing_comma_is_not_a_parse_each_chunk_diagnostic() {
        let text = "foo,";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "foo",
            )],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_none());
    }

    #[test]
    fn leftover_after_a_list_item_keeps_the_item() {
        let text = "foo bar";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "bar"),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_some());
        assert_eq!(
            errors,
            expected(
                Separator(BracketKind::Parenthesis),
                Found::Token(Identifier)
            )
            .with_span(span_of(text, "bar"))
            .wrap_vec(),
        );
    }

    #[test]
    fn a_failed_list_chunk_is_err_and_the_next_chunk_still_parses() {
        let text = ".\nfoo";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[
                (IsographSemanticToken::Content, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(items.len(), 2);
        assert!(items[0].item.is_err());
        assert_eq!(
            items[1].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
        assert!(errors.iter().any(|error| {
            error.item == expected(Expectation::Token(Identifier), Found::Token(Period))
                && error.location == span_of(text, ".")
        }));
    }

    #[test]
    fn a_line_break_is_a_list_separator() {
        let text = "foo\nbar";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 2);
        assert_eq!(
            items[0].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
        assert_eq!(
            items[1].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "bar").wrap_ok(),
        );
    }

    #[test]
    fn a_comma_without_item_is_chunkings_error_and_the_item_parses() {
        let text = ",foo";
        let (items, errors, comma_errors) = parsed_each(
            text,
            &[(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "foo",
            )],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].item.as_ref().map(|parsed| parsed.item.item),
            span_of(text, "foo").wrap_ok(),
        );
    }

    #[test]
    fn items_that_parsed_of_an_empty_list_is_empty() {
        let (items, _, _) = parsed_each("", &[]);
        assert_eq!(items_that_parsed(items.reference()).count(), 0);
    }

    #[test]
    fn items_that_parsed_of_a_list_whose_only_slot_failed_is_empty() {
        let (items, _, _) = parsed_each(".", &[(IsographSemanticToken::Content, ".")]);
        assert_eq!(items.len(), 1);
        assert_eq!(items_that_parsed(items.reference()).count(), 0);
    }

    #[test]
    fn items_that_parsed_skips_a_failed_slot_and_keeps_source_order() {
        let text = "foo\n.\nbar baz";
        let (items, _, _) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Content, "baz"),
            ],
        );
        assert_eq!(items.len(), 3);
        assert_eq!(
            items_that_parsed(items.reference())
                .map(|item| item.item)
                .collect::<Vec<_>>(),
            vec![span_of(text, "foo"), span_of(text, "bar")],
        );
    }

    #[test]
    fn every_item_of_an_empty_list_is_an_empty_list() {
        let (items, _, _) = parsed_each("", &[]);
        assert_eq!(every_item(items.reference()), vec![].wrap_some());
    }

    #[test]
    fn every_item_of_a_list_whose_only_slot_failed_is_none() {
        let (items, _, _) = parsed_each(".", &[(IsographSemanticToken::Content, ".")]);
        assert_eq!(every_item(items.reference()), None);
    }

    #[test]
    fn every_item_of_a_list_that_parsed_is_every_item_in_source_order() {
        let text = "foo\nbar baz";
        let (items, _, _) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Content, "baz"),
            ],
        );
        assert_eq!(
            every_item(items.reference())
                .map(|items| items.into_iter().map(|item| item.item).collect::<Vec<_>>()),
            vec![span_of(text, "foo"), span_of(text, "bar")].wrap_some(),
        );
    }

    #[test]
    fn every_item_of_a_list_with_failed_slots_is_none() {
        let text = "foo\n.\nbar\n$";
        let (items, _, _) = parsed_each(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Error, "$"),
            ],
        );
        assert_eq!(items.len(), 4);
        assert_eq!(every_item(items.reference()), None);
    }
}
