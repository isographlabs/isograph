use serde::Deserialize;

/// The arguments of `@source`, which says where a declaration comes from.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SourceDirective<'a> {
    /// Relative to the config directory.
    pub file: &'a str,
    pub range: Option<SourceRange>,
}

/// `end` is the position after the last character.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SourceRange {
    pub start: SourcePosition,
    pub end: SourcePosition,
}

/// Both numbers count from 1. A column counts UTF-16 code units.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct SourcePosition {
    pub line: f64,
    pub column: f64,
}
