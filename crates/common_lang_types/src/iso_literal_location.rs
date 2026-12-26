use span::Span;

use crate::{PluginName, RelativePathToSourceFile};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClientId(pub u64);

/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

/// A declaration that a plugin provides. The index counts the declarations of
/// the plugin from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProvidedDeclarationId {
    pub client: ClientId,
    pub plugin: PluginName,
    pub index: usize,
}

/// What declares an entity or a field. The declarations of the plugins are
/// before the literals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::From)]
pub enum DeclarationId {
    Provided(ProvidedDeclarationId),
    Literal(LiteralId),
}

impl DeclarationId {
    pub fn client(self) -> ClientId {
        match self {
            DeclarationId::Provided(provided) => provided.client,
            DeclarationId::Literal(literal) => literal.client,
        }
    }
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
