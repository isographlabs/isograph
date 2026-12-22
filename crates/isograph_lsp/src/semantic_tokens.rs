use isograph_compiler::{
    FileSpan, IsoLiteralStartIndex, LiteralSpan, SelectableKind, WithFileSpan,
};
use isograph_parser::{DeclarationOrReference, IsographSemanticToken, RecordedToken};
use lsp_types::{SemanticTokenModifier, SemanticTokenType, SemanticTokensLegend};
use prelude::Postfix;
use span::{Span, WithSpan};
use strum::IntoEnumIterator;

use crate::line_index::{LineBreak, LineIndex};

/// An iso literal interior: its start in the file, its tokens, and the kind
/// of the selectable at each selectable name that resolves. The spans of the
/// tokens and of the kinds are relative to the interior, and both lists are
/// in source order.
pub struct LiteralTokens<'a> {
    pub start: IsoLiteralStartIndex,
    pub tokens: &'a [RecordedToken],
    pub selectable_kinds: &'a [WithSpan<SelectableKind>],
}

/// `literals` holds every iso literal interior in the text of `index`, in
/// source order.
pub fn lsp_semantic_tokens<'a>(
    index: &LineIndex,
    literals: impl IntoIterator<Item = LiteralTokens<'a>>,
) -> Vec<lsp_types::SemanticToken> {
    let cursor = LineCursor::new(index);
    if index.is_ascii() {
        lsp_semantic_tokens_with(index, cursor, literals, |FileSpan(span)| span.len())
    } else {
        lsp_semantic_tokens_with(index, cursor, literals, |span| index.utf16_len(span))
    }
}

/// `utf16_len` returns the number of UTF-16 code units of the text in a span.
fn lsp_semantic_tokens_with<'a>(
    index: &LineIndex,
    mut cursor: LineCursor<'_>,
    literals: impl IntoIterator<Item = LiteralTokens<'a>>,
    utf16_len: impl Fn(FileSpan) -> u32,
) -> Vec<lsp_types::SemanticToken> {
    let mut previous_token_end = 0u32;
    let mut last_start = LastStart { line: 0, offset: 0 };
    let mut encoded = Vec::new();
    for literal in literals {
        // The capacity is an estimate. A comma has no LSP token, and a token
        // that spans several lines has one LSP token per line.
        encoded.reserve(literal.tokens.len());
        let mut selectable_kinds = literal.selectable_kinds.iter().peekable();
        for token in file_tokens(literal.start, literal.tokens) {
            let span = token.location;
            cursor = cursor.check_span(index, span, previous_token_end);
            previous_token_end = span.0.end;
            let kind = selectable_kinds
                .next_if(|kind| LiteralSpan(kind.location).in_file(literal.start) == span)
                .map(|kind| kind.item);
            let (positional_type, modifiers) = lsp_token(token.item);
            let lsp_token = (token_type(positional_type, kind), modifiers);
            token_pieces(cursor, span, |piece| {
                encoded.push(lsp_semantic_token(lsp_token, piece, last_start, &utf16_len));
                last_start = LastStart {
                    line: piece.line,
                    offset: piece.span.0.start,
                };
            });
        }
    }
    encoded
}

fn file_tokens(
    start: IsoLiteralStartIndex,
    tokens: &[RecordedToken],
) -> impl Iterator<Item = WithFileSpan<IsographSemanticToken>> {
    tokens
        .iter()
        .filter(|token| token.item != IsographSemanticToken::Comma)
        .filter_map(move |token| {
            WithFileSpan::new(token.item, LiteralSpan(token.location?).in_file(start)).wrap_some()
        })
}

/// The part of a token on one line, without the line break.
#[derive(Copy, Clone)]
struct Piece {
    /// The line number, counted from 0.
    line: u32,
    line_start: u32,
    span: FileSpan,
}

/// Calls `emit` with each piece of the token at `span`, first line first.
/// `cursor` is the line of `span.start`. A line on which the span covers only
/// the line break has no piece. Panics if the token has no piece.
fn token_pieces(cursor: LineCursor<'_>, span: FileSpan, mut emit: impl FnMut(Piece)) {
    let piece_count = match cursor.current_line_break() {
        Some(line_break) if line_break.start < span.0.end => {
            std::iter::successors(cursor.wrap_some(), LineCursor::next_line)
                .take_while(|line| line.line_start < span.0.end)
                .filter_map(|line| line.piece(span))
                .inspect(|piece| emit(piece.dereference()))
                .count()
        }
        // Almost every token ends on its first line. This arm handles that case
        // without walking the lines.
        _ => cursor
            .piece(span)
            .into_iter()
            .inspect(|piece| emit(piece.dereference()))
            .count(),
    };
    assert!(
        piece_count > 0,
        "semantic token span {}..{} contains no text to highlight",
        span.0.start,
        span.0.end,
    );
}

