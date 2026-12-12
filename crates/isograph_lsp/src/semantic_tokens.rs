use isograph_compiler::IsoLiteralStartIndex;
use isograph_parser::IsographSemanticToken;
use lsp_types::{SemanticTokenModifier, SemanticTokenType, SemanticTokensLegend};
use prelude::Postfix;
use span::{Span, WithOptionalSpan, WithSpan, WithSpanPostfix};

use crate::line_index::{LineBreak, LineIndex};

/// Parser tokens whose spans are relative to each iso interior.
/// `literals` is every interior in `page_content`, left to right, with its file start.
pub fn lsp_semantic_tokens<'a>(
    page_content: &str,
    literals: impl IntoIterator<
        Item = (
            IsoLiteralStartIndex,
            &'a [WithOptionalSpan<IsographSemanticToken>],
        ),
    >,
) -> Vec<lsp_types::SemanticToken> {
    let index = LineIndex::new(page_content);
    let cursor = LineCursor::new(index.reference());
    if page_content.is_ascii() {
        lsp_semantic_tokens_with(page_content, cursor, literals, |span| span.len())
    } else {
        lsp_semantic_tokens_with(page_content, cursor, literals, |span| {
            page_content[span.as_usize_range()].encode_utf16().count() as u32
        })
    }
}

/// `utf16_len` is the number of UTF-16 code units of `text` in a span.
fn lsp_semantic_tokens_with<'a>(
    text: &str,
    mut cursor: LineCursor<'_>,
    literals: impl IntoIterator<
        Item = (
            IsoLiteralStartIndex,
            &'a [WithOptionalSpan<IsographSemanticToken>],
        ),
    >,
    utf16_len: impl Fn(Span) -> u32,
) -> Vec<lsp_types::SemanticToken> {
    let mut previous_token_end = 0u32;
    let mut last_start = LastStart { line: 0, offset: 0 };
    let mut encoded = Vec::new();
    for (offset, tokens) in literals {
        // An estimate. A comma has no LSP token, and a token on several lines has several.
        encoded.reserve(tokens.len());
        for token in file_tokens(offset, tokens) {
            let span = token.location;
            cursor = cursor.check_span(text, span, previous_token_end);
            previous_token_end = span.end;
            token_pieces(cursor, span, |piece| {
                encoded.push(lsp_semantic_token(
                    token.item, piece, last_start, &utf16_len,
                ));
                last_start = LastStart {
                    line: piece.line,
                    offset: piece.span.start,
                };
            });
        }
    }
    encoded
}

/// The tokens of one literal that have a location, with spans relative to the file.
fn file_tokens(
    offset: IsoLiteralStartIndex,
    tokens: &[WithOptionalSpan<IsographSemanticToken>],
) -> impl Iterator<Item = WithSpan<IsographSemanticToken>> {
    let offset = offset.0 as u32;
    tokens
        .iter()
        .filter(|token| token.item != IsographSemanticToken::Comma)
        .filter_map(move |token| {
            token
                .item
                .with_span(token.location?.with_offset(offset))
                .wrap_some()
        })
}

/// The part of a token on one line, without the line break.
#[derive(Copy, Clone)]
struct Piece {
    /// The 0-based number of the line.
    line: u32,
    line_start: u32,
    span: Span,
}

/// Calls `emit` with each piece of the token at `span`, first line first. `cursor` is the
/// line of `span.start`. A line on which the span covers only the line break has no piece.
/// Panics if the token has no piece.
fn token_pieces(cursor: LineCursor<'_>, span: Span, mut emit: impl FnMut(Piece)) {
    let piece_count = match cursor.current_line_break() {
        Some(line_break) if line_break.start < span.end => {
            std::iter::successors(cursor.wrap_some(), LineCursor::next_line)
                .take_while(|line| line.line_start < span.end)
                .filter_map(|line| line.piece(span))
                .inspect(|piece| emit(piece.dereference()))
                .count()
        }
        // The token ends on its first line, as almost every token does. This arm reaches the
        // one piece without the walk over the lines.
        _ => cursor
            .piece(span)
            .into_iter()
            .inspect(|piece| emit(piece.dereference()))
            .count(),
    };
    assert!(
        piece_count > 0,
        "semantic token span {}..{} contains no text to highlight",
        span.start,
        span.end,
    );
}

