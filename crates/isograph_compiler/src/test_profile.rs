use std::path::Path;

use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use intern::string_key::Intern;
use prelude::Postfix;
use thiserror::Error;

use crate::host_language::{
    CompilationProfile, HostLanguage, IncludeFile, IsoLiteralExtraction, IsoLiteralStartIndex,
};
use crate::validation::{FieldOwner, ParentPattern, SelectableKey};
use crate::{ArtifactPath, ClientId, EntrypointKey, FileMembership, IsographDb, iso_declarations};

#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("test host")]
pub(crate) struct TestHostError;

pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type Error = TestHostError;
    type LiteralContext = ();

    /// Extracts the text between each `` iso(` `` and the next `` ` ``.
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

/// The key of the field `selectable` on the entity `entity` applied to
/// distinct type parameters, or on `entity` alone.
pub(crate) fn key(entity: &str, selectable: &str) -> SelectableKey {
    SelectableKey {
        entity: FieldOwner::Entity(entity.intern().to::<EntityName>()),
        selectable: selectable.intern().to::<SelectableName>(),
        parent: ParentPattern::General,
    }
}

/// The key of an entrypoint of `selectable` on the entity `entity`, which
/// takes no type arguments.
pub(crate) fn entrypoint_key(
    db: &IsographDb<TestProfile>,
    entity: &str,
    selectable: &str,
) -> EntrypointKey {
    EntrypointKey {
        record: iso_declarations(db, CLIENT)
            .validated
            .declarations
            .resolve_type(
                iso_types::Scope::default().reference(),
                iso_types::WrittenType {
                    name: iso_types::EntityName(entity.to_owned()),
                    arguments: Vec::new(),
                }
                .reference(),
            )
            .expect("the test declares the entity"),
        field: key(entity, selectable),
        type_arguments: Vec::new(),
    }
}
