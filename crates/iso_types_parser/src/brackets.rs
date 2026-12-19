use std::ops::Range;

use super::{Bracket, ParseError, TokenKind};

/// A token, or a bracket and everything up to its closing bracket.
#[expect(dead_code, reason = "the parser is unimplemented")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Token(Token),
    Group(Group),
}

#[expect(dead_code, reason = "the parser is unimplemented")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Token {
    pub(super) kind: TokenKind,
    pub(super) span: Range<usize>,
}

#[expect(dead_code, reason = "the parser is unimplemented")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Group {
    pub(super) bracket: Bracket,
    pub(super) open: Range<usize>,
    pub(super) items: Vec<Item>,
    pub(super) close: Range<usize>,
}

/// The tokens of `source`, with each pair of brackets matched.
#[expect(dead_code, reason = "the parser is unimplemented")]
#[expect(unused_variables, reason = "the body is unimplemented")]
pub(super) fn match_brackets(source: &str) -> Result<Vec<Item>, ParseError> {
    unimplemented!()
}