/// One LSP token for `piece`.
///
/// `delta_line` is the piece's line minus `last_start.line`. If that is 0, `delta_start`
/// is UTF-16 of `last_start.offset..piece.span.start`. Otherwise `delta_start` is
/// UTF-16 from column 0 of the piece's line. `length` is UTF-16 of the piece.
fn lsp_semantic_token(
    token: IsographSemanticToken,
    piece: Piece,
    last_start: LastStart,
    utf16_len: impl Fn(Span) -> u32,
) -> lsp_types::SemanticToken {
    let delta_line = piece.line - last_start.line;
    let delta_start_origin = match delta_line {
        0 => last_start.offset,
        _ => piece.line_start,
    };
    lsp_types::SemanticToken {
        delta_line,
        delta_start: utf16_len(Span::new(delta_start_origin, piece.span.start)),
        length: utf16_len(piece.span),
        token_type: lsp_type_index(token),
        token_modifiers_bitset: 0,
    }
}

/// Previous emitted piece's line and byte start.
#[derive(Copy, Clone)]
struct LastStart {
    line: u32,
    offset: u32,
}

/// One line of a text, and the line breaks from the end of that line to the end of the text.
#[derive(Copy, Clone)]
struct LineCursor<'a> {
    /// The 0-based number of the line.
    line: u32,
    line_start: u32,
    /// The line break that ends the line, then every later line break.
    breaks: &'a [LineBreak],
}

// `lsp_semantic_tokens` is generic, so the crate that calls it compiles the loop over the
// tokens. The `#[inline]` attributes let that crate inline these methods into the loop.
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

    /// The line that holds `offset`. An `offset` before this line gives this line.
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

    /// The part of `span` on this line, without the line break. `None` if `span` has no
    /// text on this line.
    #[inline]
    fn piece(&self, span: Span) -> Option<Piece> {
        let start = span.start.max(self.line_start);
        let end = self
            .current_line_break()
            .map_or(span.end, |line_break| span.end.min(line_break.start));
        (start < end).then(|| Piece {
            line: self.line,
            line_start: self.line_start,
            span: Span::new(start, end),
        })
    }

    /// The line of `span.start`. Panics unless `span` can be the span of a token that follows
    /// a token that ends at `previous_token_end`.
    // With `#[inline]`, LLVM keeps this method as a call that returns the line through memory.
    #[inline(always)]
    fn check_span(self, text: &str, span: Span, previous_token_end: u32) -> Self {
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
        let at_start = self.check_offset(text, span.start);
        at_start.check_offset(text, span.end);
        at_start
    }

    /// The line that holds `offset`. Panics unless a token can start or end at `offset`.
    #[inline]
    fn check_offset(self, text: &str, offset: u32) -> Self {
        let len = text.len() as u32;
        assert!(
            offset <= len,
            "byte {} is out of range for a document of length {}",
            offset,
            len,
        );
        assert!(
            text.is_char_boundary(offset as usize),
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

/// Index in this slice is `token_type`. Unused slots keep the origin numbering.
const LEGEND_TOKEN_TYPES: &[SemanticTokenType] = &[
    SemanticTokenType::NAMESPACE,
    SemanticTokenType::TYPE,
    SemanticTokenType::CLASS,
    SemanticTokenType::ENUM,
    SemanticTokenType::INTERFACE,
    SemanticTokenType::STRUCT,
    SemanticTokenType::TYPE_PARAMETER,
    SemanticTokenType::PARAMETER,
    SemanticTokenType::VARIABLE,
    SemanticTokenType::PROPERTY,
    SemanticTokenType::ENUM_MEMBER,
    SemanticTokenType::EVENT,
    SemanticTokenType::FUNCTION,
    SemanticTokenType::METHOD,
    SemanticTokenType::MACRO,
    SemanticTokenType::KEYWORD,
    SemanticTokenType::MODIFIER,
    SemanticTokenType::COMMENT,
    SemanticTokenType::STRING,
    SemanticTokenType::NUMBER,
    SemanticTokenType::REGEXP,
    SemanticTokenType::OPERATOR,
    SemanticTokenType::DECORATOR,
];

const LEGEND_TOKEN_MODIFIERS: &[SemanticTokenModifier] = &[
    SemanticTokenModifier::DECLARATION,
    SemanticTokenModifier::DEFINITION,
    SemanticTokenModifier::READONLY,
    SemanticTokenModifier::STATIC,
    SemanticTokenModifier::DEPRECATED,
    SemanticTokenModifier::ABSTRACT,
    SemanticTokenModifier::ASYNC,
];

pub fn semantic_token_legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: LEGEND_TOKEN_TYPES.to_vec(),
        token_modifiers: LEGEND_TOKEN_MODIFIERS.to_vec(),
    }
}

