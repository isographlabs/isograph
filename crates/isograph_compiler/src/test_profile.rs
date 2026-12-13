use std::path::Path;

use common_lang_types::DiagnosticResult;
use prelude::Postfix;
use thiserror::Error;

use crate::host_language::{
    CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction, IsoLiteralStartIndex,
};
use crate::{ArtifactPath, ClientId, IsographDb};

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("test host")]
pub(crate) struct TestHostError;

pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type Error = TestHostError;
    type LiteralContext = ();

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

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>> {
        Vec::new().wrap_ok()
    }
}

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TestHostLanguage;
}

/// The iso literals of `demos/construction/src/HomePage.tsx`.
pub(crate) const DEMO: &str = "
    iso(`entity Query`) iso(`entity User`) iso(`entity String`) iso(`entity Name`)
    iso(`field Query.user to User @disposable`)
    iso(`field User.name to Name`)
    iso(`field Name.asString to String`)
    iso(`field String.uppercase to String`)
    iso(`field User.email to String`)
    iso(`field User.bestFriendId to String`)
    iso(`field User.bestFriend to User @disposable { bestFriendId }`)
    iso(`field User.friends to User @disposable`)
    iso(`field Query.Header @disposable { user { email, name { asString { uppercase } } } }`)
    iso(`field Query.HomePage { Header, user { name, bestFriend { name }, friends { name } } }`)
";

/// The iso literal of `demos/construction/src/App.tsx`.
pub(crate) const DEMO_ENTRYPOINT: &str = "iso(`entrypoint Query.HomePage`)";
