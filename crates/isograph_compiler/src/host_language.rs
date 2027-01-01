use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, VariableName};
use iso_types::IsoType;
use isograph_parser::ParsedIsoLiteral;
use prelude::Postfix;

use crate::{
    ArtifactPath, ClientId, EntityNameAndSelectableName, FileSpan, IsoLiteralStartIndex,
    IsographDb, LiteralSpan, PlanLayers, PluginName, ReaderSelectionItem, SelectableKey,
    UnwrapPosition,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractedIsoLiterals<THostLanguage: HostLanguage> {
    pub literals: Vec<IsoLiteralExtraction<THostLanguage::LiteralContext>>,
    pub syntax_error: Option<Diagnostic<FileSpan>>,
    pub errors: Vec<Diagnostic<FileSpan>>,
}

impl<THostLanguage: HostLanguage> ExtractedIsoLiterals<THostLanguage> {
    pub fn editable_spans(&self) -> Result<Vec<FileSpan>, &Diagnostic<FileSpan>> {
        match self.syntax_error.as_ref() {
            Some(error) => error.wrap_err(),
            None => self
                .literals
                .iter()
                .map(IsoLiteralExtraction::span)
                .collect::<Vec<_>>()
                .wrap_ok(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteral<TLiteralContext> {
    pub iso_literal_text: String,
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

    type Artifact: AsRef<[u8]> + Clone + PartialEq + 'static;

    const MARKDOWN_LANGUAGE: &'static str;

    /// The literals do not overlap and are in source order.
    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    /// The lines end with LF.
    fn new_field(field: EntityNameAndSelectableName, declaration: &str) -> String;

    fn literal_errors(
        literal: &IsoLiteral<Self::LiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<Diagnostic<LiteralSpan>>;

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>;

    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        text: LoadableText,
        of_steps: &BTreeSet<(VariableName, IsoType, PluginName)>,
    ) -> DiagnosticResult<String>;

    /// `field` is the declaration that `item` is in, and `None` in a top-level
    /// `fn`. `layers` are those that an unwrap further out removes from the
    /// value. The layers of the unwrap at `stays` are in the type.
    fn reader_item_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: Option<SelectableKey>,
        item: &ReaderSelectionItem<VariableName>,
        layers: Option<&PlanLayers>,
        stays: Option<UnwrapPosition>,
    ) -> DiagnosticResult<String>;

    fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath>;
}

pub trait CompilationProfile: 'static {
    type HostLanguage: HostLanguage;
}