/// Encodes `piece` as one LSP token.
///
/// `delta_line` is the piece's line minus `last_start.line`. When `delta_line`
/// is 0, `delta_start` is the UTF-16 length of
/// `last_start.offset..piece.span.start`. Otherwise `delta_start` is the UTF-16
/// length from column 0 of the piece's line. `length` is the UTF-16 length of
/// the piece.
fn lsp_semantic_token(
    (token_type, modifiers): (LspTokenType, &[LspTokenModifier]),
    piece: Piece,
    last_start: LastStart,
    utf16_len: impl Fn(FileSpan) -> u32,
) -> lsp_types::SemanticToken {
    let delta_line = piece.line - last_start.line;
    let delta_start_origin = match delta_line {
        0 => last_start.offset,
        _ => piece.line_start,
    };
    lsp_types::SemanticToken {
        delta_line,
        delta_start: utf16_len(FileSpan(Span::new(delta_start_origin, piece.span.0.start))),
        length: utf16_len(piece.span),
        token_type: token_type as u32,
        token_modifiers_bitset: modifier_bits(modifiers.iter().copied()),
    }
}

#[derive(Copy, Clone)]
struct LastStart {
    line: u32,
    offset: u32,
}

#[derive(Copy, Clone)]
struct LineCursor<'a> {
    /// The line number, counted from 0.
    line: u32,
    line_start: u32,
    /// The line break that ends the line, followed by every later line break.
    breaks: &'a [LineBreak],
}

// `lsp_semantic_tokens` is generic, so the crate that calls it compiles the
// loop over the tokens. The `#[inline]` attributes let that crate inline these
// methods into the loop.
impl<'a> LineCursor<'a> {
    fn new(index: &'a LineIndex) -> Self {
        Self {
            line: 0,
            line_start: 0,
            breaks: index.breaks.as_slice(),
        }
    }

    fn next_line(&self) -> Option<Self> {
        let (line_break, breaks) = self.breaks.split_first()?;
        Self {
            line: self.line + 1,
            line_start: line_break.after,
            breaks,
        }
        .wrap_some()
    }

    /// Returns the line that holds `offset`, or this line when `offset` is
    /// before this line.
    #[inline]
    fn advance_to(self, offset: u32) -> Self {
        let mut line = self;
        while let Some(next) = line.next_line()
            && next.line_start <= offset
        {
            line = next;
        }
        line
    }

    fn current_line_break(&self) -> Option<LineBreak> {
        self.breaks.first().copied()
    }

    #[inline]
    fn piece(&self, FileSpan(span): FileSpan) -> Option<Piece> {
        let start = span.start.max(self.line_start);
        let end = self
            .current_line_break()
            .map_or(span.end, |line_break| span.end.min(line_break.start));
        (start < end).to_option().map(|()| Piece {
            line: self.line,
            line_start: self.line_start,
            span: FileSpan(Span::new(start, end)),
        })
    }

    /// Returns the line of `span.start`. Panics unless `span` can be the span
    /// of a token that follows a token that ends at `previous_token_end`.
    // With `#[inline]`, LLVM keeps this method as a call that returns the line
    // through memory.
    #[inline(always)]
    fn check_span(
        self,
        index: &LineIndex,
        FileSpan(span): FileSpan,
        previous_token_end: u32,
    ) -> Self {
        assert!(
            span.end >= span.start,
            "semantic token span {}..{} is inverted",
            span.start,
            span.end,
        );
        assert!(
            span.start >= previous_token_end,
            "semantic token spans must be mutually exclusive and ordered; got {}..{} after end {}",
            span.start,
            span.end,
            previous_token_end,
        );
        let at_start = self.check_offset(index, span.start);
        at_start.check_offset(index, span.end);
        at_start
    }

    /// Returns the line that holds `offset`. Panics unless a token can start or
    /// end at `offset`.
    #[inline]
    fn check_offset(self, index: &LineIndex, offset: u32) -> Self {
        let len = index.len();
        assert!(
            offset <= len,
            "byte {} is out of range for a document of length {}",
            offset,
            len,
        );
        assert!(
            index.is_char_boundary(offset),
            "byte {} is not a char boundary",
            offset,
        );
        let at_offset = self.advance_to(offset);
        if let Some(line_break) = at_offset.current_line_break() {
            assert!(
                !(line_break.start < offset && offset < line_break.after),
                "byte {} is strictly inside a line break {}..{}",
                offset,
                line_break.start,
                line_break.after,
            );
        }
        at_offset
    }
}

/// A token type in the legend. The discriminant of a variant is its index in
/// the legend.
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumIter)]
#[repr(u32)]
pub(crate) enum LspTokenType {
    Keyword,
    Type,
    Property,
    Parameter,
    Variable,
    Decorator,
    Number,
    String,
    Operator,
    Comment,
    EnumMember,
    TypeParameter,
}

