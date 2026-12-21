use common_lang_types::DiagnosticResult;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, SelectableKind, field_directive_set,
    selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{IdentifierError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName};
use crate::module::{
    FunctionSignature, FunctionType, IndexedAccess, TypeAlias, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{CONSTRUCTED_FIELD, FieldArtifact, artifact_path};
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
    printed(output_type_module(db, client, field)?.reference())
}

pub(crate) fn output_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let kind = selectable_kind(db, client, field).clone_err()?;
    let directives = field_directive_set(db, client, field).clone_err()?;
    let mut imports = ModuleImports::default();
    let exports = match kind {
        SelectableKind::Opaque => &[LocalName::OutputType(field)][..],
        SelectableKind::To(_) => &[
            LocalName::ConstructedField(field),
            LocalName::NoSelectionSet(field),
            LocalName::Read(field),
        ][..],
    };
    exports
        .iter()
        .try_for_each(|name| imports.identifier(name.dereference()).map(drop))?;
    let type_params = imports.field_parameters(db, client, field)?;
    let (declaration, returned) = resolver_return_type(
        field,
        type_params.as_slice(),
        directives.dereference(),
        &mut imports,
    )?;
    let mut items = match kind {
        SelectableKind::Opaque => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            type_params,
            name: imports.identifier(LocalName::OutputType(field))?,
            aliased: returned,
        })
        .wrap_vec(),
        SelectableKind::To(_) => constructed_functions(field, type_params, returned, &mut imports)?,
    };
    if let Some(declaration) = declaration {
        items.insert(0, TypeScriptItem::DeclaredConst(declaration));
    }
    let path = ArtifactPath::try_from(artifact_path(field, FieldArtifact::OutputType))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

fn constructed_functions(
    field: SelectableKey,
    type_params: Vec<TypeParam>,
    returned: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<Vec<TypeScriptItem>, IdentifierError> {
    let constructed = imports.identifier(LocalName::Generated(CONSTRUCTED_FIELD))?;
    let read = imports.identifier(LocalName::Generated("TRead"))?;
    let parameter = TypedName {
        name: constructed,
        type_: returned,
    };
    let method = |name: &str, args| {
        TypeScriptType::typeof_query(constructed, PropertyName::try_from(name)?.wrap_vec(), args)
            .wrap_ok::<IdentifierError>()
    };
    let checked = checked_constructed_field(imports)?;
    let nested = crate::param_type::return_type(
        method(
            "readerSelectionSet",
            vec![
                TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                TypeScriptType::reference(read),
            ],
        )?,
        imports,
    )?;
    let plain = crate::param_type::return_type(method("noSelectionSet", Vec::new())?, imports)?;
    let mut reader_params = type_params.clone();
    reader_params.push(TypeParam {
        name: read,
        constraint: TypeScriptType::Keyword(TypeScriptKeyword::Object).wrap_some(),
    });
    [
        (
            LocalName::ConstructedField(field),
            type_params.clone(),
            checked,
        ),
        (LocalName::NoSelectionSet(field), type_params, plain),
        (LocalName::Read(field), reader_params, nested),
    ]
    .into_iter()
    .map(|(name, type_params, return_type)| {
        TypeScriptItem::ExportedDeclaredFunction(FunctionSignature {
            name: imports.identifier(name)?,
            type_params,
            params: parameter.clone().wrap_vec(),
            return_type,
        })
        .wrap_ok()
    })
    .collect()
}

fn resolver_return_type(
    field: SelectableKey,
    type_params: &[TypeParam],
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<(Option<TypedName>, TypeScriptType), IdentifierError> {
    let resolver = imports.resolver_type(field)?;
    let (declaration, result) = if type_params.is_empty() {
        (None, resolver)
    } else {
        // An arrow that ignores its input can retain a non-generic signature.
        // ReturnType uses the last signature that accepts the type arguments.
        let fallback = TypeScriptType::Function(
            FunctionType {
                type_params: type_params.to_vec(),
                params: Vec::new(),
                return_type: crate::param_type::return_type(resolver.clone(), imports)?,
            }
            .boxed(),
        );
        let name = imports.identifier(LocalName::Generated("typed"))?;
        let declaration = TypedName {
            name,
            type_: TypeScriptType::Intersection(vec![fallback, resolver]),
        };
        let applied =
            TypeScriptType::typeof_query(name, Vec::new(), TypeParam::arguments(type_params));
        (declaration.wrap_some(), applied)
    };
    let returned = crate::param_type::return_type(result, imports)?;
    let value = match directive_set {
        SelectableDeclarationDirectiveSet::None(_) => returned,
        SelectableDeclarationDirectiveSet::Disposable(_) => TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: 0,
            }
            .boxed(),
        ),
    };
    (declaration, value).wrap_ok()
}

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field(
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let on_record = imports.runtime_type(RuntimeTypeName::ConstructedOnRecord)?;
    let constructed_field = imports.identifier(LocalName::Generated(CONSTRUCTED_FIELD))?;
    imports.generic_runtime_type(
        RuntimeTypeName::CheckedConstructedField,
        vec![
            TypeScriptType::typeof_query(constructed_field, Vec::new(), Vec::new()),
            TypeScriptType::typeof_query(
                constructed_field,
                PropertyName::try_from("mergedSelectionSet")?.wrap_vec(),
                on_record.clone().wrap_vec(),
            ),
            TypeScriptType::typeof_query(
                constructed_field,
                PropertyName::try_from("readerSelectionSet")?.wrap_vec(),
                vec![
                    on_record,
                    TypeScriptType::Keyword(TypeScriptKeyword::Object),
                ],
            ),
        ],
    )
}
