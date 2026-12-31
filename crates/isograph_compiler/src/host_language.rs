use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, VariableName};
use iso_types::IsoType;
use isograph_parser::ParsedIsoLiteral;

use crate::{
    ArtifactPath, ClientId, EntityNameAndSelectableName, FileSpan, IsoLiteralStartIndex,
    IsographDb, LiteralSpan, PluginName,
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

/// An iso literal with its position in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteralExtraction<TLiteralContext> {
    pub literal: IsoLiteral<TLiteralContext>,
    pub iso_literal_start_index: IsoLiteralStartIndex,
}

impl<TLiteralContext> IsoLiteralExtraction<TLiteralContext> {
    pub fn span(&self) -> FileSpan {
        self.literal.span().in_file(self.iso_literal_start_index)
    }
}

/// The literals of a file in source order, and the errors of the text around
/// them, such as a syntax error.
pub type ExtractedIsoLiterals<THostLanguage> = (
    Vec<IsoLiteralExtraction<<THostLanguage as HostLanguage>::LiteralContext>>,
    Vec<Diagnostic<FileSpan>>,
);

/// An iso literal, without its position in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteral<TLiteralContext> {
    pub iso_literal_text: String,
    /// Only a declaration embedded in a host file has a host context.
    pub context: Option<TLiteralContext>,
}

impl<TLiteralContext> IsoLiteral<TLiteralContext> {
    pub fn span(&self) -> LiteralSpan {
        LiteralSpan(span::Span::from_usize(0, self.iso_literal_text.len()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncludeFile {
    Include,
    Skip,
}

pub trait HostLanguage: Clone + Debug + Eq + Send + Sync + Sized + 'static {
    type LiteralContext: Clone + PartialEq + Eq + Debug + 'static;

    /// The content of a generated file of a plugin. The bytes are for the hash
    /// in its name.
    type Artifact: AsRef<[u8]> + PartialEq + 'static;

    /// The name of the host language in a Markdown code block.
    const MARKDOWN_LANGUAGE: &'static str;

    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self>;

    /// Non-overlapping literal interiors in source order, safe to replace.
    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> Result<Vec<FileSpan>, Diagnostic<FileSpan>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    /// The statement that declares and exports a new field. `declaration` is
    /// the text of its literal. The lines end with LF.
    fn new_field(field: EntityNameAndSelectableName, declaration: &str) -> String;

    fn literal_errors(
        literal: &IsoLiteral<Self::LiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<Diagnostic<LiteralSpan>>;

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>;

    /// The type of the function of a top-level `fn` in the syntax of the host
    /// language. `of_steps` are its `globals_of_steps`.
    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        text: LoadableText,
        of_steps: &BTreeSet<(VariableName, IsoType, PluginName)>,
    ) -> DiagnosticResult<String>;

    /// The generated file of a top-level literal.
    fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath>;
}

pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
