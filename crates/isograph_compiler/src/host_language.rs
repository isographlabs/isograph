use std::fmt::{self, Debug};
use std::path::Path;

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};

use isograph_parser::{ArgumentList, ParsedIsoLiteral, VariableDeclarationList};
use span::{Span, WithSpan};

use crate::{
    ArtifactPath, ClientId, Entity, IsographDb, Selectable, SelectableKey, SourceDeclarations,
};

/// Byte offset of the iso literal text in its file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteralStartIndex(pub usize);

pub struct IsoLiteralExtraction<THostLanguage: HostLanguage> {
    pub iso_literal_text: String,
    pub iso_literal_start_index: IsoLiteralStartIndex,
    pub context: THostLanguage::LiteralContext,
}

impl<THostLanguage: HostLanguage> Clone for IsoLiteralExtraction<THostLanguage> {
    fn clone(&self) -> Self {
        Self {
            iso_literal_text: self.iso_literal_text.clone(),
            iso_literal_start_index: self.iso_literal_start_index,
            context: self.context.clone(),
        }
    }
}

impl<THostLanguage: HostLanguage> PartialEq for IsoLiteralExtraction<THostLanguage> {
    fn eq(&self, other: &Self) -> bool {
        self.iso_literal_text == other.iso_literal_text
            && self.iso_literal_start_index == other.iso_literal_start_index
            && self.context == other.context
    }
}

impl<THostLanguage: HostLanguage> Eq for IsoLiteralExtraction<THostLanguage> {}

impl<THostLanguage: HostLanguage> Debug for IsoLiteralExtraction<THostLanguage> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IsoLiteralExtraction")
            .field("iso_literal_text", &self.iso_literal_text)
            .field("iso_literal_start_index", &self.iso_literal_start_index)
            .field("context", &self.context)
            .finish()
    }
}

impl<THostLanguage: HostLanguage> IsoLiteralExtraction<THostLanguage> {
    pub fn span(&self) -> span::Span {
        span::Span::from_usize(
            self.iso_literal_start_index.0,
            self.iso_literal_start_index.0 + self.iso_literal_text.len(),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncludeFile {
    Include,
    Skip,
}

pub trait HostLanguage: Send + Sync + Sized + 'static {
    type Error: std::fmt::Display + std::error::Error + Clone + PartialEq + Eq + 'static;
    type LiteralContext: Clone + PartialEq + Eq + Debug + 'static;
    /// An artifact this host language cannot print.
    type GenerationError: std::fmt::Display + std::error::Error + 'static;

    fn extract_iso_literals_from_text(contents: &str) -> Vec<IsoLiteralExtraction<Self>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    /// The errors the host language reports for one literal, in file-absolute spans.
    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithSpan<Self::Error>>;

    /// The path and text of every artifact of `declarations`. `artifact_folder` is the folder
    /// the artifacts are written to, relative to the directory source file paths are relative
    /// to.
    fn generate_artifacts(
        artifact_folder: &Path,
        declarations: &SourceDeclarations<Self::LiteralContext>,
    ) -> Result<Vec<(ArtifactPath, String)>, Self::GenerationError>;
}

/// One choice of host language and network protocol. A binary names one.
pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
    type NetworkProtocol: NetworkProtocol;
}

/// A provider of entities and selectables from the project's schema files. The name is legacy:
/// the core sends no request.
pub trait NetworkProtocol: Sized + 'static {
    /// An error of a selection's argument values.
    type ArgumentError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;
    /// An error the protocol reports for a schema file.
    type SchemaFileError: Clone + Debug + PartialEq + Eq + std::fmt::Display + 'static;

    fn should_include_schema_file(relative_path: &Path) -> IncludeFile;

    /// The errors of the schema file `path` as `client` reads it, in file-absolute spans;
    /// `None` when the file has no text.
    fn schema_file_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Option<Vec<WithSpan<Self::SchemaFileError>>>;

    /// The errors of `arguments`, passed by a selection of `selectable` whose name is at
    /// `selection_name`, inside a `field` declaration whose variables are `variables`. Empty
    /// when the protocol does not define `selectable`. Spans are relative to the selection's
    /// literal.
    fn selection_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        selectable: SelectableKey,
        selection_name: Span,
        arguments: Option<&WithSpan<ArgumentList>>,
        variables: Option<&WithSpan<VariableDeclarationList>>,
    ) -> Vec<WithSpan<Self::ArgumentError>>;

    /// The errors of the values of `arguments`, passed by a selection of a `field` declaration
    /// whose variables are `field_variables`, inside a `field` declaration whose variables are
    /// `variables`. Spans are relative to the selection's literal.
    fn field_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field_variables: Option<&WithSpan<VariableDeclarationList>>,
        arguments: Option<&WithSpan<ArgumentList>>,
        variables: Option<&WithSpan<VariableDeclarationList>>,
    ) -> Vec<WithSpan<Self::ArgumentError>>;

    /// Every definition the protocol has of the entity named `name`.
    fn entities<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> Vec<Entity>;

    /// Every definition the protocol has of the selectable named `selectable` on `entity`.
    fn selectables_named<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
        selectable: SelectableName,
    ) -> Vec<Selectable>;

    /// Every selectable the protocol defines on `entity`. A name may repeat;
    /// `selectables_for_entity` keeps names defined exactly once.
    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Vec<Selectable>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithErrors<T, E> {
    pub item: T,
    pub errors: E,
}
