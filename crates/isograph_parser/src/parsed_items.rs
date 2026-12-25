use common_lang_types::{Diagnostic, LiteralSpan};
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::assert_semantic_tokens::assert_semantic_tokens;
use crate::chunk_stream::{ChunkStream, ItemCursor};
use crate::{
    AliasedSelection, BracketKind, ChunkedGroup, CloseBracket, CommaWithoutItem, Expectation,
    ExpectedFound, Found, IsographSemanticToken, OpenBracket, Selection, SelectionItem, Slot,
    UnparsedChunkItems, chunk_level, match_brackets, tokenize,
};

pub(crate) type ParsedItems<P> = (
    Vec<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>>,
    Vec<WithSpan<String>>,
    Vec<CommaWithoutItem>,
);

pub(crate) fn as_parsed<P>(
    slot: &Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>,
) -> &Slot<P, UnparsedChunkItems> {
    slot.as_ref().expect("the fixture's item parses")
}

pub(crate) fn as_selection(
    slot: &Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>,
) -> &Selection {
    let SelectionItem::Field(field) = as_parsed(slot).item.item.item.item.reference() else {
        panic!("the fixture selects a field")
    };
    field
}

pub(crate) fn parsed_items<P: Clone>(
    text: &str,
    leftover: Expectation,
    parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, Diagnostic<LiteralSpan>>,
    expected_tokens: &[(IsographSemanticToken, &str)],
) -> ParsedItems<P> {
    let (brackets, bracket_errors) = match_brackets(tokenize(text), text.len() as u32);
    assert!(bracket_errors.is_empty(), "for literal {text:?}");
    let mut comma_errors = Vec::new();
    let end = Span::new(brackets.location.end, brackets.location.end);
    let group = ChunkedGroup {
        opening: OpenBracket(BracketKind::Brace).with_span(Span::new(0, 0)),
        children: chunk_level(brackets.item.reference(), &mut comma_errors)
            .with_span(brackets.location),
        closing: CloseBracket(BracketKind::Brace).with_span(end).wrap_some(),
    };
    let mut errors = Vec::new();
    let mut tokens = Vec::new();
    let mut parent = ChunkStream::new(&[], text, &mut tokens, &mut errors);
    let parsed = group.parse_each_chunk(parent.cursor(), leftover, parse_item);
    assert_semantic_tokens(text, &tokens, expected_tokens);
    (
        parsed.slots().to_vec(),
        error_texts(errors.reference()),
        comma_errors,
    )
}

/// The text and the place of each error.
pub(crate) fn error_texts(errors: &[Diagnostic<LiteralSpan>]) -> Vec<WithSpan<String>> {
    errors
        .iter()
        .map(|error| error.message.to_string().with_span(error.location.0))
        .collect()
}

pub(crate) fn expected(expectation: Expectation, found: Found) -> String {
    ExpectedFound::new(expectation, found).to_string()
}

/// The error at a place where a description can stand too.
pub(crate) fn description_or(expected: Expectation, found: Found) -> String {
    ExpectedFound {
        optional: Expectation::Description.wrap_some(),
        expected,
        found,
    }
    .to_string()
}

/// Returns the span of `pattern` in `text`. Panics unless `pattern` occurs
/// exactly once in `text`.
pub(crate) fn span_of(text: &str, pattern: &str) -> Span {
    let mut occurrences = text.match_indices(pattern);
    let (offset, _) = occurrences
        .next()
        .expect("the pattern the test anchors on occurs in the literal");
    assert!(
        occurrences.next().is_none(),
        "the pattern the test anchors on occurs exactly once in the literal"
    );
    Span::from_usize(offset, offset + pattern.len())
}
