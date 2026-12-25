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
