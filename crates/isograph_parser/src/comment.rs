/// `// text` to the end of the line, or `/* text */`. Block comments do not
/// nest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comment {
    Closed,
    /// A `/*` without a `*/` after it.
    Unclosed,
}

pub const UNCLOSED_COMMENT: &str = "Unclosed '/*'";

/// The space between two items that are not parts of one declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    SameLine,
    NextLine,
    BlankLine,
}

impl Spacing {
    /// `rest` is the text from the end of the first item.
    pub fn before(rest: &str) -> Self {
        let next = rest.trim_start_matches([' ', '\t', '\u{c}', '\u{feff}', '\r', '\n']);
        let space = rest[..rest.len() - next.len()].replace("\r\n", "\n");
        match space.matches(['\r', '\n']).count() {
            0 => Self::SameLine,
            1 => Self::NextLine,
            _ => Self::BlankLine,
        }
    }
}
