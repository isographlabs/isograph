use std::ops::Range;

use logos::Logos;
use prelude::Postfix;

use crate::lexeme::Lexeme;
use crate::{Bracket, ParseError, ParseProblem, TokenKind};

/// A token, or a bracket and everything up to its closing bracket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    Token(Token),
    Group(Group),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) span: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Group {
    pub(crate) bracket: Bracket,
    pub(crate) open: Range<usize>,
    pub(crate) items: Vec<Item>,
    pub(crate) close: Range<usize>,
}

/// A group whose closing bracket is not yet read.
struct OpenGroup {
    bracket: Bracket,
    open: Range<usize>,
    items: Vec<Item>,
}

/// The tokens of `source`, with each pair of brackets matched.
pub(crate) fn match_brackets(source: &str) -> Result<Vec<Item>, ParseError> {
    let mut top_level = Vec::new();
    let mut open_groups = Vec::<OpenGroup>::new();
    let mut lexer = Lexeme::lexer(source);
    while let Some(lexeme) = lexer.next() {
        let span = lexer.span();
        let kind = token_kind(lexeme).map_err(|problem| ParseError {
            span: span.clone(),
            problem,
        })?;
        match kind {
            TokenKind::Open(bracket) => open_groups.push(OpenGroup {
                bracket,
                open: span,
                items: Vec::new(),
            }),
            TokenKind::Close(bracket) => {
                let group = open_groups
                    .pop()
                    .filter(|group| group.bracket == bracket)
                    .ok_or_else(|| ParseError {
                        span: span.clone(),
                        problem: ParseProblem::UnmatchedCloser(bracket),
                    })?;
                innermost_items(open_groups.as_mut_slice(), &mut top_level).push(Item::Group(
                    Group {
                        bracket: group.bracket,
                        open: group.open,
                        items: group.items,
                        close: span,
                    },
                ));
            }
            kind => innermost_items(open_groups.as_mut_slice(), &mut top_level)
                .push(Item::Token(Token { kind, span })),
        }
    }
    match open_groups.first() {
        Some(unclosed) => ParseError {
            span: unclosed.open.clone(),
            problem: ParseProblem::UnclosedBracket(unclosed.bracket),
        }
        .wrap_err(),
        None => top_level.wrap_ok(),
    }
}

fn innermost_items<'a>(
    open_groups: &'a mut [OpenGroup],
    top_level: &'a mut Vec<Item>,
) -> &'a mut Vec<Item> {
    match open_groups.last_mut() {
        Some(group) => &mut group.items,
        None => top_level,
    }
}

fn token_kind(lexeme: Lexeme) -> Result<TokenKind, ParseProblem> {
    match lexeme {
        Lexeme::UnsupportedCharacter => ParseProblem::UnsupportedCharacter.wrap_err(),
        Lexeme::LeadingZero => ParseProblem::LeadingZero.wrap_err(),
        Lexeme::TrailingCharacters => ParseProblem::TrailingCharacters.wrap_err(),
        Lexeme::MissingIntegerPart => ParseProblem::MissingIntegerPart.wrap_err(),
        Lexeme::UnterminatedString => ParseProblem::UnterminatedString.wrap_err(),
        Lexeme::LineBreak => TokenKind::LineBreak.wrap_ok(),
        Lexeme::Identifier => TokenKind::Identifier.wrap_ok(),
        Lexeme::Integer => TokenKind::Integer.wrap_ok(),
        Lexeme::Float => TokenKind::Float.wrap_ok(),
        Lexeme::String => TokenKind::String.wrap_ok(),
        Lexeme::Comma => TokenKind::Comma.wrap_ok(),
        Lexeme::Colon => TokenKind::Colon.wrap_ok(),
        Lexeme::Period => TokenKind::Period.wrap_ok(),
        Lexeme::LessThan => TokenKind::LessThan.wrap_ok(),
        Lexeme::GreaterThan => TokenKind::GreaterThan.wrap_ok(),
        Lexeme::OpenParenthesis => TokenKind::Open(Bracket::Parenthesis).wrap_ok(),
        Lexeme::CloseParenthesis => TokenKind::Close(Bracket::Parenthesis).wrap_ok(),
        Lexeme::OpenBrace => TokenKind::Open(Bracket::Brace).wrap_ok(),
        Lexeme::CloseBrace => TokenKind::Close(Bracket::Brace).wrap_ok(),
        Lexeme::OpenSquare => TokenKind::Open(Bracket::Square).wrap_ok(),
        Lexeme::CloseSquare => TokenKind::Close(Bracket::Square).wrap_ok(),
    }
}