const TYPE: u32 = 1;
const CLASS: u32 = 2;
const TYPE_PARAMETER: u32 = 6;
#[cfg_attr(not(test), expect(dead_code))]
const PARAMETER: u32 = 7;
const VARIABLE: u32 = 8;
#[cfg_attr(not(test), expect(dead_code))]
const PROPERTY: u32 = 9;
const FUNCTION: u32 = 12;
const METHOD: u32 = 13;
const KEYWORD: u32 = 15;
const COMMENT: u32 = 17;
const STRING: u32 = 18;
const NUMBER: u32 = 19;
const OPERATOR: u32 = 21;
const DECORATOR: u32 = 22;

fn lsp_type_index(token: IsographSemanticToken) -> u32 {
    match token {
        IsographSemanticToken::Keyword => KEYWORD,
        IsographSemanticToken::Type => CLASS,
        IsographSemanticToken::FieldName => METHOD,
        IsographSemanticToken::ObjectKey | IsographSemanticToken::Argument => TYPE_PARAMETER,
        IsographSemanticToken::GraphQLTypeName => TYPE,
        IsographSemanticToken::DirectiveName | IsographSemanticToken::At => DECORATOR,
        IsographSemanticToken::Variable => FUNCTION,
        IsographSemanticToken::BooleanOrNull => VARIABLE,
        IsographSemanticToken::Integer => NUMBER,
        IsographSemanticToken::String | IsographSemanticToken::Description => STRING,
        IsographSemanticToken::Period
        | IsographSemanticToken::Colon
        | IsographSemanticToken::Equals
        | IsographSemanticToken::Parenthesis
        | IsographSemanticToken::Brace
        | IsographSemanticToken::Content
        | IsographSemanticToken::Bracket
        | IsographSemanticToken::Exclamation
        | IsographSemanticToken::Comma => OPERATOR,
        IsographSemanticToken::Error => COMMENT,
    }
}

#[cfg(test)]
mod tests {
    use isograph_compiler::IsoLiteralStartIndex;
    use isograph_parser::{IsographSemanticToken, parse_iso_literal};
    use lsp_types::{SemanticToken, SemanticTokenType};
    use prelude::Postfix;
    use span::{Span, WithGenericLocation, WithOptionalSpan};

    use super::{
        CLASS, COMMENT, DECORATOR, FUNCTION, KEYWORD, METHOD, NUMBER, OPERATOR, PARAMETER,
        PROPERTY, STRING, TYPE, TYPE_PARAMETER, VARIABLE, lsp_semantic_tokens, lsp_type_index,
        semantic_token_legend,
    };

    fn encoded(source: &str) -> Vec<SemanticToken> {
        let parsed = parse_iso_literal(source);
        encode(&parsed.tokens, source)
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
        lsp_semantic_tokens(page_content, [(IsoLiteralStartIndex(0), tokens)])
    }

    fn start_of(page_content: &str, interior: &str) -> IsoLiteralStartIndex {
        IsoLiteralStartIndex(
            page_content
                .find(interior)
                .expect("the fixture contains the interior"),
        )
    }

