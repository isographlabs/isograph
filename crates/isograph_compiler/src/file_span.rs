use prelude::Postfix;
use span::{Span, WithGenericLocation};

use crate::IsoLiteralStartIndex;

/// Byte offsets from the start of an iso literal's text.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LiteralSpan(pub Span);

/// Byte offsets from the start of a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileSpan(pub Span);

pub type WithLiteralSpan<T> = WithGenericLocation<T, LiteralSpan>;

pub type WithFileSpan<T> = WithGenericLocation<T, FileSpan>;

/// A byte offset from the start of an iso literal's text.
pub struct LiteralOffset(pub u32);

/// A byte offset from the start of a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileOffset(pub u32);

impl LiteralSpan {
    pub fn in_file(self, start: IsoLiteralStartIndex) -> FileSpan {
        let range = self.0.as_usize_range();
        FileSpan(Span::from_usize(start.0 + range.start, start.0 + range.end))
    }
}

impl FileOffset {
    /// Returns `None` when the offset is before `start`.
    pub fn in_literal(self, start: IsoLiteralStartIndex) -> Option<LiteralOffset> {
        u32::try_from(start.0)
            .ok()
            .and_then(|start| self.0.checked_sub(start))
            .map(LiteralOffset)
    }
}

impl LiteralOffset {
    /// Returns the span of the char of `literal_text` that starts at this
    /// offset.
    pub fn char_after(self, literal_text: &str) -> Option<LiteralSpan> {
        let start = self.0 as usize;
        let character = literal_text.get(start..)?.chars().next()?;
        LiteralSpan(Span::from_usize(start, start + character.len_utf8())).wrap_some()
    }

    /// Returns the span of the char of `literal_text` that ends at this offset.
    /// Returns `None` when this offset is past the end of `literal_text` or
    /// inside a char, and `Some(None)` when it is the start of `literal_text`.
    pub fn char_before(self, literal_text: &str) -> Option<Option<LiteralSpan>> {
        let end = self.0 as usize;
        literal_text
            .get(..end)?
            .chars()
            .next_back()
            .map(|character| LiteralSpan(Span::from_usize(end - character.len_utf8(), end)))
            .wrap_some()
    }
}
