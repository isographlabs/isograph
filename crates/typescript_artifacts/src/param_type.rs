use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, ReaderSelection,
    ReaderSelectionSet, SelectableKey, SelectableKind, field_argument_names, field_parent,
    selectable_kind, selectable_reader_selection_set, selection_set_target,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{ImportedName, LocalName, ModuleImports};
use crate::module::{
    MemberKey, TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
use crate::names::{FieldArtifact, artifact_path};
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
    let parameters_type = if field_argument_names(db, client, field.entity, field.selectable)
        .clone_err()?
        .is_empty()
    {
        TypeScriptType::Tuple(Vec::new())
    } else {
        imports.parameters_type(field)?
    };
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::ParamType))?;
    let name = imports.identifier(LocalName::ParamType(field))?;
    let parent = field_parent(db, client, field).clone_err()?;
    let self_type = imports.iso_type(parent)?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params: Vec::new(),
        name,
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type)?,
            property("parameters", parameters_type)?,
            property("self", self_type)?,
        ])),
    })
    .wrap_vec();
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
        return empty_object(imports).map_err(Diagnostic::from);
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

fn empty_object(imports: &mut ModuleImports) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        imports.identifier(LocalName::Generated("Record"))?,
        vec![
            TypeScriptType::reference(imports.identifier(LocalName::Generated("PropertyKey"))?),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ],
    )
    .wrap_ok()
}

fn property(
    name: &str,
    type_: TypeScriptType,
) -> Result<(MemberKey, TypeScriptType), NotIdentifierNameError> {
    (MemberKey::Named(PropertyName::try_from(name)?), type_).wrap_ok()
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
            selectable_kind(db, client, parent, selection.name)
                .clone_err()?
                .dereference(),
            imports,
        )
        .map_err(Diagnostic::from),
        Some(nested) => {
            let nested_type = object_type(
                db,
                client,
                selection_set_target(db, client, parent, selection.name)
                    .clone_err()?
                    .dereference(),
                nested,
                imports,
            )?;
            return_type(
                TypeScriptType::typeof_query(
                    imports.identifier(LocalName::Import(ImportedName::Read(field)))?,
                    Vec::new(),
                    nested_type.wrap_vec(),
                ),
                imports,
            )
            .map_err(Diagnostic::from)
        }
    }
}

pub(crate) fn type_without_selection_set(
    field: SelectableKey,
    kind: SelectableKind,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match kind {
        SelectableKind::Opaque => imports.output_type(field),
        SelectableKind::To(_) => return_type(
            TypeScriptType::typeof_query(
                imports.identifier(LocalName::Import(ImportedName::NoSelectionSet(field)))?,
                Vec::new(),
                Vec::new(),
            ),
            imports,
        ),
    }
}

pub(crate) fn return_type(
    function: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::generic(
        imports.identifier(LocalName::Generated("ReturnType"))?,
        function.wrap_vec(),
    )
    .wrap_ok()
}
