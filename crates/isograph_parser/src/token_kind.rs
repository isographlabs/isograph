use logos::{Lexer, Logos, Skip};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::Comment;

#[derive(Default)]
pub(crate) struct TokenKindExtras {
    /// The kind of an error token.
    pub(crate) error: Option<IsographLangTokenKind>,
    /// The comments up to the current token.
    pub(crate) comments: Vec<WithSpan<Comment>>,
}

#[derive(Logos, Copy, Clone, Debug, Eq, PartialEq, derive_more::Display)]
#[logos(extras = TokenKindExtras)]
pub(crate) enum IsographLangTokenKind {
    #[regex(r"[ \t\f\ufeff]+", logos::skip)]
    #[regex(r"//[^\r\n]*", |lexer| skip_comment(lexer, Comment::Closed))]
    #[token("/*", skip_block_comment)]
    #[error]
    #[display("error")]
    Error,

    #[regex(r"\r\n|\n|\r")]
    #[display("line break")]
    LineBreak,

    #[display("unterminated string")]
    ErrorUnterminatedString,
    #[display("unsupported character in string")]
    ErrorUnsupportedStringCharacter,
    #[display("unterminated block string")]
    ErrorUnterminatedBlockString,

    #[token("@")]
    #[display("at symbol ('@')")]
    At,
    #[token("}")]
    CloseBrace,

    #[token("]")]
    CloseBracket,
    #[token("=>")]
    #[display("arrow ('=>')")]
    Arrow,
    #[token(">")]
    GreaterThan,
    #[token(")")]
    CloseParenthesis,
    #[token(":")]
    #[display("colon (':')")]
    Colon,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*")]
    #[display("identifier (e.g. 'x' or 'Foo')")]
    Identifier,

    #[regex("-?(0|[1-9][0-9]*)")]
    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)")]
    #[display("number (e.g. '42' or '3.14')")]
    NumberLiteral,

    #[regex("-?0[0-9]+(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)?")]
    #[display("unsupported number (int or float) literal")]
    ErrorNumberLiteralLeadingZero,

    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)?[.a-zA-Z_]")]
    #[display("unsupported number (int or float) literal")]
    ErrorNumberLiteralTrailingInvalid,

    #[regex("-?(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+)")]
    #[display("unsupported number (int or float) literal")]
    ErrorFloatLiteralMissingZero,

    #[token("{")]
    OpenBrace,

    #[token("[")]
    OpenBracket,
    #[token("<")]
    LessThan,
    #[token("(")]
    OpenParenthesis,
    #[token(".")]
    #[display("period ('.')")]
    Period,
    #[token(",")]
    #[display("comma (',')")]
    Comma,

    #[token("\"", lex_string)]
    #[display("string literal (e.g. '\"...\"')")]
    StringLiteral,

    #[token("\"\"\"", lex_block_string)]
    #[display("block string (e.g. '\"\"\"hi\"\"\"')")]
    BlockStringLiteral,
}

#[derive(Logos, Debug)]
pub(crate) enum StringToken {
    #[error]
    Error,

    #[token("\\\"", |_| '"')]
    #[token("\\\\", |_| '\\')]
    #[token("\\/", |_| '/')]
    #[token("\\b", |_| '\u{0008}')]
    #[token("\\f", |_| '\u{000c}')]
    #[token("\\n", |_| '\n')]
    #[token("\\r", |_| '\r')]
    #[token("\\t", |_| '\t')]
    EscapedCharacter(char),

    #[regex(
        r#"\\u[0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f][0-9A-Fa-f]"#,
        |lexer| u16::from_str_radix(&lexer.slice()[2..], 16).ok()
    )]
    EscapedUnicode(u16),

    #[token("\"")]
    Quote,

    #[regex(r#"\n|\r|\r\n"#)]
    LineTerminator,

    #[regex(r#"[\u0009\u0020\u0021\u0023-\u005B\u005D-\u{10FFFF}]+"#)]
    StringCharacters,
}

#[derive(Logos, Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum BlockStringToken {
    #[error]
    Error,

    #[token("\\\"\"\"")]
    EscapedTripleQuote,

    #[token("\"\"\"")]
    TripleQuote,

    #[regex(r#"[\u0009\u000A\u000D\u0020-\u{10FFFF}]"#)]
    Other,
}

fn lex_string(lexer: &mut Lexer<'_, IsographLangTokenKind>) -> bool {
    let remainder = lexer.remainder();
    let mut string_lexer = StringToken::lexer(remainder);
    let mut first_error: Option<IsographLangTokenKind> = None;
    while let Some(string_token) = string_lexer.next() {
        match string_token {
            StringToken::Quote => {
                lexer.bump(string_lexer.span().end);
                return match first_error {
                    None => true,
                    Some(kind) => {
                        lexer.extras.error = kind.wrap_some();
                        false
                    }
                };
            }
            StringToken::LineTerminator => {
                return fail_with(
                    lexer,
                    string_lexer.span().start,
                    first_error.unwrap_or(IsographLangTokenKind::ErrorUnterminatedString),
                );
            }
            StringToken::EscapedCharacter(_)
            | StringToken::EscapedUnicode(_)
            | StringToken::StringCharacters => {}
            StringToken::Error => {
                if first_error.is_none() {
                    first_error =
                        IsographLangTokenKind::ErrorUnsupportedStringCharacter.wrap_some();
                }
            }
        }
    }
    fail_with(
        lexer,
        lexer.remainder().len(),
        first_error.unwrap_or(IsographLangTokenKind::ErrorUnterminatedString),
    )
}

fn fail_with(
    lexer: &mut Lexer<'_, IsographLangTokenKind>,
    n: usize,
    kind: IsographLangTokenKind,
) -> bool {
    lexer.bump(n);
    lexer.extras.error = kind.wrap_some();
    false
}

fn skip_block_comment(lexer: &mut Lexer<'_, IsographLangTokenKind>) -> Skip {
    const CLOSING: &str = "*/";
    let remainder = lexer.remainder();
    let (length, comment) = match remainder.find(CLOSING) {
        Some(start) => (start + CLOSING.len(), Comment::Closed),
        None => (remainder.len(), Comment::Unclosed),
    };
    lexer.bump(length);
    skip_comment(lexer, comment)
}

fn skip_comment(lexer: &mut Lexer<'_, IsographLangTokenKind>, comment: Comment) -> Skip {
    let comment = comment.with_span(lexer.span().to());
    lexer.extras.comments.push(comment);
    Skip
}

fn lex_block_string(lexer: &mut Lexer<'_, IsographLangTokenKind>) -> bool {
    let remainder = lexer.remainder();
    let mut string_lexer = BlockStringToken::lexer(remainder);
    while let Some(string_token) = string_lexer.next() {
        match string_token {
            BlockStringToken::TripleQuote => {
                lexer.bump(string_lexer.span().end);
                return true;
            }
            BlockStringToken::EscapedTripleQuote
            | BlockStringToken::Other
            | BlockStringToken::Error => {}
        }
    }
    fail_with(
        lexer,
        lexer.remainder().len(),
        IsographLangTokenKind::ErrorUnterminatedBlockString,
    )
}
