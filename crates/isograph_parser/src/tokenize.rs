use logos::Logos;
use span::{WithSpan, WithSpanPostfix};

use crate::{Comment, IsographLangTokenKind};
use prelude::Postfix;

/// Spaces and comments are skipped, so the spans of consecutive tokens need not
/// touch.
pub(crate) fn tokenize(literal: &str) -> impl Iterator<Item = WithSpan<IsographLangTokenKind>> {
    let mut lexer = IsographLangTokenKind::lexer(literal);
    std::iter::from_fn(move || {
        let kind = lexer.next()?;
        let kind = lexer.extras.error.take().unwrap_or(kind);
        kind.with_span(lexer.span().to()).wrap_some()
    })
}

/// The comments that `tokenize` skips.
pub(crate) fn comments(text: &str) -> Vec<WithSpan<Comment>> {
    let mut lexer = IsographLangTokenKind::lexer(text);
    lexer.by_ref().for_each(drop);
    lexer.extras.comments
}

pub fn identifier(text: &str) -> Option<intern::string_key::StringKey> {
    use intern::string_key::Intern;
    let token = tokenize(text).next()?;
    (token.item == IsographLangTokenKind::Identifier
        && token.location.as_usize_range() == (0..text.len()))
        .to_option()
        .map(|()| text.intern())
}

#[cfg(test)]
mod tests {
    use super::{comments, tokenize};
    use crate::{Comment, IsographLangTokenKind};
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
        let tokens = tokenized("@:,=>");
        let kinds = tokens.iter().map(|token| token.item).collect::<Vec<_>>();
        assert_eq!(
            kinds,
            vec![
                IsographLangTokenKind::At,
                IsographLangTokenKind::Colon,
                IsographLangTokenKind::Comma,
                IsographLangTokenKind::Arrow,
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
    fn integers_are_number_literals() {
        for text in ["0", "-0", "42", "-7", "9223372036854775807"] {
            assert_eq!(
                tokenized(text)[0].item,
                IsographLangTokenKind::NumberLiteral,
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn fractions_and_exponents_are_number_literals() {
        for text in ["1.5", "12.34", "0.0", "-1.5", "1e2", "1.5e2"] {
            let tokens = tokenized(text);
            assert_eq!(tokens.len(), 1, "for literal {text:?}");
            assert_eq!(
                tokens[0].item,
                IsographLangTokenKind::NumberLiteral,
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
    fn a_comment_is_no_token_and_its_text_has_no_meaning() {
        for (text, comment, closed) in [
            ("a // don't { é\n b", "// don't { é", Comment::Closed),
            (
                "a /* \" { \n // é */\n b",
                "/* \" { \n // é */",
                Comment::Closed,
            ),
            ("a /** x **/\n b", "/** x **/", Comment::Closed),
            ("a\n b //", "//", Comment::Closed),
            ("a\n b /*/", "/*/", Comment::Unclosed),
        ] {
            let kinds = tokenized(text)
                .iter()
                .map(|token| token.item)
                .collect::<Vec<_>>();
            assert_eq!(
                kinds,
                [
                    IsographLangTokenKind::Identifier,
                    IsographLangTokenKind::LineBreak,
                    IsographLangTokenKind::Identifier,
                ],
                "{text:?}"
            );
            let [found] = comments(text)
                .try_into()
                .expect("each text has one comment");
            assert_eq!(found.item, closed, "{text:?}");
            assert_eq!(&text[found.location.as_usize_range()], comment);
        }
    }

    #[test]
    fn a_string_can_contain_the_start_of_a_comment() {
        for text in ["\"// /*\"", "\"\"\"\n// /*\n\"\"\""] {
            assert_eq!(tokenized(text).len(), 1, "{text:?}");
            assert_eq!(comments(text), []);
        }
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
}
