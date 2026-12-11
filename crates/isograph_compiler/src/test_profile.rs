use std::path::Path;

use prelude::Postfix;
use thiserror::Error;

use crate::ArtifactPath;
use crate::host_language::{
    CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction, IsoLiteralStartIndex,
};

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("test host")]
pub(crate) struct TestHostError;

pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type Error = TestHostError;
    type LiteralContext = ();
    type GenerationError = TestHostError;

    /// The text between `` iso(` `` and the next `` ` ``, for each `` iso(` ``.
    fn extract_iso_literals_from_text(contents: &str) -> Vec<IsoLiteralExtraction<Self>> {
        const OPEN: &str = "iso(`";
        contents
            .match_indices(OPEN)
            .filter_map(|(open, _)| {
                let start = open + OPEN.len();
                let length = contents[start..].find('`')?;
                IsoLiteralExtraction {
                    iso_literal_text: contents[start..start + length].to_owned(),
                    iso_literal_start_index: IsoLiteralStartIndex(start),
                    context: (),
                }
                .wrap_some()
            })
            .collect()
    }

    fn should_include_source_file(_relative_path: &Path) -> IncludeFile {
        IncludeFile::Include
    }

    fn literal_errors(
        _extraction: &IsoLiteralExtraction<Self>,
        _parsed: &isograph_parser::ParsedIsoLiteral,
    ) -> Vec<span::WithSpan<Self::Error>> {
        Vec::new()
    }

    fn generate_artifacts(
        _artifact_folder: &Path,
        _declarations: &crate::SourceDeclarations<()>,
    ) -> Result<Vec<(ArtifactPath, String)>, TestHostError> {
        Vec::new().wrap_ok()
    }
}

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TestHostLanguage;
}
