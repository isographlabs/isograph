use crate::IsographLangTokenKind;

#[derive(Copy, Clone, Debug, Eq, PartialEq, derive_more::Display)]
pub enum NonBracketTokenKind {
    #[display("unsupported character")]
    Error,
    #[display("unterminated string")]
    ErrorUnterminatedString,
    #[display("unsupported character in string")]
    ErrorUnsupportedStringCharacter,
    #[display("at symbol ('@')")]
    At,
    #[display("colon (':')")]
    Colon,
    #[display("arrow ('=>')")]
    Arrow,
    #[display("identifier (e.g. 'x' or 'Foo')")]
    Identifier,
    #[display("number (e.g. '42' or '3.14')")]
    NumberLiteral,
    #[display("line break")]
    LineBreak,
    #[display("unsupported number (int or float) literal")]
    ErrorNumberLiteralLeadingZero,
    #[display("unsupported number (int or float) literal")]
    ErrorNumberLiteralTrailingInvalid,
    #[display("unsupported number (int or float) literal")]
    ErrorFloatLiteralMissingZero,
    #[display("period ('.')")]
    Period,
    #[display("comma (',')")]
    Comma,
    #[display("star ('*')")]
    Star,
    #[display("string literal (e.g. '\"...\"')")]
    StringLiteral,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
    Angle,
}

impl BracketKind {
    pub fn opening(self) -> &'static str {
        match self {
            BracketKind::Parenthesis => "'('",
            BracketKind::Brace => "'{'",
            BracketKind::Bracket => "'['",
            BracketKind::Angle => "'<'",
        }
    }

    pub fn closing(self) -> &'static str {
        match self {
            BracketKind::Parenthesis => "')'",
            BracketKind::Brace => "'}'",
            BracketKind::Bracket => "']'",
            BracketKind::Angle => "'>'",
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum BracketToken {
    Open(BracketKind),
    Close(BracketKind),
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub(crate) enum SplitToken {
    Bracket(BracketToken),
    NonBracket(NonBracketTokenKind),
}

impl From<IsographLangTokenKind> for SplitToken {
    fn from(kind: IsographLangTokenKind) -> Self {
        match kind {
            IsographLangTokenKind::OpenParenthesis => {
                SplitToken::Bracket(BracketToken::Open(BracketKind::Parenthesis))
            }
            IsographLangTokenKind::CloseParenthesis => {
                SplitToken::Bracket(BracketToken::Close(BracketKind::Parenthesis))
            }
            IsographLangTokenKind::OpenBrace => {
                SplitToken::Bracket(BracketToken::Open(BracketKind::Brace))
            }
            IsographLangTokenKind::CloseBrace => {
                SplitToken::Bracket(BracketToken::Close(BracketKind::Brace))
            }
            IsographLangTokenKind::OpenBracket => {
                SplitToken::Bracket(BracketToken::Open(BracketKind::Bracket))
            }
            IsographLangTokenKind::CloseBracket => {
                SplitToken::Bracket(BracketToken::Close(BracketKind::Bracket))
            }
            IsographLangTokenKind::LessThan => {
                SplitToken::Bracket(BracketToken::Open(BracketKind::Angle))
            }
            IsographLangTokenKind::GreaterThan => {
                SplitToken::Bracket(BracketToken::Close(BracketKind::Angle))
            }
            IsographLangTokenKind::Error => SplitToken::NonBracket(NonBracketTokenKind::Error),
            IsographLangTokenKind::ErrorUnterminatedString => {
                SplitToken::NonBracket(NonBracketTokenKind::ErrorUnterminatedString)
            }
            IsographLangTokenKind::ErrorUnsupportedStringCharacter => {
                SplitToken::NonBracket(NonBracketTokenKind::ErrorUnsupportedStringCharacter)
            }
            IsographLangTokenKind::At => SplitToken::NonBracket(NonBracketTokenKind::At),
            IsographLangTokenKind::Colon => SplitToken::NonBracket(NonBracketTokenKind::Colon),
            IsographLangTokenKind::Arrow => SplitToken::NonBracket(NonBracketTokenKind::Arrow),
            IsographLangTokenKind::Identifier => {
                SplitToken::NonBracket(NonBracketTokenKind::Identifier)
            }
            IsographLangTokenKind::NumberLiteral => {
                SplitToken::NonBracket(NonBracketTokenKind::NumberLiteral)
            }
            IsographLangTokenKind::LineBreak => {
                SplitToken::NonBracket(NonBracketTokenKind::LineBreak)
            }
            IsographLangTokenKind::ErrorNumberLiteralLeadingZero => {
                SplitToken::NonBracket(NonBracketTokenKind::ErrorNumberLiteralLeadingZero)
            }
            IsographLangTokenKind::ErrorNumberLiteralTrailingInvalid => {
                SplitToken::NonBracket(NonBracketTokenKind::ErrorNumberLiteralTrailingInvalid)
            }
            IsographLangTokenKind::ErrorFloatLiteralMissingZero => {
                SplitToken::NonBracket(NonBracketTokenKind::ErrorFloatLiteralMissingZero)
            }
            IsographLangTokenKind::Period => SplitToken::NonBracket(NonBracketTokenKind::Period),
            IsographLangTokenKind::Comma => SplitToken::NonBracket(NonBracketTokenKind::Comma),
            IsographLangTokenKind::Star => SplitToken::NonBracket(NonBracketTokenKind::Star),
            IsographLangTokenKind::StringLiteral => {
                SplitToken::NonBracket(NonBracketTokenKind::StringLiteral)
            }
        }
    }
}
