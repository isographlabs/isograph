use std::path::Path;

use common_lang_types::{
    ConstExportName, Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName,
};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, artifact_folder,
    entity_literal_context, entity_named, field_declaration, field_declaration_diagnostic,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SourceExport {
    pub name: ConstExportName,
    pub path: RelativePathToSourceFile,
}

/// Returns the exported const to which the `entity <entity>` literal is assigned. Returns `Err`
/// when the entity is not defined exactly once, or when its literal is not assigned to an
/// exported const.
#[memo]
pub(crate) fn entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let path = entity_named(db, client, entity)
        .clone_err()?
        .definition
        .path;
    let name = entity_literal_context(db, client, entity)
        .clone_err()?
        .const_export_name
        .ok_or_else(|| {
            Diagnostic::new(
                format!("The `entity {entity}` literal is not assigned to an exported const."),
                None,
            )
        })?;
    SourceExport { name, path }.wrap_ok()
}

/// Returns the exported const to which the `field entity.selectable` literal is assigned.
/// Returns `Err` when the field is not defined exactly once, or when its literal is not assigned
/// to an exported const.
#[memo]
pub(crate) fn field_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let field = EntityNameAndSelectableName {
        parent_entity_name: entity,
        selectable_name: selectable,
    };
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .map_err(|error| field_declaration_diagnostic(field, error.dereference()))?;
    let name = declaration.context.const_export_name.ok_or_else(|| {
        Diagnostic::new(
            format!(
                "The `field {entity}.{selectable}` literal is not assigned to an exported const."
            ),
            None,
        )
    })?;
    SourceExport {
        name,
        path: declaration.path,
    }
    .wrap_ok()
}

/// Returns the path from the artifact folder to the source file at `path`, without the
/// extension and with `/` as the separator. Returns `Err` when `artifact_folder` returns `Err`,
/// or when no relative path leads from the artifact folder to the file.
#[memo]
pub(crate) fn source_from_artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<String> {
    let artifact_folder = artifact_folder(db).clone_err()?;
    let source = Path::new(path.lookup()).with_extension("");
    pathdiff::diff_paths(source.as_path(), Path::new(artifact_folder.lookup()))
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
        .ok_or_else(|| {
            Diagnostic::new(
                format!(
                    "The source file `{path}` has no relative path from the artifact folder `{artifact_folder}`."
                ),
                None,
            )
        })
}
