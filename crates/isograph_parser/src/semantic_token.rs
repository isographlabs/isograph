use prelude::Postfix;

use crate::{NonBracketTokenKind, SplitToken};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum IsographSemanticToken {
    Keyword,
    Type,
    FieldName,
    ObjectKey,
    GraphQLTypeName,
    DirectiveName,
    Variable,
    Argument,
    Integer,
    String,
    BooleanOrNull,
    Period,
    Colon,
    Equals,
    Parenthesis,
    Brace,
    Content,
    Bracket,
    Error,
    Description,
    At,
    Exclamation,
    Comma,
}

// Only leftover fill-in: extra, leftover chunks, the matcher's cut.
pub(crate) fn leftover_token(kind: SplitToken) -> Option<IsographSemanticToken> {
    match kind {
        SplitToken::NonBracket(NonBracketTokenKind::IntegerLiteral) => {
            IsographSemanticToken::Integer.wrap_some()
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
        SplitToken::NonBracket(NonBracketTokenKind::LineBreak | NonBracketTokenKind::EndOfFile) => {
            None
        }
        SplitToken::NonBracket(
            NonBracketTokenKind::At
            | NonBracketTokenKind::Colon
            | NonBracketTokenKind::Dollar
            | NonBracketTokenKind::Equals
            | NonBracketTokenKind::Exclamation
            | NonBracketTokenKind::Identifier
            | NonBracketTokenKind::FloatLiteral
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

    /// `text` is one token of kind `kind`, and the literal `text` records it as an `Error`
    /// token.
    fn assert_leftover_is_error(text: &str, kind: IsographLangTokenKind) {
        assert_eq!(
            tokenize(text)
                .iter()
                .map(|token| token.item)
                .collect::<Vec<_>>(),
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