impl LspTokenType {
    fn semantic_token_type(self) -> SemanticTokenType {
        match self {
            LspTokenType::Keyword => SemanticTokenType::KEYWORD,
            LspTokenType::Type => SemanticTokenType::TYPE,
            LspTokenType::Property => SemanticTokenType::PROPERTY,
            LspTokenType::Parameter => SemanticTokenType::PARAMETER,
            LspTokenType::Variable => SemanticTokenType::VARIABLE,
            LspTokenType::Decorator => SemanticTokenType::DECORATOR,
            LspTokenType::Number => SemanticTokenType::NUMBER,
            LspTokenType::String => SemanticTokenType::STRING,
            LspTokenType::Operator => SemanticTokenType::OPERATOR,
            LspTokenType::Comment => SemanticTokenType::COMMENT,
            LspTokenType::TypeParameter => SemanticTokenType::TYPE_PARAMETER,
            LspTokenType::EnumMember => SemanticTokenType::ENUM_MEMBER,
        }
    }
}

/// A token modifier in the legend. The discriminant of a variant is its bit in
/// the modifier bitset.
#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumIter)]
#[repr(u32)]
enum LspTokenModifier {
    Readonly,
    DefaultLibrary,
    Constant,
    Documentation,
    Declaration,
}

impl LspTokenModifier {
    fn semantic_token_modifier(self) -> SemanticTokenModifier {
        match self {
            LspTokenModifier::Readonly => SemanticTokenModifier::READONLY,
            LspTokenModifier::DefaultLibrary => SemanticTokenModifier::DEFAULT_LIBRARY,
            LspTokenModifier::Constant => SemanticTokenModifier::new("constant"),
            LspTokenModifier::Documentation => SemanticTokenModifier::DOCUMENTATION,
            LspTokenModifier::Declaration => SemanticTokenModifier::DECLARATION,
        }
    }
}

pub fn semantic_token_legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: LspTokenType::iter()
            .map(LspTokenType::semantic_token_type)
            .collect(),
        token_modifiers: LspTokenModifier::iter()
            .map(LspTokenModifier::semantic_token_modifier)
            .collect(),
    }
}

fn lsp_token(token: IsographSemanticToken) -> (LspTokenType, &'static [LspTokenModifier]) {
    match token {
        IsographSemanticToken::Keyword => (LspTokenType::Keyword, &[]),
        IsographSemanticToken::TypeParameter => (
            LspTokenType::TypeParameter,
            &[LspTokenModifier::Declaration],
        ),
        IsographSemanticToken::Type(role) => (LspTokenType::Type, declaration_modifiers(role)),
        IsographSemanticToken::EnumMember(role) => {
            (LspTokenType::EnumMember, declaration_modifiers(role))
        }
        IsographSemanticToken::FieldName(role) => {
            (LspTokenType::Property, declaration_modifiers(role))
        }
        IsographSemanticToken::ObjectKey(role) => {
            (LspTokenType::Property, declaration_modifiers(role))
        }
        IsographSemanticToken::DirectiveName | IsographSemanticToken::At => {
            (LspTokenType::Decorator, &[])
        }
        IsographSemanticToken::Variable(role) => {
            (LspTokenType::Parameter, declaration_modifiers(role))
        }
        IsographSemanticToken::Boolean => (
            LspTokenType::Variable,
            &[
                LspTokenModifier::Readonly,
                LspTokenModifier::DefaultLibrary,
                LspTokenModifier::Constant,
            ],
        ),
        IsographSemanticToken::Number => (LspTokenType::Number, &[]),
        IsographSemanticToken::String => (LspTokenType::String, &[]),
        IsographSemanticToken::Description => {
            (LspTokenType::String, &[LspTokenModifier::Documentation])
        }
        IsographSemanticToken::Period
        | IsographSemanticToken::Colon
        | IsographSemanticToken::Arrow
        | IsographSemanticToken::Parenthesis
        | IsographSemanticToken::Brace
        | IsographSemanticToken::Content
        | IsographSemanticToken::AngleBracket
        | IsographSemanticToken::Bracket
        | IsographSemanticToken::Comma => (LspTokenType::Operator, &[]),
        IsographSemanticToken::Error => (LspTokenType::Comment, &[]),
    }
}

fn declaration_modifiers(role: DeclarationOrReference) -> &'static [LspTokenModifier] {
    match role {
        DeclarationOrReference::Declaration => &[LspTokenModifier::Declaration],
        DeclarationOrReference::Reference => &[],
    }
}

