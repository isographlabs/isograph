use std::path::Path;

use common_lang_types::{
    ConstExportName, Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName,
};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, HostLanguage, IsoSyntax, IsographDb, ValidationError,
    artifact_folder, entity_literal_context, field_declaration, field_declaration_diagnostic,
    unsupported_entity_reference,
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
    if unsupported_entity_reference(db, client, entity).is_some() {
        return Diagnostic::new(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference).to_string(),
            None,
        )
        .wrap_err();
    }
    let (path, context) = entity_literal_context(db, client, entity)?
        .ok_or_else(|| Diagnostic::new(format!("Type `{entity}` has no source export."), None))?;
    let name = context.const_export_name.ok_or_else(|| {
        Diagnostic::new(
            format!("The `entity {entity}` literal is not assigned to an exported const."),
            None,
        )
    })?;
    SourceExport { name, path }.wrap_ok()
}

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
        .ok_or_else(|| field_declaration_diagnostic(field))?;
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

/// The path has no extension and uses `/` as the separator.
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
