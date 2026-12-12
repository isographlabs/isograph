use std::fmt::{self, Debug};
use std::path::Path;

use isograph_parser::ParsedIsoLiteral;
use span::WithSpan;

use crate::{ArtifactPath, SourceDeclarations};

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

/// One choice of host language. A binary names one.
pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithErrors<T, E> {
    pub item: T,
    pub errors: E,
}