/// The LSP type of a token that `lsp_token` maps to `positional_type`. `kind`
/// is the kind of the selectable that the token names, when the token is a
/// selectable name that resolves.
fn token_type(positional_type: LspTokenType, kind: Option<SelectableKind>) -> LspTokenType {
    match kind {
        Some(SelectableKind::To(_)) => LspTokenType::Type,
        Some(SelectableKind::Opaque) | None => positional_type,
    }
}

fn modifier_bits(modifiers: impl IntoIterator<Item = LspTokenModifier>) -> u32 {
    modifiers
        .into_iter()
        .fold(0, |bits, modifier| bits | 1 << modifier as u32)
}

#[cfg(test)]
mod tests {
    use isograph_compiler::IsoLiteralStartIndex;
    use isograph_parser::{
        DeclarationOrReference, IsographSemanticToken, RecordedToken, parse_iso_literal,
    };
    use lsp_types::{SemanticToken, SemanticTokenModifier, SemanticTokenType};
    use prelude::Postfix;
    use span::{Span, WithGenericLocation, WithOptionalSpan};

    use super::{
        LineIndex, LiteralTokens, LspTokenType, lsp_semantic_tokens, lsp_token, modifier_bits,
        semantic_token_legend,
    };

    fn encoded(source: &str) -> Vec<SemanticToken> {
        let parsed = parse_iso_literal(source);
        lsp_semantic_tokens(
            LineIndex::new(source).reference(),
            [without_kinds(
                IsoLiteralStartIndex(0),
                parsed.tokens.as_slice(),
            )],
        )
    }

    fn of_type(lsp: &[SemanticToken], token_type: u32) -> Vec<SemanticToken> {
        lsp.iter()
            .filter(|token| token.token_type == token_type)
            .copied()
            .collect()
    }

    fn encode(
        tokens: &[WithOptionalSpan<IsographSemanticToken>],
        page_content: &str,
    ) -> Vec<SemanticToken> {
        let tokens = tokens
            .iter()
            .map(|token| {
                RecordedToken::new(
                    token.item,
                    token.location.expect("the fixture provides a span"),
                )
            })
            .collect::<Vec<_>>();
        lsp_semantic_tokens(
            LineIndex::new(page_content).reference(),
            [without_kinds(IsoLiteralStartIndex(0), tokens.as_slice())],
        )
    }

