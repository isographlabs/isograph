mod brackets;
mod grammar;
mod lexeme;

#[cfg(test)]
mod tests;

use std::ops::Range;

use iso_types::{EntityDeclaration, Value, WrittenType};
use prelude::Postfix;

use crate::brackets::match_brackets;
use crate::grammar::Cursor;

/// The declarations of `source`, each starting on its own line.
pub fn parse_declarations(source: &str) -> Result<Vec<EntityDeclaration>, ParseError> {
    let items = match_brackets(source)?;
    grammar::declarations(&mut Cursor::top_level(source, items.as_slice()))
}

/// The one type that `source` writes, `Option<Array<Number>>`.
pub fn parse_type(source: &str) -> Result<WrittenType, ParseError> {
    parse_one(source, grammar::written_type)
}

/// The one value that `source` writes,
/// `Filter.Between(Range { from: 1, to: 16 })`.
pub fn parse_value(source: &str) -> Result<Value, ParseError> {
    parse_one(source, grammar::value)
}

/// The one item that `parse` reads from `source`, followed by nothing.
fn parse_one<T>(
    source: &str,
    parse: impl FnOnce(&mut Cursor) -> Result<T, ParseError>,
) -> Result<T, ParseError> {
    let items = match_brackets(source)?;
    let mut cursor = Cursor::top_level(source, items.as_slice());
    let parsed = parse(&mut cursor)?;
    if !cursor.at_end() {
        return cursor.expected(Expectation::EndOfInput).wrap_err();
    }
    parsed.wrap_ok()
}

/// The first error in `source`, in source order.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub struct ParseError {
    /// The byte range of `source` that has the error. Empty at the end of
    /// the input.
    pub span: Range<usize>,
    pub problem: ParseProblem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseProblem {
    #[error("{0}")]
    Expected(ExpectedFound),
    #[error("This {0} is never closed.")]
    UnclosedBracket(Bracket),
    #[error("This closing {0} closes nothing.")]
    UnmatchedCloser(Bracket),
    #[error("This comma follows no item.")]
    CommaWithoutItem,
    #[error("A number does not start with `0` followed by another digit.")]
    LeadingZero,
    #[error("A number with a fractional part starts with a digit, as in `0.5`.")]
    MissingIntegerPart,
    #[error("A number is not followed directly by a letter, `_` or `.`.")]
    TrailingCharacters,
    #[error("This string has no closing quote on its line.")]
    UnterminatedString,
    #[error("This character is not part of the iso syntax.")]
    UnsupportedCharacter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
#[display("Expected {expected}, found {found}.")]
pub struct ExpectedFound {
    pub expected: Expectation,
    pub found: Found,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Expectation {
    #[strum(to_string = "the keyword `entity`, `struct` or `enum`")]
    DeclarationKeyword,
    #[strum(to_string = "a name")]
    Name,
    #[strum(to_string = "a type, like `Number` or `Array<String>`")]
    Type,
    #[strum(to_string = "a value, like `x`, `1`, `\"a\"`, `Array<Number>[1]` or `Size.Compact`")]
    Value,
    #[strum(to_string = "`:`")]
    Colon,
    #[strum(to_string = "an opening brace")]
    OpenBrace,
    #[strum(to_string = "a payload in parentheses or in braces")]
    Payload,
    #[strum(to_string = "`(`, `{`, `[` or `.` after the type of a value")]
    Constructor,
    #[strum(to_string = "`,` or `>`")]
    TypeArgumentSeparator,
    #[strum(to_string = "a comma, a line break or the closing bracket")]
    ItemSeparator,
    #[strum(to_string = "the closing bracket")]
    EndOfGroup,
    #[strum(to_string = "a line break or the end of the input")]
    EndOfDeclaration,
    #[strum(to_string = "the end of the input")]
    EndOfInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Found {
    #[strum(to_string = "{0}")]
    Token(TokenKind),
    #[strum(to_string = "the end of the input")]
    EndOfInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum TokenKind {
    #[strum(to_string = "a name")]
    Identifier,
    #[strum(to_string = "an integer")]
    Integer,
    #[strum(to_string = "a float")]
    Float,
    #[strum(to_string = "a string")]
    String,
    #[strum(to_string = "a line break")]
    LineBreak,
    #[strum(to_string = "`,`")]
    Comma,
    #[strum(to_string = "`:`")]
    Colon,
    #[strum(to_string = "`.`")]
    Period,
    #[strum(to_string = "`<`")]
    LessThan,
    #[strum(to_string = "`>`")]
    GreaterThan,
    #[strum(to_string = "`{0}`")]
    Open(Bracket),
    #[strum(to_string = "a closing {0}")]
    Close(Bracket),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum Bracket {
    #[strum(to_string = "parenthesis")]
    Parenthesis,
    #[strum(to_string = "brace")]
    Brace,
    #[strum(to_string = "square bracket")]
    Square,
}
