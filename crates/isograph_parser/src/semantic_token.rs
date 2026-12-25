use prelude::Postfix;
use span::{Span, WithOptionalSpan};

use crate::layout::Layout;
use crate::{NonBracketTokenKind, SplitToken};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DeclarationOrReference {
    Declaration,
    Reference,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum IsographSemanticToken {
    Keyword,
    Type(DeclarationOrReference),
    TypeParameter,
    AngleBracket,
    EnumMember(DeclarationOrReference),
    FieldName(DeclarationOrReference),
    ObjectKey(DeclarationOrReference),
    DirectiveName,
    Variable(DeclarationOrReference),
    Number,
    String,
    Boolean,
    Period,
    Colon,
    Arrow,
    Parenthesis,
    Brace,
    Content,
    Bracket,
    Error,
    Description,
    At,
    Comma,
    Comment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Deref)]
pub struct RecordedToken {
    #[deref]
    pub(crate) semantic: WithOptionalSpan<IsographSemanticToken>,
    pub(crate) layout: Layout,
}

impl RecordedToken {
    pub fn new(item: IsographSemanticToken, span: Span) -> Self {
        use IsographSemanticToken as Token;
        let layout = match item {
            Token::Keyword | Token::Arrow => Layout::Spaced,
            Token::Colon => Layout::SpaceAfter,
            Token::At | Token::Type(_) => Layout::SpaceBefore,
            Token::Description => Layout::OwnLine,
            Token::Comma => Layout::Separator,
            Token::Period => Layout::Tight,
            Token::TypeParameter
            | Token::EnumMember(_)
            | Token::FieldName(_)
            | Token::ObjectKey(_)
            | Token::DirectiveName
            | Token::Variable(_)
            | Token::Number
            | Token::String
            | Token::Boolean
            | Token::Content
            | Token::Error
            | Token::Comment
            | Token::AngleBracket
            | Token::Parenthesis
            | Token::Brace
            | Token::Bracket => Layout::Plain,
        };
        Self::with_layout(item, span, layout)
    }

    pub(crate) fn with_layout(item: IsographSemanticToken, span: Span, layout: Layout) -> Self {
        Self {
            semantic: WithOptionalSpan::new(item, span.wrap_some()),
            layout,
        }
    }

    pub(crate) fn separator() -> Self {
        Self {
            semantic: WithOptionalSpan::new(IsographSemanticToken::Comma, None),
            layout: Layout::Separator,
        }
    }

    pub(crate) fn blank_line() -> Self {
        Self {
            layout: Layout::BlankLine,
            ..Self::separator()
        }
    }
}

/// Interiors of paired delimiters and block descriptions, in closing order.
pub fn delimited_spans<'a>(
    text: &'a str,
    tokens: &'a [RecordedToken],
) -> impl Iterator<Item = Span> + 'a {
    let mut openings = Vec::new();
    tokens.iter().filter_map(move |token| {
        let span = token.location?;
        match token.layout {
            Layout::Open(_) => openings.push((token.item, span.end)),
            Layout::Close => {
                // An unmatched inner opener can precede an outer close.
                while let Some((kind, start)) = openings.pop() {
                    if kind == token.item {
                        return Span::new(start, span.start).wrap_some();
                    }
                }
            }
            _ if token.item == IsographSemanticToken::Description
                && text.get(span.as_usize_range())?.starts_with("\"\"\"") =>
            {
                return Span::new(span.start + 3, span.end - 3).wrap_some();
            }
            _ => {}
        }
        None
    })
}

pub(crate) fn leftover_token(kind: SplitToken) -> Option<IsographSemanticToken> {
    match kind {
        SplitToken::NonBracket(NonBracketTokenKind::NumberLiteral) => {
            IsographSemanticToken::Number.wrap_some()
        }
        SplitToken::NonBracket(
            NonBracketTokenKind::StringLiteral | NonBracketTokenKind::BlockStringLiteral,
        ) => IsographSemanticToken::String.wrap_some(),
        SplitToken::NonBracket(
            NonBracketTokenKind::Error
            | NonBracketTokenKind::ErrorUnterminatedString
            | NonBracketTokenKind::ErrorUnsupportedStringCharacter
            | NonBracketTokenKind::ErrorUnterminatedBlockString
            | NonBracketTokenKind::ErrorNumberLiteralLeadingZero
            | NonBracketTokenKind::ErrorNumberLiteralTrailingInvalid
            | NonBracketTokenKind::ErrorFloatLiteralMissingZero,
        ) => IsographSemanticToken::Error.wrap_some(),
        SplitToken::NonBracket(NonBracketTokenKind::LineBreak) => None,
        SplitToken::NonBracket(NonBracketTokenKind::Arrow) => {
            IsographSemanticToken::Arrow.wrap_some()
        }
        SplitToken::NonBracket(
            NonBracketTokenKind::At
            | NonBracketTokenKind::Colon
            | NonBracketTokenKind::Identifier
            | NonBracketTokenKind::Period
            | NonBracketTokenKind::Comma,
        ) => IsographSemanticToken::Content.wrap_some(),
        SplitToken::Bracket(_) => IsographSemanticToken::Bracket.wrap_some(),
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use crate::assert_semantic_tokens::assert_semantic_tokens;
    use crate::{IsographLangTokenKind, IsographSemanticToken, parse_iso_literal, tokenize};

    fn assert_leftover_is_error(text: &str, kind: IsographLangTokenKind) {
        assert_eq!(
            tokenize(text).map(|token| token.item).collect::<Vec<_>>(),
            kind.wrap_vec(),
            "for literal {text:?}"
        );
        assert_semantic_tokens(
            text,
            &parse_iso_literal(text).tokens,
            &[(IsographSemanticToken::Error, text)],
        );
    }

    #[test]
    fn a_leftover_unrecognized_character_is_an_error_token() {
        assert_leftover_is_error("-", IsographLangTokenKind::Error);
    }

    #[test]
    fn a_leftover_unterminated_string_is_an_error_token() {
        assert_leftover_is_error(
            "\"unterminated",
            IsographLangTokenKind::ErrorUnterminatedString,
        );
    }

    #[test]
    fn a_leftover_string_with_an_unsupported_character_is_an_error_token() {
        assert_leftover_is_error(
            "\"\\x\"",
            IsographLangTokenKind::ErrorUnsupportedStringCharacter,
        );
    }

    #[test]
    fn a_leftover_unterminated_block_string_is_an_error_token() {
        assert_leftover_is_error(
            "\"\"\"unterminated",
            IsographLangTokenKind::ErrorUnterminatedBlockString,
        );
    }

    #[test]
    fn a_leftover_number_with_a_leading_zero_is_an_error_token() {
        assert_leftover_is_error("01", IsographLangTokenKind::ErrorNumberLiteralLeadingZero);
    }

    #[test]
    fn a_leftover_number_with_an_invalid_trailing_character_is_an_error_token() {
        assert_leftover_is_error(
            "1.",
            IsographLangTokenKind::ErrorNumberLiteralTrailingInvalid,
        );
    }

    #[test]
    fn a_leftover_float_without_a_leading_zero_is_an_error_token() {
        assert_leftover_is_error(".5", IsographLangTokenKind::ErrorFloatLiteralMissingZero);
    }
}
