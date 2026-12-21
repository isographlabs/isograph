use prelude::Postfix;

use crate::layout::{Group, Layout};
use crate::{NonBracketTokenKind, SplitToken};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum DeclarationOrReference {
    Declaration,
    Reference,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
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
    Parenthesis,
    Brace,
    RecordBrace,
    Close,
    CloseRecordBrace,
    Content,
    Bracket,
    Error,
    Description,
    VariantDescription,
    At,
    Comma,
}

impl IsographSemanticToken {
    pub(crate) fn layout(self, lexeme: Option<&str>) -> (Layout, &str) {
        let layout = match self {
            Self::Keyword => Layout::Spaced,
            Self::Colon => Layout::SpaceAfter,
            Self::At | Self::Type(_) | Self::VariantDescription => Layout::SpaceBefore,
            Self::Description => Layout::OwnLine,
            Self::Comma => Layout::Separator,
            Self::AngleBracket => Layout::Open(Group::Inline),
            Self::Brace => Layout::Open(Group::Block),
            Self::RecordBrace => Layout::Open(Group::Padded),
            Self::Parenthesis | Self::Bracket => Layout::Open(Group::Compact),
            Self::CloseRecordBrace => Layout::ClosePadded,
            Self::Close => Layout::Close,
            Self::TypeParameter
            | Self::EnumMember(_)
            | Self::FieldName(_)
            | Self::ObjectKey(_)
            | Self::DirectiveName
            | Self::Variable(_)
            | Self::Number
            | Self::String
            | Self::Boolean
            | Self::Period
            | Self::Content
            | Self::Error => Layout::Plain,
        };
        (layout, lexeme.unwrap_or(","))
    }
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
        SplitToken::NonBracket(NonBracketTokenKind::LineBreak | NonBracketTokenKind::EndOfFile) => {
            None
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
