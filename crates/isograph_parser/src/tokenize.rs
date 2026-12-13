use logos::Logos;
use span::{WithSpan, WithSpanPostfix};

use crate::IsographLangTokenKind;
use prelude::Postfix;

/// Tokenize one literal: every token with its span, in order, ending at the end of the input
/// rather than with an `EndOfFile` token. The tokenizer skips spaces (line breaks are
/// tokens; the bracket matcher captures the ones at the literal's start and at a closed
/// group's interior's start), so consecutive tokens' spans need not touch.
pub(crate) fn tokenize(literal: &str) -> impl Iterator<Item = WithSpan<IsographLangTokenKind>> {
    let mut lexer = IsographLangTokenKind::lexer(literal);
    std::iter::from_fn(move || {
        let kind = lexer.next()?;
        let kind = lexer.extras.error_token.take().unwrap_or(kind);
        kind.with_span(lexer.span().to()).wrap_some()
    })
}

#[cfg(test)]
mod tests {
    use super::tokenize;
    use crate::IsographLangTokenKind;
    use span::{Span, WithSpan};

    fn tokenized(literal: &str) -> Vec<WithSpan<IsographLangTokenKind>> {
        tokenize(literal).collect()
    }

    #[test]
    fn tokens_carry_their_spans() {
        let tokens = tokenized("field Query.Foo");
        let kinds = tokens.iter().map(|token| token.item).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                IsographLangTokenKind::Identifier,
                IsographLangTokenKind::Identifier,
                IsographLangTokenKind::Period,
                IsographLangTokenKind::Identifier,
            ]
        );
        assert_eq!(tokens[0].location, Span::new(0, 5));
        assert_eq!(tokens[3].location, Span::new(12, 15));
    }

    #[test]
    fn spaces_produce_no_token_and_line_breaks_produce_one_each() {
        assert_eq!(tokenized("   \t "), vec![]);
        let tokens = tokenized("  \n\r\n ");
        let kinds = tokens.iter().map(|token| token.item).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                IsographLangTokenKind::LineBreak,
                IsographLangTokenKind::LineBreak,
            ]
        );
        assert_eq!(tokens[0].location, Span::new(2, 3));
        assert_eq!(tokens[1].location, Span::new(3, 5));
    }

    #[test]
    fn punctuation_and_sigils_are_their_kinds() {
        let tokens = tokenized("$@:=!,");
        let kinds = tokens.iter().map(|token| token.item).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                IsographLangTokenKind::Dollar,
                IsographLangTokenKind::At,
                IsographLangTokenKind::Colon,
                IsographLangTokenKind::Equals,
                IsographLangTokenKind::Exclamation,
                IsographLangTokenKind::Comma,
            ]
        );
    }

    #[test]
    fn a_string_and_a_block_string_are_their_kinds() {
        assert_eq!(
            tokenized("\"hi\"")[0].item,
            IsographLangTokenKind::StringLiteral
        );
        assert_eq!(
            tokenized("\"\"")[0].item,
            IsographLangTokenKind::StringLiteral
        );
        assert_eq!(
            tokenized("\"\"\"hi\"\"\"")[0].item,
            IsographLangTokenKind::BlockStringLiteral
        );
    }

    #[test]
    fn integers_are_their_kind() {
        for text in ["0", "-0", "42", "-7", "9223372036854775807"] {
            assert_eq!(
                tokenized(text)[0].item,
                IsographLangTokenKind::IntegerLiteral,
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn floats_are_their_kind() {
        for text in ["1.5", "12.34", "0.0", "-1.5", "1e2", "1.5e2"] {
            let tokens = tokenized(text);
            assert_eq!(tokens.len(), 1, "for literal {text:?}");
            assert_eq!(
                tokens[0].item,
                IsographLangTokenKind::FloatLiteral,
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn brackets_are_their_kinds() {
        let kinds = tokenized("(){}[]")
            .iter()
            .map(|token| token.item)
            .collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                IsographLangTokenKind::OpenParenthesis,
                IsographLangTokenKind::CloseParenthesis,
                IsographLangTokenKind::OpenBrace,
                IsographLangTokenKind::CloseBrace,
                IsographLangTokenKind::OpenBracket,
                IsographLangTokenKind::CloseBracket,
            ]
        );
    }

    #[test]
    fn number_and_string_errors_are_their_kinds() {
        assert_eq!(
            tokenized("01")[0].item,
            IsographLangTokenKind::ErrorNumberLiteralLeadingZero
        );
        assert_eq!(
            tokenized(".5")[0].item,
            IsographLangTokenKind::ErrorFloatLiteralMissingZero
        );
        assert_eq!(
            tokenized("1.")[0].item,
            IsographLangTokenKind::ErrorNumberLiteralTrailingInvalid
        );
        assert_eq!(tokenized("-")[0].item, IsographLangTokenKind::Error);
        let unterminated = tokenized("\"unterminated");
        assert_eq!(unterminated.len(), 1);
        assert_eq!(
            unterminated[0].item,
            IsographLangTokenKind::ErrorUnterminatedString
        );
        assert_eq!(unterminated[0].location, Span::new(0, 13));
        let block = tokenized("\"\"\"unterminated");
        assert_eq!(block.len(), 1);
        assert_eq!(
            block[0].item,
            IsographLangTokenKind::ErrorUnterminatedBlockString
        );
        assert_eq!(block[0].location, Span::new(0, 15));
        let unsupported = tokenized("\"\\x\"");
        assert_eq!(unsupported.len(), 1);
        assert_eq!(
            unsupported[0].item,
            IsographLangTokenKind::ErrorUnsupportedStringCharacter
        );
        assert_eq!(unsupported[0].location, Span::new(0, 4));
        let unterminated_at_newline = tokenized("\"hi\n");
        assert_eq!(unterminated_at_newline.len(), 2);
        assert_eq!(
            unterminated_at_newline[0].item,
            IsographLangTokenKind::ErrorUnterminatedString
        );
        assert_eq!(unterminated_at_newline[0].location, Span::new(0, 3));
        assert_eq!(
            unterminated_at_newline[1].item,
            IsographLangTokenKind::LineBreak
        );
    }

    #[test]
    fn a_control_character_in_a_block_string_does_not_panic() {
        let terminated = tokenized("\"\"\"\u{0000}\"\"\"");
        assert_eq!(terminated.len(), 1);
        assert_eq!(
            terminated[0].item,
            IsographLangTokenKind::BlockStringLiteral
        );
        let unterminated = tokenized("\"\"\"\u{0000}");
        assert_eq!(unterminated.len(), 1);
        assert_eq!(
            unterminated[0].item,
            IsographLangTokenKind::ErrorUnterminatedBlockString
        );
    }

    #[test]
    fn braces_display_one_brace() {
        assert_eq!(
            IsographLangTokenKind::OpenBrace.to_string(),
            "open brace ('{')"
        );
        assert_eq!(
            IsographLangTokenKind::CloseBrace.to_string(),
            "closing brace ('}')"
        );
    }
}
