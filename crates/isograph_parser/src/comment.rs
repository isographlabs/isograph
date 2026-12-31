#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comment {
    Closed,
    Unclosed,
}

pub const UNCLOSED_COMMENT: &str = "Unclosed '/*'";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    SameLine,
    NextLine,
    BlankLine,
}

impl Spacing {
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
