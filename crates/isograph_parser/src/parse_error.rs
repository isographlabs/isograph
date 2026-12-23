use std::fmt;

use prelude::Postfix;
use span::{Span, WithSpan};
use thiserror::Error;

use crate::{
    BracketError, BracketKind, ChunkContentItem, CommaWithoutItem, NonBracketTokenKind, OpenBracket,
};

pub fn parse_error_in(span: Span, parse_errors: &[WithSpan<ParseError>]) -> Option<()> {
    let range = span.start..span.end;
    parse_errors
        .iter()
        .any(|error| range.contains(error.location.start.reference()))
        .to_option()
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Error)]
pub enum AstError {
    #[error("{0}")]
    Expected(ExpectedFound),
    #[error("Expected a declaration. An isograph literal cannot be empty.")]
    EmptyLiteral,
    #[error("This escape sequence does not encode a Unicode scalar value.")]
    InvalidUnicodeEscape,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ParseError {
    #[error("{0}")]
    Ast(#[from] AstError),
    #[error("{0}")]
    Bracket(#[from] BracketError),
    #[error("{0}")]
    Comma(#[from] CommaWithoutItem),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("Expected {}, found {found}.", with_optional(*optional, *expected))]
pub struct ExpectedFound {
    /// A part that the grammar also accepts at `found`.
    pub optional: Option<Expectation>,
    pub expected: Expectation,
    pub found: Found,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Expectation {
    Token(NonBracketTokenKind),
    Keyword(&'static str),
    OneOf(&'static [Expectation]),
    EndOfDeclaration,
    Selection,
    SelectionSet,
    Description,
    MatchArms,
    Separator(BracketKind),
    Value,
    Constructor,
    ObjectEntry,
    VariableDeclaration,
    TypeAnnotation,
    TypeParameter,
    StructPayload,
    RecordKeyDeclaration,
    EnumVariants,
    VariantDeclaration,
    Variant,
}

impl fmt::Display for Expectation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Expectation::Token(kind) => write!(f, "{kind}"),
            Expectation::Keyword(word) => write!(f, "the keyword `{word}`"),
            Expectation::OneOf(items) => write_one_of(f, items),
            Expectation::EndOfDeclaration => write!(f, "the end of the declaration"),
            Expectation::Selection => write!(f, "a selection"),
            Expectation::MatchArms => write!(
                f,
                "match arms, like '{{ Some => {{ name }}, None => {{}} }}'"
            ),
            Expectation::SelectionSet => write!(f, "a selection set, like '{{ name }}' or '{{}}'"),
            Expectation::Separator(kind) => {
                write!(f, "a comma, a line break, or {}", kind.closing())
            }
            Expectation::Description => write!(f, "a quoted description"),
            Expectation::Constructor => write!(f, "'(', '{{' or '.' after the type of a value"),
            Expectation::ObjectEntry => write!(f, "an object entry, like 'id: 4'"),
            Expectation::Value => write!(f, "a value"),
            Expectation::VariableDeclaration => {
                write!(f, "a variable declaration, like 'id: ID'")
            }
            Expectation::TypeAnnotation => write!(f, "a type, like 'Number' or 'Option<Cursor>'"),
            Expectation::TypeParameter => write!(f, "a type parameter, like 'T'"),
            Expectation::StructPayload => {
                write!(
                    f,
                    "a payload, like '(String)' directly after the name or '{{ name: String }}'"
                )
            }
            Expectation::RecordKeyDeclaration => write!(f, "a record key, like 'name: String'"),
            Expectation::EnumVariants => {
                write!(f, "the variants of the enum, like '{{ Compact, Full }}'")
            }
            Expectation::Variant => write!(f, "a variant, like 'Compact'"),
            Expectation::VariantDeclaration => {
                write!(f, "a variant, like 'Compact' or 'Between(Range)'")
            }
        }
    }
}

fn with_optional(optional: Option<Expectation>, expected: Expectation) -> impl fmt::Display {
    fmt::from_fn(move |f| match (optional, expected) {
        (None, expected) => write!(f, "{expected}"),
        // The text of a separator is a list already.
        (Some(optional), Expectation::Separator(_)) => write!(f, "{optional}, {expected}"),
        (Some(optional), expected) => write!(f, "{optional} or {expected}"),
    })
}

fn write_one_of(f: &mut fmt::Formatter<'_>, items: &[Expectation]) -> fmt::Result {
    match items {
        [] => write!(f, "one of"),
        [item] => write!(f, "{item}"),
        [first, second] => write!(f, "{first} or {second}"),
        [start @ .., last] => {
            for (i, item) in start.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{item}")?;
            }
            write!(f, ", or {last}")
        }
    }
}

pub(crate) const DECLARATION_KEYWORD: Expectation = Expectation::OneOf(&[
    Expectation::Keyword("entity"),
    Expectation::Keyword("struct"),
    Expectation::Keyword("enum"),
    Expectation::Keyword("loadable"),
    Expectation::Keyword("field"),
]);

#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum Found {
    #[strum(to_string = "{0}")]
    Token(NonBracketTokenKind),
    #[strum(to_string = "a group opened by {0}")]
    Group(OpenBracket),
    #[strum(to_string = "nothing more")]
    EndOfChunk,
}

impl AstError {
    pub fn expected(expected: Expectation, found: Found) -> Self {
        AstError::Expected(ExpectedFound {
            optional: None,
            expected,
            found,
        })
    }
}

impl From<&ChunkContentItem> for Found {
    fn from(item: &ChunkContentItem) -> Self {
        match item {
            ChunkContentItem::NonBracket(token) => Found::Token(token.0),
            ChunkContentItem::UnclosedAngle(_) => Found::Group(OpenBracket(BracketKind::Angle)),
            ChunkContentItem::Group(group) => Found::Group(group.opening.item),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AstError, DECLARATION_KEYWORD, Expectation, ExpectedFound, Found};
    use crate::{BracketKind, NonBracketTokenKind, OpenBracket};

    #[test]
    fn expectation_token_forwards_the_token_kind() {
        assert_eq!(
            Expectation::Token(NonBracketTokenKind::Identifier).to_string(),
            "identifier (e.g. 'x' or 'Foo')",
        );
    }

    #[test]
    fn expectation_unit_variants_use_their_messages() {
        assert_eq!(
            DECLARATION_KEYWORD.to_string(),
            "the keyword `entity`, the keyword `struct`, the keyword `enum`, the keyword `loadable`, or the keyword `field`",
        );
        assert_eq!(Expectation::Keyword("to").to_string(), "the keyword `to`",);
        assert_eq!(
            Expectation::EndOfDeclaration.to_string(),
            "the end of the declaration",
        );
        assert_eq!(
            Expectation::Separator(BracketKind::Parenthesis).to_string(),
            "a comma, a line break, or ')'",
        );
        assert_eq!(
            Expectation::OneOf(&[Expectation::Keyword("to"), Expectation::Selection]).to_string(),
            "the keyword `to` or a selection",
        );
        assert_eq!(Expectation::OneOf(&[]).to_string(), "one of");
        assert_eq!(
            Expectation::OneOf(&[Expectation::Selection]).to_string(),
            "a selection",
        );
        assert_eq!(Expectation::Selection.to_string(), "a selection");
        assert_eq!(Expectation::Value.to_string(), "a value");
        assert_eq!(
            Expectation::VariableDeclaration.to_string(),
            "a variable declaration, like 'id: ID'",
        );
        assert_eq!(
            Expectation::TypeAnnotation.to_string(),
            "a type, like 'Number' or 'Option<Cursor>'",
        );
        assert_eq!(
            Expectation::StructPayload.to_string(),
            "a payload, like '(String)' directly after the name or '{ name: String }'",
        );
        assert_eq!(
            Expectation::RecordKeyDeclaration.to_string(),
            "a record key, like 'name: String'",
        );
        assert_eq!(
            Expectation::EnumVariants.to_string(),
            "the variants of the enum, like '{ Compact, Full }'",
        );
        assert_eq!(
            Expectation::VariantDeclaration.to_string(),
            "a variant, like 'Compact' or 'Between(Range)'",
        );
        assert_eq!(
            Expectation::Separator(BracketKind::Brace).to_string(),
            "a comma, a line break, or '}'",
        );
        assert_eq!(
            Expectation::Separator(BracketKind::Bracket).to_string(),
            "a comma, a line break, or ']'",
        );
    }

    #[test]
    fn ast_error_unit_variants_use_their_messages() {
        assert_eq!(
            AstError::EmptyLiteral.to_string(),
            "Expected a declaration. An isograph literal cannot be empty.",
        );
    }

    #[test]
    fn found_token_forwards_the_token_kind() {
        assert_eq!(
            Found::Token(NonBracketTokenKind::Colon).to_string(),
            "colon (':')",
        );
    }

    #[test]
    fn found_group_includes_the_bracket() {
        assert_eq!(
            Found::Group(OpenBracket(BracketKind::Brace)).to_string(),
            "a group opened by '{'",
        );
    }

    #[test]
    fn found_end_of_chunk() {
        assert_eq!(Found::EndOfChunk.to_string(), "nothing more");
    }

    #[test]
    fn expected_found_joins_both_sides() {
        assert_eq!(
            ExpectedFound {
                optional: None,
                expected: Expectation::EndOfDeclaration,
                found: Found::EndOfChunk,
            }
            .to_string(),
            "Expected the end of the declaration, found nothing more.",
        );
    }

    #[test]
    fn ast_error_expected_uses_expected_found() {
        assert_eq!(
            AstError::expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::EndOfChunk,
            )
            .to_string(),
            "Expected a comma, a line break, or ')', found nothing more.",
        );
    }
}
