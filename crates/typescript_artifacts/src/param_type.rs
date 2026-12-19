use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult};
use intern::Lookup;
use iso_types::Declarations;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
    SelectableKind, SelectionChecks, SelectionResolution, declared_iso_field,
    field_selection_checks, iso_declarations, selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::ModuleImports;
use crate::module::{
    TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
use crate::names::{FieldArtifact, artifact_path, param_type_name};
use crate::output_type::field_type_parameters;
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn param_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(param_type_module(db, client, field)?)
}

/// The module `<E>/fields/<f>/param_type.ts` exports the type of the input that
/// the field's function receives, generic over the field's type parameters.
pub(crate) fn param_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let declarations = iso_declarations(db, client)
        .validated
        .declarations
        .reference();
    let declared = declared_iso_field(db, client, field)?;
    let type_parameters = field_type_parameters(declared)?;
    let mut imports = ModuleImports::default();
    let data_type = match field_selection_checks(db, client, field).clone_err()? {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
        Some(checks) => object_type(db, client, declarations, checks, &mut imports)?,
    };
    let parameters_type = if declared.parameters().is_empty() {
        TypeScriptType::Tuple(Vec::new())
    } else {
        imports.parameters_type(
            field,
            type_parameters
                .iter()
                .cloned()
                .map(TypeScriptType::reference)
                .collect(),
        )?
    };
    let self_type = imports.iso_type(declarations, declared.parent())?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: param_type_name(field)?,
        type_params: type_parameters.into_iter().map(TypeParam::plain).collect(),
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

/// The object that a reader reads through the selection set of `checks`.
fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declarations: &Declarations,
    checks: &SelectionChecks,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    if checks.0.is_empty() {
        return empty_object().map_err(Diagnostic::from);
    }
    TypeScriptType::Object(
        checks
            .0
            .iter()
            .map(|(alias, check)| {
                let resolution = check
                    .as_ref()
                    .map_err(|errors| Diagnostic::new(errors.head.to_string(), None))?;
                property(
                    alias.lookup(),
                    selected_type(db, client, declarations, resolution, imports)?,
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

/// A selection set under a field declared without `to` is not read.
fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declarations: &Declarations,
    resolution: &SelectionResolution,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let field = resolution.field;
    let type_arguments = resolution
        .resolved
        .type_arguments
        .iter()
        .map(|type_argument| imports.iso_type(declarations, type_argument))
        .collect::<Result<Vec<_>, _>>()?;
    match resolution.selection_set.as_ref() {
        Some(Ok(nested)) => {
            let read = object_type(db, client, declarations, nested, imports)?;
            imports
                .read(field, type_arguments, read)
                .map_err(Diagnostic::from)
        }
        None | Some(Err(_)) => type_without_selection_set(
            field,
            selectable_kind(db, client, field).clone_err()?,
            type_arguments,
            imports,
        )
        .map_err(Diagnostic::from),
    }
}

/// A field declared with `to` whose declaration has an error has the type of
/// a field declared with `to`.
pub(crate) fn type_without_selection_set(
    field: SelectableKey,
    kind: &SelectableKind,
    type_arguments: Vec<TypeScriptType>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match kind {
        SelectableKind::Opaque => imports.output_type(field, type_arguments),
        SelectableKind::To(_) | SelectableKind::UnresolvedTo => {
            imports.no_selection_set(field, type_arguments)
        }
    }
}
