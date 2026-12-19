use common_lang_types::DiagnosticResult;
use iso_types::Field;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, DeclaredFieldTarget, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_field, declared_iso_field,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::imports::{ModuleImports, RuntimeTypeName, return_type};
use crate::module::{
    FunctionSignature, IndexedAccess, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{
    CONSTRUCTED_FIELD, FieldArtifact, READ_TYPE_PARAM, artifact_path, constructed_field_name,
    no_selection_set_name, output_type_name, read_name,
};
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn output_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(output_type_module(db, client, field)?)
}

/// For a field declared without `to`, the module
/// `<E>/fields/<f>/output_type.ts` exports the type of the field's value. For a
/// field declared with `to`, the module declares three functions of the
/// `ConstructedField` that the field's function returns:
/// `<E>__<f>__constructed_field`, whose type checks that what
/// `mergedSelectionSet` returns is what `readerSelectionSet` takes,
/// `<E>__<f>__read`, which returns what a selection with a selection set
/// reads, and `<E>__<f>__no_selection_set`, which returns what a selection
/// without one reads. Each type and function is generic over the field's
/// type parameters.
pub(crate) fn output_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let declared = declared_field(db, client, field).clone_err()?;
    let type_parameters = field_type_parameters(declared_iso_field(db, client, field)?)?;
    let type_params = || {
        type_parameters
            .iter()
            .cloned()
            .map(TypeParam::plain)
            .collect::<Vec<_>>()
    };
    let mut imports = ModuleImports::default();
    let returned = resolver_return_type(
        field,
        type_parameters
            .iter()
            .cloned()
            .map(TypeScriptType::reference)
            .collect(),
        declared.directive_set,
        &mut imports,
    )?;
    let constructed_field = TypedName {
        name: Identifier::try_from(CONSTRUCTED_FIELD)?,
        type_: returned.clone(),
    };
    let items = match declared.target {
        DeclaredFieldTarget::Opaque => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            name: output_type_name(field)?,
            type_params: type_params(),
            aliased: returned,
        })
        .wrap_vec(),
        DeclaredFieldTarget::To(_) => {
            let read = Identifier::try_from(READ_TYPE_PARAM)?;
            vec![
                TypeScriptItem::ExportedDeclaredFunction(FunctionSignature {
                    name: constructed_field_name(field)?,
                    type_params: type_params(),
                    params: constructed_field.clone().wrap_vec(),
                    return_type: checked_constructed_field(&mut imports)?,
                }),
                TypeScriptItem::ExportedDeclaredFunction(FunctionSignature {
                    name: read_name(field)?,
                    type_params: type_params()
                        .into_iter()
                        .chain(std::iter::once(TypeParam {
                            name: read.clone(),
                            constraint: TypeScriptType::Keyword(TypeScriptKeyword::Object)
                                .wrap_some(),
                        }))
                        .collect(),
                    params: constructed_field.clone().wrap_vec(),
                    return_type: return_type(constructed_field_query(
                        "readerSelectionSet",
                        vec![
                            TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                            TypeScriptType::reference(read),
                        ],
                    )?)?,
                }),
                TypeScriptItem::ExportedDeclaredFunction(FunctionSignature {
                    name: no_selection_set_name(field)?,
                    type_params: type_params(),
                    params: constructed_field.wrap_vec(),
                    return_type: return_type(constructed_field_query(
                        "noSelectionSet",
                        Vec::new(),
                    )?)?,
                }),
            ]
        }
    };
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::OutputType))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

/// The names of the type parameters of `field`: those after `field`, then
/// those after its name.
pub(crate) fn field_type_parameters(field: &Field) -> Result<Vec<Identifier>, IdentifierError> {
    field
        .parent_type_parameters()
        .iter()
        .chain(field.type_parameters())
        .map(|parameter| Identifier::try_from(parameter.0.as_str()))
        .collect()
}

/// The type is `ReturnType<typeof resolver<type_arguments>>`, or
/// `ReturnType<typeof resolver<type_arguments>>[0]` for a field declared
/// `@disposable`.
fn resolver_return_type(
    field: SelectableKey,
    type_arguments: Vec<TypeScriptType>,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let returned = return_type(imports.resolver_type(field, type_arguments)?)?;
    match directive_set {
        SelectableDeclarationDirectiveSet::None(_) => returned,
        SelectableDeclarationDirectiveSet::Disposable(_) => TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: 0,
            }
            .boxed(),
        ),
    }
    .wrap_ok()
}

/// `typeof constructedField.<function><args>`
fn constructed_field_query(
    function: &str,
    args: Vec<TypeScriptType>,
) -> Result<TypeScriptType, IdentifierError> {
    TypeScriptType::typeof_query(
        Identifier::try_from(CONSTRUCTED_FIELD)?,
        PropertyName::try_from(function)?.wrap_vec(),
        args,
    )
    .wrap_ok()
}

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field(
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let on_record = imports.runtime_type(RuntimeTypeName::ConstructedOnRecord)?;
    imports.generic_runtime_type(
        RuntimeTypeName::CheckedConstructedField,
        vec![
            TypeScriptType::typeof_query(
                Identifier::try_from(CONSTRUCTED_FIELD)?,
                Vec::new(),
                Vec::new(),
            ),
            constructed_field_query("mergedSelectionSet", on_record.clone().wrap_vec())?,
            constructed_field_query(
                "readerSelectionSet",
                vec![
                    on_record,
                    TypeScriptType::Keyword(TypeScriptKeyword::Object),
                ],
            )?,
        ],
    )
}
