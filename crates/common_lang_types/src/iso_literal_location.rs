use span::Span;

use crate::RelativePathToSourceFile;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClientId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteralStartIndex(pub usize);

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: FileSpan,
}

impl DefinitionLocation {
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
