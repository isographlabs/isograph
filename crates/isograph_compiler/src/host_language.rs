use std::fmt::{self, Debug};
use std::path::Path;

use common_lang_types::{DiagnosticResult, LoadableText, VariableName};
use isograph_parser::ParsedIsoLiteral;

use crate::{
    ArtifactPath, ClientId, FileSpan, IsographDb, LiteralSpan, ReaderLoadable, WithFileSpan,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsoSourceKind {
    Standalone,
    Embedded,
}

impl IsoSourceKind {
    pub fn of_path(path: &Path) -> Self {
        match path.extension().and_then(std::ffi::OsStr::to_str) {
            Some("iso") => Self::Standalone,
            _ => Self::Embedded,
        }
    }
}

/// The byte offset of the iso literal's text in its file.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteralStartIndex(pub usize);

pub struct IsoLiteralExtraction<THostLanguage: HostLanguage> {
    pub iso_literal_text: String,
    pub iso_literal_start_index: IsoLiteralStartIndex,
    /// Only a declaration embedded in a host file has a host context.
    pub context: Option<THostLanguage::LiteralContext>,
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
    pub fn span(&self) -> FileSpan {
        LiteralSpan(span::Span::from_usize(0, self.iso_literal_text.len()))
            .in_file(self.iso_literal_start_index)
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

    /// The name of the host language in a Markdown code block.
    const MARKDOWN_LANGUAGE: &'static str;

    fn extract_iso_literals_from_text(
        path: &Path,
        contents: &str,
    ) -> Vec<IsoLiteralExtraction<Self>>;

    /// Non-overlapping literal interiors in source order, safe to replace.
    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> DiagnosticResult<Vec<FileSpan>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    fn selection_name_error(_name: &str) -> Option<Self::Error> {
        None
    }

    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithFileSpan<Self::Error>>;

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>;

    /// The type of the function in the syntax of the host language.
    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        loadable: &ReaderLoadable<VariableName>,
    ) -> DiagnosticResult<String>;

    /// The generated file of a top-level literal.
    fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath>;
}

pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
