use common_lang_types::DiagnosticResult;
use iso_types::{FieldType, OpaqueType};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, field_directive_set, field_type,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::generated_names::{
    CONSTRUCTED_FIELD, FieldArtifact, GeneratedModule, MERGED_SELECTION_SET, PARAMETERS,
    READER_SELECTION_SET,
};
use crate::identifier::{IdentifierError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::iso_type_alias::typescript_type;
use crate::module::{
    ConditionalType, FunctionSignature, FunctionType, IndexedAccess, TypeAlias, TypeParam,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};

#[memo(raw)]
pub(crate) fn output_type_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    printed(output_type_module(db, client, field)?)
}

pub(crate) fn output_type_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let target = match field_type(db, client, field).clone_err()? {
        FieldType::Opaque(_) => None,
        target => target.wrap_some(),
    };
    let opaque_types = target.map_or_else(Vec::new, FieldType::opaque_types);
    let directives = field_directive_set(db, client, field).clone_err()?;
    let mut imports = ModuleImports::default();
    let exports = match target {
        None => &[LocalName::FieldType((field, FieldArtifact::OutputType))][..],
        Some(_) => &[LocalName::ConstructedField(field), LocalName::Read(field)][..],
    };
    let opaque_names = opaque_types
        .iter()
        .map(|opaque| LocalName::Opaque((field, opaque.index())));
    exports
        .iter()
        .copied()
        .chain(opaque_names)
        .try_for_each(|name| imports.identifier(name).map(drop))?;
    let type_params = imports.field_parameters(db, client, field)?;
    let (declaration, returned) = resolver_return_type(
        field,
        type_params.as_slice(),
        directives.dereference(),
        &mut imports,
    )?;
    let mut items = match target {
        None => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            type_params,
            name: imports.identifier(LocalName::FieldType((field, FieldArtifact::OutputType)))?,
            aliased: returned,
        })
        .wrap_vec(),
        Some(target) => {
            let aliases = opaque_types
                .iter()
                .map(|opaque| {
                    TypeAlias {
                        type_params: type_params.clone(),
                        name: imports.identifier(LocalName::Opaque((field, opaque.index())))?,
                        aliased: inferred_type(
                            field,
                            target,
                            opaque.index(),
                            returned.clone(),
                            &mut imports,
                        )?,
                    }
                    .wrap_ok()
                })
                .collect::<Result<Vec<_>, IdentifierError>>()?;
            constructed_functions(
                field,
                target.cells_at_outside(),
                type_params,
                returned,
                &mut imports,
            )?
            .into_iter()
            .chain(aliases.into_iter().map(TypeScriptItem::ExportedTypeAlias))
            .collect()
        }
    };
    if let Some(declaration) = declaration {
        items.insert(0, TypeScriptItem::DeclaredConst(declaration));
    }
    let file = GeneratedModule::of_field(field, FieldArtifact::OutputType);
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

/// The type that the function of `field` returns at the `_` with `index`.
fn inferred_type(
    field: SelectableKey,
    type_: &FieldType,
    index: usize,
    returned: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let construct_record = first_parameter(
        TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: TypeScriptType::StringLiteral(MERGED_SELECTION_SET.to_owned()),
            }
            .boxed(),
        ),
        imports,
    )?;
    let mut infer = |opaque: &OpaqueType, imports: &mut ModuleImports| {
        let name = if opaque.index() == index {
            LocalName::InferredType(opaque.index())
        } else {
            LocalName::UnusedInferredType(opaque.index())
        };
        imports.identifier(name).map(TypeScriptType::Infer)
    };
    TypeScriptType::Conditional(
        ConditionalType {
            check: first_parameter(construct_record, imports)?,
            extends: typescript_type(type_, TypeOwner::Field(field), &mut infer, imports)?,
            true_type: TypeScriptType::reference(
                imports.identifier(LocalName::InferredType(index))?,
            ),
            false_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn first_parameter(
    function: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let parameters = imports.identifier(LocalName::Generated(PARAMETERS))?;
    TypeScriptType::IndexedAccess(
        IndexedAccess {
            object: TypeScriptType::generic(parameters, function.wrap_vec()),
            index: TypeScriptType::NumberLiteral(0),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn constructed_functions(
    field: SelectableKey,
    cells: usize,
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
        TypeScriptType::typeof_query(constructed, name.parse::<PropertyName>()?.wrap_vec(), args)
            .wrap_ok::<IdentifierError>()
    };
    let checked = checked_constructed_field(imports)?;
    let value_in_cells = (0..cells).try_fold(TypeScriptType::reference(read), |value, _| {
        imports.generic_runtime_type(RuntimeTypeName::ReadonlyCell, value.wrap_vec())
    })?;
    let nested = crate::param_type::return_type(
        method(
            READER_SELECTION_SET,
            vec![
                TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                value_in_cells,
            ],
        )?,
        imports,
    )?;
    let mut reader_params = type_params.clone();
    reader_params.push(TypeParam::unconstrained(read));
    [
        (LocalName::ConstructedField(field), type_params, checked),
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
        SelectableDeclarationDirectiveSet::None => returned,
        SelectableDeclarationDirectiveSet::Disposable => TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: TypeScriptType::NumberLiteral(0),
            }
            .boxed(),
        ),
    };
    (declaration, value).wrap_ok()
}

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
                MERGED_SELECTION_SET.parse::<PropertyName>()?.wrap_vec(),
                on_record.clone().wrap_vec(),
            ),
            TypeScriptType::typeof_query(
                constructed_field,
                READER_SELECTION_SET.parse::<PropertyName>()?.wrap_vec(),
                vec![
                    on_record,
                    TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                ],
            ),
        ],
    )
}
