use logos::Logos;

/// A token of the source, or a run of characters that is no token. The
/// number rules are those of `isograph_parser`'s tokenizer.
#[expect(dead_code, reason = "the tokenizer is unimplemented")]
#[derive(Logos, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lexeme {
    #[regex(r"[ \t\f﻿]+", logos::skip)]
    #[error]
    UnsupportedCharacter,
    #[regex(r"\r\n|\n|\r")]
    LineBreak,
    #[regex("[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier,
    #[regex("-?(0|[1-9][0-9]*)")]
    Integer,
    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)")]
    Float,
    #[regex("-?0[0-9]+(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)?")]
    LeadingZero,
    #[regex("-?(0|[1-9][0-9]*)(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+|[eE][+-]?[0-9]+)?[.a-zA-Z_]")]
    TrailingCharacters,
    #[regex("-?(\\.[0-9]+[eE][+-]?[0-9]+|\\.[0-9]+)")]
    MissingIntegerPart,
    #[regex(r#""([^"\\\r\n]|\\.)*""#)]
    String,
    #[regex(r#""([^"\\\r\n]|\\.)*"#)]
    UnterminatedString,
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token(".")]
    Period,
    #[token("<")]
    LessThan,
    #[token(">")]
    GreaterThan,
    #[token("(")]
    OpenParenthesis,
    #[token(")")]
    CloseParenthesis,
    #[token("{")]
    OpenBrace,
    #[token("}")]
    CloseBrace,
    #[token("[")]
    OpenSquare,
    #[token("]")]
    CloseSquare,
}
