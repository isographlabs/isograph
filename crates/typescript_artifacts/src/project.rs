use common_lang_types::{
    ConstExportName, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, EntityName,
    RelativePathToSourceFile,
};
use isograph_compiler::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey, artifact_folder,
    entity_literal_context, field_declaration_diagnostic, field_literal_context,
    written_field_name,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceExport {
    pub name: ConstExportName,
    pub path: RelativePathToSourceFile,
}

#[memo]
pub(crate) fn entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let (path, context) = entity_literal_context(db, client, entity)?
        .ok_or_else(|| Diagnostic::new(format!("Type `{entity}` has no source export."), None))?;
    let TypeScriptLiteralContext::Exported(name) = context.dereference() else {
        return Diagnostic::new(
            format!("The `entity {entity}` literal is not assigned to an exported const."),
            None,
        )
        .wrap_err();
    };
    SourceExport { name, path }.wrap_ok()
}

#[memo]
pub(crate) fn field_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let (path, context) = field_literal_context(db, client, field)
        .ok_or_else(|| field_declaration_diagnostic(field))?;
    let TypeScriptLiteralContext::Exported(name) = context.dereference() else {
        return Diagnostic::new(
            format!(
                "The `field {}` literal is not assigned to an exported const.",
                written_field_name(db, client, field)
            ),
            None,
        )
        .wrap_err();
    };
    SourceExport { name, path }.wrap_ok()
}

/// The path keeps the extension of the source file, because `a.ts` and `a.tsx`
/// can stand next to each other. Its separator is `/`.
#[memo]
pub(crate) fn source_from_artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<String> {
    let artifact_folder = artifact_folder(db).clone_err()?.dereference();
    let directory = db
        .get_singleton::<CurrentWorkingDirectory>()
        .ok_or_else(|| Diagnostic::new("The database has no config directory.".to_owned(), None))?;
    directory
        .join(path)
        .relative_to(directory.join_artifact_folder(artifact_folder).as_absolute_path())
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .map_err(|error| {
            Diagnostic::new(
                format!(
                    "The source file `{path}` has no relative path from the artifact folder `{artifact_folder}`: {error}."
                ),
                None,
            )
        })
}
