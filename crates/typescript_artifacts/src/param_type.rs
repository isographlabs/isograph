use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, ReaderSelection,
    ReaderSelectionSet, SelectableKey, SelectableKind, declared_iso_field, iso_declarations,
    selectable_kind, selectable_reader_selection_set, selection_set_target, written_name,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::ModuleImports;
use crate::module::{
    TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
use crate::names::{FieldArtifact, artifact_path, param_type_name};
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn param_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(param_type_module(
        db,
        client,
        SelectableKey { entity, selectable },
    )?)
}

/// The module `<E>/fields/<f>/param_type.ts` exports the type of the input that
/// the field's function receives.
pub(crate) fn param_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let data = selectable_reader_selection_set(db, client, field.entity, field.selectable)
        .clone_err()?
        .as_ref();
    let mut imports = ModuleImports::default();
    let data_type = match data {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        Some(data) => object_type(db, client, field.entity, data, &mut imports)?,
    };
    let declared = declared_iso_field(db, client, field)?;
    let parameters_type = if declared.parameters().is_empty() {
        TypeScriptType::Tuple(Vec::new())
    } else {
        imports.parameters_type(field)?
    };
    let self_type = imports.iso_type(
        iso_declarations(db, client)
            .validated
            .declarations
            .reference(),
        declared.parent(),
    )?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: param_type_name(field)?,
        type_params: Vec::new(),
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type)?,
            property("parameters", parameters_type)?,
            property("self", self_type)?,
        ])),
    })
    .wrap_vec();
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::ParamType))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &ReaderSelectionSet<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    if selection_set.0.is_empty() {
        return empty_object().map_err(Diagnostic::from);
    }
    TypeScriptType::Object(
        selection_set
            .0
            .iter()
            .map(|(alias, selection)| {
                property(
                    alias.lookup(),
                    selected_type(db, client, parent, selection, imports)?,
                )
                .map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<BTreeMap<_, _>>>()?,
    )
    .wrap_ok()
}

fn empty_object() -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        Identifier::try_from("Record")?,
        vec![
            TypeScriptType::reference(Identifier::try_from("PropertyKey")?),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ],
    )
    .wrap_ok()
}

fn property(
    name: &str,
    type_: TypeScriptType,
) -> Result<(PropertyName, TypeScriptType), NotIdentifierNameError> {
    (PropertyName::try_from(name)?, type_).wrap_ok()
}

fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let field = SelectableKey {
        entity: parent,
        selectable: selection.name,
    };
    match selection.selection_set.as_ref() {
        None => type_without_selection_set(
            field,
            selectable_kind(db, client, parent, selection.name).clone_err()?,
            imports,
        )
        .map_err(Diagnostic::from),
        Some(nested) => {
            let nested_type = object_type(
                db,
                client,
                written_name(selection_set_target(db, client, parent, selection.name).clone_err()?),
                nested,
                imports,
            )?;
            return_type(imports.constructed_field_function(
                field,
                "readerSelectionSet",
                vec![
                    TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                    nested_type,
                ],
            )?)
            .map_err(Diagnostic::from)
        }
    }
}

/// A field declared with `to` whose declaration has an error has the type of
/// a field declared with `to`.
pub(crate) fn type_without_selection_set(
    field: SelectableKey,
    kind: &SelectableKind,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match kind {
        SelectableKind::Opaque => imports.output_type(field),
        SelectableKind::To(_) | SelectableKind::UnresolvedTo => {
            return_type(imports.constructed_field_function(field, "noSelectionSet", Vec::new())?)
        }
    }
}

fn return_type(function: TypeScriptType) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(Identifier::try_from("ReturnType")?, function.wrap_vec()).wrap_ok()
}
