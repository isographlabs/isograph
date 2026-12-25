use std::fmt::{self, Debug};
use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, VariableName};
use iso_types::IsoType;
use isograph_parser::ParsedIsoLiteral;
use prelude::Postfix;

use crate::{
    ArtifactPath, ClientId, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralSpan,
    ReaderLoadable, ReaderSelectionItem,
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
pub struct IsoLiteralExtraction<THostLanguage: HostLanguage> {
    pub literal: IsoLiteral<THostLanguage::LiteralContext>,
    pub iso_literal_start_index: IsoLiteralStartIndex,
}

impl<THostLanguage: HostLanguage> Clone for IsoLiteralExtraction<THostLanguage> {
    fn clone(&self) -> Self {
        Self {
            literal: self.literal.clone(),
            iso_literal_start_index: self.iso_literal_start_index,
        }
    }
}

impl<THostLanguage: HostLanguage> PartialEq for IsoLiteralExtraction<THostLanguage> {
    fn eq(&self, other: &Self) -> bool {
        self.literal == other.literal
            && self.iso_literal_start_index == other.iso_literal_start_index
    }
}

impl<THostLanguage: HostLanguage> Eq for IsoLiteralExtraction<THostLanguage> {}

impl<THostLanguage: HostLanguage> Debug for IsoLiteralExtraction<THostLanguage> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IsoLiteralExtraction")
            .field("literal", &self.literal)
            .field("iso_literal_start_index", &self.iso_literal_start_index)
            .finish()
    }
}

impl<THostLanguage: HostLanguage> IsoLiteralExtraction<THostLanguage> {
    pub fn span(&self) -> FileSpan {
        self.literal.span().in_file(self.iso_literal_start_index)
    }
}

/// The literals of a file in source order, and the errors of the text around
/// them, such as a syntax error.
pub type ExtractedIsoLiterals<THostLanguage> = (
    Vec<IsoLiteralExtraction<THostLanguage>>,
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

pub trait HostLanguage: Send + Sync + Sized + 'static {
    type LiteralContext: Clone + PartialEq + Eq + Debug + 'static;

    /// The name of the host language in a Markdown code block.
    const MARKDOWN_LANGUAGE: &'static str;

    fn extract_iso_literals_from_text(path: &Path, contents: &str) -> ExtractedIsoLiterals<Self>;

    /// Non-overlapping literal interiors in source order, safe to replace.
    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> DiagnosticResult<Vec<FileSpan>>;

    fn should_include_source_file(relative_path: &Path) -> IncludeFile;

    fn literal_errors(
        literal: &IsoLiteral<Self::LiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<Diagnostic<LiteralSpan>>;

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

pub trait CompilationProfile: Sized + 'static {
    type HostLanguage: HostLanguage;

    /// The selection that a `fn` constructs on `record`. `selection` is the one
    /// that its author wrote.
    ///
    /// An implementation cannot read what a field selects. That reads the
    /// selection of each `fn` in the field, so a `fn` that leads to itself would
    /// be a cycle of memos. The result uses no other variables than `selection`.
    /// An error has to be one that `project_errors` reports too, because the
    /// error returned here has no location.
    fn wrap(
        _db: &IsographDb<Self>,
        _client: ClientId,
        _record: &IsoType,
        selection: ReaderSelectionItem<VariableName>,
    ) -> DiagnosticResult<ReaderSelectionItem<VariableName>> {
        selection.wrap_ok()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{DiagnosticResult, VariableName};
    use iso_types::IsoType;
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, TestHostLanguage, TestProfile, db_of, file, key};
    use crate::{
        ClientId, CompilationProfile, IsographDb, ReaderSelectionItem, ReaderSelectionSet,
        selectable_reader_selection_set,
    };

    struct EveryFnSelectsNothing;

    impl CompilationProfile for EveryFnSelectsNothing {
        type HostLanguage = TestHostLanguage;

        fn wrap(
            _db: &IsographDb<Self>,
            _client: ClientId,
            _record: &IsoType,
            _selection: ReaderSelectionItem<VariableName>,
        ) -> DiagnosticResult<ReaderSelectionItem<VariableName>> {
            ReaderSelectionItem::SelectionSet(ReaderSelectionSet(BTreeMap::new())).wrap_ok()
        }
    }

    fn page<TProfile: CompilationProfile>(page: &str) -> ReaderSelectionSet<VariableName> {
        let literals = file(&["field Root.a", page]);
        let db = db_of::<TProfile>(&[("src/page.ts", literals.as_str())]);
        selectable_reader_selection_set(db.reference(), CLIENT, key("Root", "page"))
            .clone()
            .expect("the literals have no errors")
            .expect("the field has a selection set")
    }

    #[test]
    fn a_profile_changes_the_selection_of_a_fn() {
        assert_eq!(
            page::<EveryFnSelectsNothing>("field Root.page { load: fn() => a }"),
            page::<TestProfile>("field Root.page { load: fn() => {} }"),
        );
    }
}