    fn without_kinds<'a>(
        start: IsoLiteralStartIndex,
        tokens: &'a [RecordedToken],
    ) -> LiteralTokens<'a> {
        LiteralTokens {
            start,
            tokens,
            selectable_kinds: &[],
        }
    }

    fn start_of(page_content: &str, interior: &str) -> IsoLiteralStartIndex {
        IsoLiteralStartIndex(
            page_content
                .find(interior)
                .expect("the fixture contains the interior"),
        )
    }

    #[test]
    fn entrypoint_encodes_as_keyword_type_operator_property() {
        let lsp = encoded("entrypoint Query.foo");
        assert_eq!(lsp.len(), 4);
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, 0);
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
        assert_eq!(lsp[0].token_modifiers_bitset, 0);
        assert_eq!(lsp[1].delta_line, 0);
        assert_eq!(lsp[1].delta_start, 11);
        assert_eq!(lsp[1].length, 5);
        assert_eq!(lsp[1].token_type, LspTokenType::Type as u32);
        assert_eq!(lsp[2].delta_line, 0);
        assert_eq!(lsp[2].delta_start, 5);
        assert_eq!(lsp[2].length, 1);
        assert_eq!(lsp[2].token_type, LspTokenType::Operator as u32);
        assert_eq!(lsp[3].delta_line, 0);
        assert_eq!(lsp[3].delta_start, 1);
        assert_eq!(lsp[3].length, 3);
        assert_eq!(lsp[3].token_type, LspTokenType::Property as u32);
    }

    #[test]
    fn extraction_offset_shifts_the_first_delta_start() {
        let prefix = "const x = iso(`";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(source.as_str()).reference(),
            [without_kinds(
                IsoLiteralStartIndex(prefix.len()),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, prefix.len() as u32);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
        assert_eq!(lsp[1].token_type, LspTokenType::Type as u32);
        assert_eq!(&source[prefix.len()..prefix.len() + 5], "field");
    }

    #[test]
    fn extraction_offset_after_a_newline_sets_delta_line() {
        let prefix = "const x = iso(`\n  ";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(source.as_str()).reference(),
            [without_kinds(
                IsoLiteralStartIndex(prefix.len()),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(lsp[0].delta_line, 1);
        assert_eq!(lsp[0].delta_start, 2);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
        assert_eq!(lsp[0].length, 5);
    }

    #[test]
    fn extraction_offset_counts_utf16_in_the_prefix() {
        let prefix = "const é = iso(`";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(source.as_str()).reference(),
            [without_kinds(
                IsoLiteralStartIndex(prefix.len()),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(prefix.len(), 16);
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, 15);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
    }

    #[test]
    fn two_literals_in_one_page_are_in_order() {
        let source = "iso(`entrypoint Query.A`)\niso(`entrypoint Query.B`)";
        let first = "entrypoint Query.A";
        let second = "entrypoint Query.B";
        let first_start = source
            .find(first)
            .expect("the first literal is in the file");
        let second_start = source
            .find(second)
            .expect("the second literal is in the file");
        let parsed_a = parse_iso_literal(first);
        let parsed_b = parse_iso_literal(second);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(source).reference(),
            [
                without_kinds(
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
                without_kinds(
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
            ],
        );
        assert_eq!(lsp.len(), 8);
        assert_eq!(lsp[4].delta_line, 1);
        assert_eq!(lsp[4].delta_start, 5);
        assert_eq!(lsp[4].length, 10);
        assert_eq!(lsp[4].token_type, LspTokenType::Keyword as u32);
        assert_eq!(lsp[7].delta_line, 0);
        assert_eq!(lsp[7].delta_start, 1);
        assert_eq!(lsp[7].token_type, LspTokenType::Property as u32);
    }

    #[test]
    fn two_literals_on_the_same_line() {
        let source = "iso(`entrypoint Query.A`) iso(`entrypoint Query.B`)";
        let first = "entrypoint Query.A";
        let second = "entrypoint Query.B";
        let first_start = source
            .find(first)
            .expect("the first literal is in the file");
        let second_start = source
            .find(second)
            .expect("the second literal is in the file");
        let parsed_a = parse_iso_literal(first);
        let parsed_b = parse_iso_literal(second);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(source).reference(),
            [
                without_kinds(
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
                without_kinds(
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
            ],
        );
        assert_eq!(lsp.len(), 8);
        assert_eq!(lsp[4].delta_line, 0);
        assert_eq!(lsp[4].delta_start, 9);
        assert_eq!(lsp[4].token_type, LspTokenType::Keyword as u32);
    }

    #[test]
    fn a_ts_file_interior_places_entrypoint_at_its_column() {
        let page_content = "export const Home = iso(`entrypoint Query.HomeRoute`)";
        let interior = "entrypoint Query.HomeRoute";
        let parsed = parse_iso_literal(interior);
        let lsp = lsp_semantic_tokens(
            LineIndex::new(page_content).reference(),
            [without_kinds(
                start_of(page_content, interior),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(
            lsp[0].delta_start,
            "export const Home = iso(`".encode_utf16().count() as u32
        );
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
    }

    #[test]
    fn a_newline_prefix_increments_delta_line_and_keeps_delta_start() {
        let original = "export const Home = iso(`entrypoint Query.HomeRoute`)";
        let interior = "entrypoint Query.HomeRoute";
        let parsed = parse_iso_literal(interior);
        let without_prefix = lsp_semantic_tokens(
            LineIndex::new(original).reference(),
            [without_kinds(
                start_of(original, interior),
                parsed.tokens.as_slice(),
            )],
        );
        let page_content = format!("const x = 1;\n{original}");
        let lsp = lsp_semantic_tokens(
            LineIndex::new(page_content.as_str()).reference(),
            [without_kinds(
                start_of(page_content.as_str(), interior),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(lsp[0].delta_line, 1);
        assert_eq!(lsp[0].delta_start, without_prefix[0].delta_start);
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, LspTokenType::Keyword as u32);
    }

    #[test]
    fn empty_literals_encodes_empty() {
        let lsp = lsp_semantic_tokens(LineIndex::new("export const Home = 1;").reference(), []);
        assert_eq!(lsp.len(), 0);
    }

    #[test]
    fn tokens_on_successive_lines_set_delta_line() {
        let lsp = encoded("field Query.Foo {\n  bar\n}");
        assert_eq!(lsp.len(), 7);
        assert_eq!(lsp[4].token_type, LspTokenType::Operator as u32);
        assert_eq!(lsp[4].length, 1);
        assert_eq!(lsp[5].delta_line, 1);
        assert_eq!(lsp[5].delta_start, 2);
        assert_eq!(lsp[5].length, 3);
        assert_eq!(lsp[5].token_type, LspTokenType::Property as u32);
        assert_eq!(lsp[6].delta_line, 1);
        assert_eq!(lsp[6].delta_start, 0);
        assert_eq!(lsp[6].length, 1);
        assert_eq!(lsp[6].token_type, LspTokenType::Operator as u32);
    }

    #[test]
    fn a_blank_line_between_parser_tokens_increments_delta_line() {
        let lsp = encoded("field Query.Foo {\n\n  bar\n}");
        assert_eq!(lsp.len(), 7);
        assert_eq!(lsp[5].delta_line, 2);
        assert_eq!(lsp[5].delta_start, 2);
        assert_eq!(lsp[5].token_type, LspTokenType::Property as u32);
    }

    #[test]
    fn a_quoted_string_is_one_lsp_token() {
        let source = "field Query.Foo \"the home route\" { bar }";
        let parsed = parse_iso_literal(source);
        assert_eq!(
            parsed
                .tokens
                .iter()
                .filter(|token| token.item == IsographSemanticToken::Description)
                .count(),
            1,
        );
        let lsp = encoded(source);
        let strings = of_type(&lsp, LspTokenType::String as u32);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].delta_line, 0);
        assert_eq!(strings[0].delta_start, 4);
        assert_eq!(strings[0].length, 16);
        assert_eq!(lsp[5].token_type, LspTokenType::Operator as u32);
        assert_eq!(lsp[5].delta_line, 0);
        assert_eq!(lsp[5].delta_start, 17);
    }

    #[test]
    fn a_quoted_string_with_an_escaped_newline_is_one_lsp_token() {
        let source = "field Query.Foo \"hi\\n\" { bar }";
        let parsed = parse_iso_literal(source);
        assert_eq!(
            parsed
                .tokens
                .iter()
                .filter(|token| token.item == IsographSemanticToken::Description)
                .count(),
            1,
        );
        let strings = of_type(&encoded(source), LspTokenType::String as u32);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 6);
        assert_eq!(strings[0].delta_line, 0);
    }

    #[test]
    fn an_empty_quoted_string_is_one_lsp_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 2);
    }

    #[test]
    fn a_one_line_block_string_is_one_lsp_token() {
        let source = "field Query.Foo \"\"\"hi\"\"\" { bar }";
        let parsed = parse_iso_literal(source);
        assert_eq!(
            parsed
                .tokens
                .iter()
                .filter(|token| token.item == IsographSemanticToken::Description)
                .count(),
            1,
        );
        let strings = of_type(&encoded(source), LspTokenType::String as u32);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 8);
    }

    #[test]
    fn an_empty_block_string_is_one_lsp_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 6);
    }

    #[test]
    fn a_multiline_string_becomes_one_lsp_token_per_line_without_the_newline() {
        let source = "field Query.Foo \"\"\"\n  the home\n  route\n\"\"\" { bar }";
        let parsed = parse_iso_literal(source);
        assert_eq!(
            parsed
                .tokens
                .iter()
                .filter(|token| token.item == IsographSemanticToken::Description)
                .count(),
            1,
        );
        let lsp = encoded(source);
        let strings = of_type(&lsp, LspTokenType::String as u32);
        assert_eq!(strings.len(), 4);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 10);
        assert_eq!(strings[2].delta_line, 1);
        assert_eq!(strings[2].delta_start, 0);
        assert_eq!(strings[2].length, 7);
        assert_eq!(strings[3].delta_line, 1);
        assert_eq!(strings[3].delta_start, 0);
        assert_eq!(strings[3].length, 3);
        assert_eq!(lsp[8].delta_line, 0);
        assert_eq!(lsp[8].delta_start, 4);
        assert_eq!(lsp[8].length, 1);
        assert_eq!(lsp[8].token_type, LspTokenType::Operator as u32);
    }

    #[test]
    fn a_block_string_with_content_on_the_opening_line() {
        let source = "field Query.Foo \"\"\"the home\n  route\n\"\"\" { bar }";
        let strings = of_type(&encoded(source), LspTokenType::String as u32);
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[0].length, 11);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 7);
        assert_eq!(strings[2].delta_line, 1);
        assert_eq!(strings[2].delta_start, 0);
        assert_eq!(strings[2].length, 3);
    }

    #[test]
    fn a_block_string_with_closing_quotes_on_the_content_line() {
        let source = "field Query.Foo \"\"\"\n  route\"\"\" { bar }";
        let lsp = encoded(source);
        let strings = of_type(&lsp, LspTokenType::String as u32);
        assert_eq!(strings.len(), 2);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 10);
        assert_eq!(lsp[6].delta_line, 0);
        assert_eq!(lsp[6].delta_start, 11);
        assert_eq!(lsp[6].token_type, LspTokenType::Operator as u32);
    }

    #[test]
    fn a_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n\n  x\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 2);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 3);
        assert_eq!(strings[2].delta_line, 1);
        assert_eq!(strings[2].length, 3);
    }

    #[test]
    fn two_blank_lines_in_a_block_string_do_not_emit_tokens() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n\n\n  x\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 3);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_crlf_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r\n\r\n  x\r\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 2);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_cr_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r\r  x\r\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 2);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_block_string_ending_with_a_blank_line() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n  x\n\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].length, 3);
        assert_eq!(strings[2].delta_line, 2);
        assert_eq!(strings[2].length, 3);
    }

    #[test]
    fn a_crlf_block_string_splits_without_including_the_break() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r\n  the home\r\n  route\r\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 4);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 10);
        assert_eq!(strings[2].delta_line, 1);
        assert_eq!(strings[2].length, 7);
        assert_eq!(strings[3].delta_line, 1);
        assert_eq!(strings[3].length, 3);
    }

    #[test]
    fn a_cr_block_string_splits_without_including_the_break() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r  x\r\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 3);
        assert_eq!(strings[2].delta_line, 1);
        assert_eq!(strings[2].length, 3);
    }

    #[test]
    fn a_non_ascii_continuation_line_of_a_block_string_is_utf16_length() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n  café\n\"\"\" { bar }"),
            LspTokenType::String as u32,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 6);
    }

    #[test]
    fn a_multiline_leftover_token_splits_the_same_way() {
        let source = "\"\"\"\n  x";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 2);
        assert_eq!(lsp[0].token_type, LspTokenType::Operator as u32);
        assert_eq!(lsp[0].length, 3);
        assert_eq!(lsp[1].delta_line, 1);
        assert_eq!(lsp[1].delta_start, 0);
        assert_eq!(lsp[1].length, 3);
        assert_eq!(lsp[1].token_type, LspTokenType::Operator as u32);
    }

    #[test]
    fn a_multiline_leftover_with_a_blank_line() {
        let source = "\"\"\"\n\n  x";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 2);
        assert_eq!(lsp[0].length, 3);
        assert_eq!(lsp[1].delta_line, 2);
        assert_eq!(lsp[1].length, 3);
    }

    #[test]
    fn a_span_starting_at_a_line_break_emits_the_text_after_it() {
        let source = "\n  x";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 1);
        assert_eq!(lsp[0].delta_line, 1);
        assert_eq!(lsp[0].delta_start, 0);
        assert_eq!(lsp[0].length, 3);
    }

    #[test]
    fn no_tokens_encodes_empty() {
        let lsp = encode(&[], "");
        assert_eq!(lsp.len(), 0);
    }

    #[test]
    #[should_panic(expected = "contains no text to highlight")]
    fn a_span_of_only_line_breaks_panics() {
        let source = "\n\n";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "contains no text to highlight")]
    fn a_span_of_one_line_break_panics() {
        let source = "\n";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "contains no text to highlight")]
    fn a_span_of_only_crlf_panics() {
        let source = "\r\n";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "contains no text to highlight")]
    fn a_span_of_only_cr_panics() {
        let source = "\r";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Content,
            Span::from_usize(0, source.len()).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    fn utf16_length_of_a_non_ascii_token() {
        let source = "aéb";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::String,
            Span::from_usize(1, 3).wrap_some(),
        )
        .wrap_vec();
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 1);
        assert_eq!(lsp[0].delta_start, 1);
        assert_eq!(lsp[0].length, 1);
    }

    #[test]
    fn utf16_length_of_a_surrogate_pair() {
        let source = "a😀b";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::String,
            Span::from_usize(1, 5).wrap_some(),
        )
        .wrap_vec();
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 1);
        assert_eq!(lsp[0].delta_start, 1);
        assert_eq!(lsp[0].length, 2);
    }

    #[test]
    fn adjacent_spans_encode() {
        let source = "ab";
        let tokens = vec![
            WithGenericLocation::new(
                IsographSemanticToken::Keyword,
                Span::from_usize(0, 1).wrap_some(),
            ),
            WithGenericLocation::new(
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                Span::from_usize(1, 2).wrap_some(),
            ),
        ];
        let lsp = encode(&tokens, source);
        assert_eq!(lsp.len(), 2);
        assert_eq!(lsp[0].delta_start, 0);
        assert_eq!(lsp[0].length, 1);
        assert_eq!(lsp[1].delta_line, 0);
        assert_eq!(lsp[1].delta_start, 1);
        assert_eq!(lsp[1].length, 1);
    }

    #[test]
    #[should_panic(expected = "contains no text to highlight")]
    fn an_empty_span_panics() {
        let source = "a";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Keyword,
            Span::from_usize(0, 0).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "mutually exclusive and ordered")]
    fn overlapping_spans_panic() {
        let source = "abcd";
        let tokens = vec![
            WithGenericLocation::new(
                IsographSemanticToken::Keyword,
                Span::from_usize(0, 2).wrap_some(),
            ),
            WithGenericLocation::new(
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                Span::from_usize(1, 3).wrap_some(),
            ),
        ];
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "mutually exclusive and ordered")]
    fn out_of_order_spans_panic() {
        let source = "abcd";
        let tokens = vec![
            WithGenericLocation::new(
                IsographSemanticToken::Keyword,
                Span::from_usize(2, 4).wrap_some(),
            ),
            WithGenericLocation::new(
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                Span::from_usize(0, 1).wrap_some(),
            ),
        ];
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "should be less than or equal")]
    fn inverted_span_panics() {
        let source = "abcd";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Keyword,
            Span { start: 3, end: 1 }.wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn out_of_range_span_panics() {
        let source = "ab";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Keyword,
            Span::from_usize(0, 5).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "not a char boundary")]
    fn a_span_inside_a_multibyte_char_panics() {
        let source = "aéb";
        let tokens = WithGenericLocation::new(
            IsographSemanticToken::Keyword,
            Span::from_usize(2, 3).wrap_some(),
        )
        .wrap_vec();
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "strictly inside a line break")]
    fn a_span_strictly_inside_crlf_panics() {
        let source = "a\r\nb";
        let tokens = vec![
            WithGenericLocation::new(
                IsographSemanticToken::Keyword,
                Span::from_usize(0, 1).wrap_some(),
            ),
            WithGenericLocation::new(
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                Span::from_usize(2, 3).wrap_some(),
            ),
        ];
        encode(&tokens, source);
    }

    #[test]
    #[should_panic(expected = "mutually exclusive and ordered")]
    fn reversed_literals_panic() {
        let source = "iso(`entrypoint Query.A`)\niso(`entrypoint Query.B`)";
        let first = "entrypoint Query.A";
        let second = "entrypoint Query.B";
        let first_start = source
            .find(first)
            .expect("the first literal is in the file");
        let second_start = source
            .find(second)
            .expect("the second literal is in the file");
        let parsed_a = parse_iso_literal(first);
        let parsed_b = parse_iso_literal(second);
        lsp_semantic_tokens(
            LineIndex::new(source).reference(),
            [
                without_kinds(
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
                without_kinds(
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
            ],
        );
    }

    fn lsp_type_and_modifiers(
        token: IsographSemanticToken,
    ) -> (SemanticTokenType, Vec<SemanticTokenModifier>) {
        let legend = semantic_token_legend();
        let (token_type, modifiers) = lsp_token(token);
        let bits = modifier_bits(modifiers.iter().copied());
        (
            legend.token_types[token_type as usize].clone(),
            legend
                .token_modifiers
                .into_iter()
                .enumerate()
                .filter(|(index, _)| bits & 1 << index != 0)
                .map(|(_, modifier)| modifier)
                .collect(),
        )
    }

    #[test]
    fn each_token_maps_to_its_lsp_type_and_modifiers_through_the_legend() {
        let tokens = [
            IsographSemanticToken::Keyword,
            IsographSemanticToken::Type(DeclarationOrReference::Reference),
            IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            IsographSemanticToken::ObjectKey(DeclarationOrReference::Reference),
            IsographSemanticToken::DirectiveName,
            IsographSemanticToken::At,
            IsographSemanticToken::Variable(DeclarationOrReference::Reference),
            IsographSemanticToken::Number,
            IsographSemanticToken::String,
            IsographSemanticToken::Period,
            IsographSemanticToken::Content,
            IsographSemanticToken::Error,
            IsographSemanticToken::Boolean,
            IsographSemanticToken::Description,
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
            IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
            IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
            IsographSemanticToken::ObjectKey(DeclarationOrReference::Declaration),
            IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
        ];
        assert_eq!(
            tokens.map(lsp_type_and_modifiers),
            [
                (SemanticTokenType::KEYWORD, vec![]),
                (SemanticTokenType::TYPE, vec![]),
                (SemanticTokenType::PROPERTY, vec![]),
                (SemanticTokenType::PROPERTY, vec![]),
                (SemanticTokenType::DECORATOR, vec![]),
                (SemanticTokenType::DECORATOR, vec![]),
                (SemanticTokenType::PARAMETER, vec![]),
                (SemanticTokenType::NUMBER, vec![]),
                (SemanticTokenType::STRING, vec![]),
                (SemanticTokenType::OPERATOR, vec![]),
                (SemanticTokenType::OPERATOR, vec![]),
                (SemanticTokenType::COMMENT, vec![]),
                (
                    SemanticTokenType::VARIABLE,
                    vec![
                        SemanticTokenModifier::READONLY,
                        SemanticTokenModifier::DEFAULT_LIBRARY,
                        SemanticTokenModifier::new("constant"),
                    ],
                ),
                (
                    SemanticTokenType::STRING,
                    SemanticTokenModifier::DOCUMENTATION.wrap_vec(),
                ),
                (
                    SemanticTokenType::TYPE,
                    SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
                (
                    SemanticTokenType::PROPERTY,
                    SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
                (
                    SemanticTokenType::PARAMETER,
                    SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
                (
                    SemanticTokenType::PROPERTY,
                    SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
                (SemanticTokenType::ENUM_MEMBER, vec![]),
                (
                    SemanticTokenType::ENUM_MEMBER,
                    SemanticTokenModifier::DECLARATION.wrap_vec(),
                ),
            ]
        );
    }
}