    #[test]
    fn entrypoint_encodes_as_keyword_class_operator_method() {
        let lsp = encoded("entrypoint Query.foo");
        assert_eq!(lsp.len(), 4);
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, 0);
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, KEYWORD);
        assert_eq!(lsp[0].token_modifiers_bitset, 0);
        assert_eq!(lsp[1].delta_line, 0);
        assert_eq!(lsp[1].delta_start, 11);
        assert_eq!(lsp[1].length, 5);
        assert_eq!(lsp[1].token_type, CLASS);
        assert_eq!(lsp[2].delta_line, 0);
        assert_eq!(lsp[2].delta_start, 5);
        assert_eq!(lsp[2].length, 1);
        assert_eq!(lsp[2].token_type, OPERATOR);
        assert_eq!(lsp[3].delta_line, 0);
        assert_eq!(lsp[3].delta_start, 1);
        assert_eq!(lsp[3].length, 3);
        assert_eq!(lsp[3].token_type, METHOD);
    }

    #[test]
    fn extraction_offset_shifts_the_first_delta_start() {
        let prefix = "const x = iso(`";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            source.reference(),
            [(IsoLiteralStartIndex(prefix.len()), parsed.tokens.as_slice())],
        );
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, prefix.len() as u32);
        assert_eq!(lsp[0].token_type, KEYWORD);
        assert_eq!(lsp[1].token_type, CLASS);
        assert_eq!(&source[prefix.len()..prefix.len() + 5], "field");
    }

    #[test]
    fn extraction_offset_after_a_newline_sets_delta_line() {
        let prefix = "const x = iso(`\n  ";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            source.reference(),
            [(IsoLiteralStartIndex(prefix.len()), parsed.tokens.as_slice())],
        );
        assert_eq!(lsp[0].delta_line, 1);
        assert_eq!(lsp[0].delta_start, 2);
        assert_eq!(lsp[0].token_type, KEYWORD);
        assert_eq!(lsp[0].length, 5);
    }

    #[test]
    fn extraction_offset_counts_utf16_in_the_prefix() {
        let prefix = "const é = iso(`";
        let literal = "field Pet.fullName { id }";
        let source = format!("{prefix}{literal}`)");
        let parsed = parse_iso_literal(literal);
        let lsp = lsp_semantic_tokens(
            source.reference(),
            [(IsoLiteralStartIndex(prefix.len()), parsed.tokens.as_slice())],
        );
        assert_eq!(prefix.len(), 16);
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(lsp[0].delta_start, 15);
        assert_eq!(lsp[0].token_type, KEYWORD);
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
            source,
            [
                (
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
                (
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
            ],
        );
        assert_eq!(lsp.len(), 8);
        assert_eq!(lsp[4].delta_line, 1);
        assert_eq!(lsp[4].delta_start, 5);
        assert_eq!(lsp[4].length, 10);
        assert_eq!(lsp[4].token_type, KEYWORD);
        assert_eq!(lsp[7].delta_line, 0);
        assert_eq!(lsp[7].delta_start, 1);
        assert_eq!(lsp[7].token_type, METHOD);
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
            source,
            [
                (
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
                (
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
            ],
        );
        assert_eq!(lsp.len(), 8);
        assert_eq!(lsp[4].delta_line, 0);
        assert_eq!(lsp[4].delta_start, 9);
        assert_eq!(lsp[4].token_type, KEYWORD);
    }

    #[test]
    fn a_ts_file_interior_places_entrypoint_at_its_column() {
        let page_content = "export const Home = iso(`entrypoint Query.HomeRoute`)";
        let interior = "entrypoint Query.HomeRoute";
        let parsed = parse_iso_literal(interior);
        let lsp = lsp_semantic_tokens(
            page_content,
            [(start_of(page_content, interior), parsed.tokens.as_slice())],
        );
        assert_eq!(lsp[0].delta_line, 0);
        assert_eq!(
            lsp[0].delta_start,
            "export const Home = iso(`".encode_utf16().count() as u32
        );
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, KEYWORD);
    }

    #[test]
    fn a_newline_prefix_increments_delta_line_and_keeps_delta_start() {
        let original = "export const Home = iso(`entrypoint Query.HomeRoute`)";
        let interior = "entrypoint Query.HomeRoute";
        let parsed = parse_iso_literal(interior);
        let without_prefix = lsp_semantic_tokens(
            original,
            [(start_of(original, interior), parsed.tokens.as_slice())],
        );
        let page_content = format!("const x = 1;\n{original}");
        let lsp = lsp_semantic_tokens(
            page_content.as_str(),
            [(
                start_of(page_content.as_str(), interior),
                parsed.tokens.as_slice(),
            )],
        );
        assert_eq!(lsp[0].delta_line, 1);
        assert_eq!(lsp[0].delta_start, without_prefix[0].delta_start);
        assert_eq!(lsp[0].length, 10);
        assert_eq!(lsp[0].token_type, KEYWORD);
    }

    #[test]
    fn empty_literals_encodes_empty() {
        let lsp = lsp_semantic_tokens("export const Home = 1;", []);
        assert_eq!(lsp.len(), 0);
    }

    #[test]
    fn tokens_on_successive_lines_set_delta_line() {
        let lsp = encoded("field Query.Foo {\n  bar\n}");
        assert_eq!(lsp.len(), 7);
        assert_eq!(lsp[4].token_type, OPERATOR);
        assert_eq!(lsp[4].length, 1);
        assert_eq!(lsp[5].delta_line, 1);
        assert_eq!(lsp[5].delta_start, 2);
        assert_eq!(lsp[5].length, 3);
        assert_eq!(lsp[5].token_type, METHOD);
        assert_eq!(lsp[6].delta_line, 1);
        assert_eq!(lsp[6].delta_start, 0);
        assert_eq!(lsp[6].length, 1);
        assert_eq!(lsp[6].token_type, OPERATOR);
    }

    #[test]
    fn a_blank_line_between_parser_tokens_increments_delta_line() {
        let lsp = encoded("field Query.Foo {\n\n  bar\n}");
        assert_eq!(lsp.len(), 7);
        assert_eq!(lsp[5].delta_line, 2);
        assert_eq!(lsp[5].delta_start, 2);
        assert_eq!(lsp[5].token_type, METHOD);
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
        let strings = of_type(&lsp, STRING);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].delta_line, 0);
        assert_eq!(strings[0].delta_start, 4);
        assert_eq!(strings[0].length, 16);
        assert_eq!(lsp[5].token_type, OPERATOR);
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
        let strings = of_type(&encoded(source), STRING);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 6);
        assert_eq!(strings[0].delta_line, 0);
    }

    #[test]
    fn an_empty_quoted_string_is_one_lsp_token() {
        let strings = of_type(&encoded("field Query.Foo \"\" { bar }"), STRING);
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
        let strings = of_type(&encoded(source), STRING);
        assert_eq!(strings.len(), 1);
        assert_eq!(strings[0].length, 8);
    }

    #[test]
    fn an_empty_block_string_is_one_lsp_token() {
        let strings = of_type(&encoded("field Query.Foo \"\"\"\"\"\" { bar }"), STRING);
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
        let strings = of_type(&lsp, STRING);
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
        assert_eq!(lsp[8].token_type, OPERATOR);
    }

    #[test]
    fn a_block_string_with_content_on_the_opening_line() {
        let source = "field Query.Foo \"\"\"the home\n  route\n\"\"\" { bar }";
        let strings = of_type(&encoded(source), STRING);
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
        let strings = of_type(&lsp, STRING);
        assert_eq!(strings.len(), 2);
        assert_eq!(strings[0].length, 3);
        assert_eq!(strings[1].delta_line, 1);
        assert_eq!(strings[1].delta_start, 0);
        assert_eq!(strings[1].length, 10);
        assert_eq!(lsp[6].delta_line, 0);
        assert_eq!(lsp[6].delta_start, 11);
        assert_eq!(lsp[6].token_type, OPERATOR);
    }

    #[test]
    fn a_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n\n  x\n\"\"\" { bar }"),
            STRING,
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
            STRING,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 3);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_crlf_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r\n\r\n  x\r\n\"\"\" { bar }"),
            STRING,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 2);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_cr_blank_line_in_a_block_string_does_not_emit_a_token() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\r\r  x\r\"\"\" { bar }"),
            STRING,
        );
        assert_eq!(strings.len(), 3);
        assert_eq!(strings[1].delta_line, 2);
        assert_eq!(strings[1].length, 3);
    }

    #[test]
    fn a_block_string_ending_with_a_blank_line() {
        let strings = of_type(
            &encoded("field Query.Foo \"\"\"\n  x\n\n\"\"\" { bar }"),
            STRING,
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
            STRING,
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
            STRING,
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
            STRING,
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
        assert_eq!(lsp[0].token_type, OPERATOR);
        assert_eq!(lsp[0].length, 3);
        assert_eq!(lsp[1].delta_line, 1);
        assert_eq!(lsp[1].delta_start, 0);
        assert_eq!(lsp[1].length, 3);
        assert_eq!(lsp[1].token_type, OPERATOR);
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
                IsographSemanticToken::Type,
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
                IsographSemanticToken::Type,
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
                IsographSemanticToken::Type,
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
                IsographSemanticToken::Type,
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
            source,
            [
                (
                    IsoLiteralStartIndex(second_start),
                    parsed_b.tokens.as_slice(),
                ),
                (
                    IsoLiteralStartIndex(first_start),
                    parsed_a.tokens.as_slice(),
                ),
            ],
        );
    }

    #[test]
    fn lsp_type_index_matches_the_legend() {
        let types = semantic_token_legend().token_types;
        assert_eq!(types.len(), 23);
        assert_eq!(types[TYPE as usize], SemanticTokenType::TYPE);
        assert_eq!(types[CLASS as usize], SemanticTokenType::CLASS);
        assert_eq!(
            types[TYPE_PARAMETER as usize],
            SemanticTokenType::TYPE_PARAMETER
        );
        assert_eq!(types[PARAMETER as usize], SemanticTokenType::PARAMETER);
        assert_eq!(types[VARIABLE as usize], SemanticTokenType::VARIABLE);
        assert_eq!(types[PROPERTY as usize], SemanticTokenType::PROPERTY);
        assert_eq!(types[FUNCTION as usize], SemanticTokenType::FUNCTION);
        assert_eq!(types[METHOD as usize], SemanticTokenType::METHOD);
        assert_eq!(types[KEYWORD as usize], SemanticTokenType::KEYWORD);
        assert_eq!(types[COMMENT as usize], SemanticTokenType::COMMENT);
        assert_eq!(types[STRING as usize], SemanticTokenType::STRING);
        assert_eq!(types[NUMBER as usize], SemanticTokenType::NUMBER);
        assert_eq!(types[OPERATOR as usize], SemanticTokenType::OPERATOR);
        assert_eq!(types[DECORATOR as usize], SemanticTokenType::DECORATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Keyword), KEYWORD);
        assert_eq!(lsp_type_index(IsographSemanticToken::Type), CLASS);
        assert_eq!(lsp_type_index(IsographSemanticToken::FieldName), METHOD);
        assert_eq!(
            lsp_type_index(IsographSemanticToken::ObjectKey),
            TYPE_PARAMETER
        );
        assert_eq!(lsp_type_index(IsographSemanticToken::GraphQLTypeName), TYPE);
        assert_eq!(
            lsp_type_index(IsographSemanticToken::DirectiveName),
            DECORATOR
        );
        assert_eq!(lsp_type_index(IsographSemanticToken::Variable), FUNCTION);
        assert_eq!(
            lsp_type_index(IsographSemanticToken::Argument),
            TYPE_PARAMETER
        );
        assert_eq!(lsp_type_index(IsographSemanticToken::Integer), NUMBER);
        assert_eq!(lsp_type_index(IsographSemanticToken::String), STRING);
        assert_eq!(
            lsp_type_index(IsographSemanticToken::BooleanOrNull),
            VARIABLE
        );
        assert_eq!(lsp_type_index(IsographSemanticToken::Period), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Colon), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Equals), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Parenthesis), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Brace), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Content), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Bracket), OPERATOR);
        assert_eq!(lsp_type_index(IsographSemanticToken::Error), COMMENT);
    }
}
