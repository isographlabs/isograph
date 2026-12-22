use std::path::Path;

use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use intern::string_key::Intern;
use iso_types::EntityHead;
use prelude::Postfix;
use thiserror::Error;

use crate::host_language::{
    CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction, IsoLiteralStartIndex,
};
use crate::validation::SelectableKey;
use crate::{ArtifactPath, ClientId, FileMembership, IsographDb};

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("test host")]
pub(crate) struct TestHostError;

pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type Error = TestHostError;
    type LiteralContext = ();

    /// Extracts the text between each `` iso(` `` and the next `` ` ``.
    fn extract_iso_literals_from_text(
        _path: &Path,
        contents: &str,
    ) -> Vec<IsoLiteralExtraction<Self>> {
        const OPEN: &str = "iso(`";
        contents
            .match_indices(OPEN)
            .filter_map(|(open, _)| {
                let start = open + OPEN.len();
                let length = contents[start..].find('`')?;
                IsoLiteralExtraction {
                    iso_literal_text: contents[start..start + length].to_owned(),
                    iso_literal_start_index: IsoLiteralStartIndex(start),
                    context: ().wrap_some(),
                }
                .wrap_some()
            })
            .collect()
    }

    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> DiagnosticResult<Vec<crate::FileSpan>> {
        Self::extract_iso_literals_from_text(path, contents)
            .iter()
            .map(IsoLiteralExtraction::span)
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn should_include_source_file(_relative_path: &Path) -> IncludeFile {
        IncludeFile::Include
    }

    fn literal_errors(
        _extraction: &IsoLiteralExtraction<Self>,
        _parsed: &isograph_parser::ParsedIsoLiteral,
    ) -> Vec<crate::WithFileSpan<Self::Error>> {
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

/// The iso literals of a project about presidents. `HomePage` and `Header`
/// both select `featuredPresident`, each with a selection set of its own.
pub(crate) const DEMO: &str = "
    iso(`entity Query`) iso(`entity President`) iso(`entity Int`)
    iso(`entity Name`)
    iso(`field Query.featuredPresident to President @disposable`)
    iso(`field President.name to Name`)
    iso(`field Name.asString to String`)
    iso(`field String.uppercase to String`)
    iso(`field President.yearsInOffice to String`)
    iso(`field President.number to Int`)
    iso(`field President.predecessor to President @disposable { number }`)
    iso(`field President.othersOnMountRushmore to President @disposable`)
    iso(`field Query.Header @disposable {
        featuredPresident { name { asString { uppercase } }, yearsInOffice }
    }`)
    iso(`field Query.HomePage {
        Header,
        featuredPresident { name, predecessor { name }, othersOnMountRushmore { name } }
    }`)
";

/// The entrypoint of the project of [`DEMO`].
pub(crate) const DEMO_ENTRYPOINT: &str = "iso(`entrypoint Query.HomePage`)";

pub(crate) const CLIENT: ClientId = ClientId(1);

pub(crate) const SOURCE_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Include,
};

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    for (path, contents) in files {
        db.insert_disk_file(
            path.intern().to(),
            SOURCE_FILE,
            contents.dereference().to_owned(),
        );
    }
    db
}

pub(crate) fn key(entity: &str, selectable: &str) -> SelectableKey {
    SelectableKey::bare(
        entity.intern().to::<EntityName>(),
        selectable.intern().to::<SelectableName>(),
    )
}

pub(crate) fn entrypoint(entity: &str, selectable: &str) -> crate::EntrypointKey {
    let record = EntityHead::resolve(entity.intern().to(), || {
        indexmap::set::Slice::new().wrap_some()
    })
    .expect("the fixture supplies the parent")
    .apply(Vec::new())
    .expect("the fixture uses a bare parent");
    crate::EntrypointKey {
        record,
        field: key(entity, selectable),
        type_arguments: Vec::new(),
    }
}
