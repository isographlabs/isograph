use std::borrow::Cow;
use std::sync::LazyLock;

use prelude::Postfix;
use regex::Regex;

static SPACES_AND_COMMENTS_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:\s+|//[^\r\n]*|/\*(?s:.*?)\*/)*")
        .expect("SPACES_AND_COMMENTS_REGEX is a valid regex")
});

static FN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^fn\b").expect("FN_REGEX is a valid regex"));

static FIELD_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^field(?:\s*<[A-Za-z0-9_,\s]+>\s*|\s+)",
        r"[A-Za-z_][A-Za-z0-9_]*\s*(?:<[A-Za-z0-9_,<>\s]+>)?\s*\.\s*[A-Za-z_]",
    ))
    .expect("FIELD_REGEX is a valid regex")
});

static ENTITY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(entity|struct|enum)\s+\S").expect("ENTITY_REGEX is a valid regex")
});

/// The first word of a literal, after any comments.
pub enum Keyword {
    Entity,
    Struct,
    Enum,
    Field,
    Fn,
}

impl Keyword {
    /// Returns `None` if the text does not start like a declaration. The parser
    /// of iso literals explains the mistake in such a text.
    pub fn of(text: &str) -> Option<Self> {
        let text = if text.contains('\u{feff}') {
            Cow::Owned(text.replace('\u{feff}', " "))
        } else {
            Cow::Borrowed(text)
        };
        let text = SPACES_AND_COMMENTS_REGEX.replace(text.reference(), "");
        let text = text.trim_end();
        if let Some(captures) = ENTITY_REGEX.captures(text) {
            return match &captures[1] {
                "entity" => Self::Entity.wrap_some(),
                "struct" => Self::Struct.wrap_some(),
                "enum" => Self::Enum.wrap_some(),
                _ => unreachable!("ENTITY_REGEX captures one of these words"),
            };
        }
        if FN_REGEX.is_match(text) {
            Self::Fn.wrap_some()
        } else if FIELD_REGEX.is_match(text) {
            Self::Field.wrap_some()
        } else {
            None
        }
    }
}
