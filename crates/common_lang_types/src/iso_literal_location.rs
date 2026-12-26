use prelude::Postfix;
use span::Span;

use crate::RelativePathToSourceFile;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClientId(pub u64);

/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

/// The byte offset of the iso literal's text in its file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteralStartIndex(pub usize);

/// Byte offsets from the start of an iso literal's text.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LiteralSpan(pub Span);

/// Byte offsets from the start of a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileSpan(pub Span);

impl LiteralSpan {
    pub fn in_file(self, start: IsoLiteralStartIndex) -> FileSpan {
        let range = self.0.as_usize_range();
        FileSpan(Span::from_usize(start.0 + range.start, start.0 + range.end))
    }
}

/// A byte offset from the start of an iso literal's text.
pub struct LiteralOffset(pub u32);

/// A byte offset from the start of a file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FileOffset(pub u32);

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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: FileSpan,
}

impl DefinitionLocation {
    /// The location of the name of a definition in an iso literal.
    pub fn of_name(
        path: RelativePathToSourceFile,
        literal_start: IsoLiteralStartIndex,
        name: Span,
    ) -> Self {
        DefinitionLocation {
            path,
            span: LiteralSpan(name).in_file(literal_start),
        }
    }
}
