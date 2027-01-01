use std::cmp::Ordering;
use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
use intern::Lookup;
use iso_calls::ISO;
use iso_types::{EntityType, FieldType};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_field_keys, embedded_entity_names,
    field_directive_set, field_header, field_type, loadable_literals,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::generated_names::{FieldArtifact, GeneratedModule, loadable_hash};
use crate::identifier::IdentifierError;
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::iso_type_alias::typescript_type;
use crate::module::{
    ConditionalType, FunctionSignature, FunctionType, ThrowingFunction, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};

const LITERAL_TYPE_PARAM: &str = "T";
const RESOLVER_TYPE_PARAM: &str = "F";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

#[memo(raw)]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    printed(iso_module(db, client)?)
}

pub(crate) fn iso_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let mut imports = ModuleImports::default();
    let iso = imports.identifier(LocalName::Generated(ISO))?;
    let implementation_parameter = imports.identifier(LocalName::Generated("_literal"))?;
    let error = imports.identifier(LocalName::Generated("Error"))?;
    let entities = embedded_entity_names(db, client);
    let mut declarations = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let key = key.dereference();
            let header = field_header(db, client, key).clone_err()?.clone();
            let target = match field_type(db, client, key).clone_err()? {
                FieldType::Opaque(_) => None,
                target => target.wrap_some(),
            };
            let directives = field_directive_set(db, client, key).clone_err()?;
            let type_params = imports.field_parameters(db, client, key)?;
            let args = TypeParam::arguments(type_params.as_slice());
            let param = imports.field_type(key, FieldArtifact::ParamType, args)?;
            let returns = field_overload(
                key,
                param,
                type_params,
                directives.dereference(),
                target,
                entities,
                &mut imports,
            )?;
            DeclarationOverload { header, returns }.wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    entities
        .iter()
        .try_for_each(|(name, keyword)| {
            entity_overload(name.dereference(), keyword.dereference(), &mut imports)
                .map(|overload| declarations.push(overload))
        })
        .map_err(Diagnostic::from)?;
    declarations.sort_by(|a, b| overload_order(a.header.as_str(), b.header.as_str()));
    let loadables = loadable_literals(db, client)
        .iter()
        .map(|text| {
            (
                RuntimeTypeName::MatchesExactString,
                TypeScriptType::TemplateLiteral(text.lookup().to_owned()),
                imports.loadable_type(loadable_hash(text.dereference()))?,
            )
                .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let file = GeneratedModule::Iso;
    let items = declarations
        .into_iter()
        .map(|DeclarationOverload { header, returns }| {
            (
                RuntimeTypeName::MatchesWhitespaceAndString,
                TypeScriptType::StringLiteral(header),
                returns,
            )
        })
        .chain(loadables)
        .map(|(matches, text, returns)| {
            overload_signature(matches, text, returns, &mut imports)
                .map(TypeScriptItem::ExportedFunctionOverload)
        })
        .chain(std::iter::once(
            TypeScriptItem::ExportedThrowingFunction(ThrowingFunction {
                signature: FunctionSignature {
                    name: iso,
                    type_params: Vec::new(),
                    params: TypedName {
                        name: implementation_parameter,
                        type_: TypeScriptType::Keyword(TypeScriptKeyword::String),
                    }
                    .wrap_vec(),
                    return_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                },
                error,
                message: UNEXPECTED_INVOCATION.to_owned(),
            })
            .wrap_ok(),
        ))
        .collect::<Result<Vec<_>, IdentifierError>>()?;
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

struct DeclarationOverload {
    header: String,
    returns: TypeScriptType,
}

fn overload_signature(
    matches: RuntimeTypeName,
    text: TypeScriptType,
    returns: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<FunctionSignature, IdentifierError> {
    let literal = imports.identifier(LocalName::Generated(LITERAL_TYPE_PARAM))?;
    let matches =
        imports.generic_runtime_type(matches, vec![text, TypeScriptType::reference(literal)])?;
    FunctionSignature {
        name: imports.identifier(LocalName::Generated(ISO))?,
        type_params: TypeParam::unconstrained(literal).wrap_vec(),
        params: TypedName {
            name: imports.identifier(LocalName::Generated("literal"))?,
            type_: TypeScriptType::Intersection(vec![TypeScriptType::reference(literal), matches]),
        }
        .wrap_vec(),
        return_type: returns,
    }
    .wrap_ok()
}

fn field_overload(
    key: SelectableKey,
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&FieldType>,
    entities: &BTreeMap<EntityName, EntityKeyword>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match target {
        None if type_params.is_empty() => {
            let identity = match directive_set {
                SelectableDeclarationDirectiveSet::None => RuntimeTypeName::IdentityWithInput,
                SelectableDeclarationDirectiveSet::Disposable => {
                    RuntimeTypeName::DisposableIdentityWithInput
                }
            };
            imports.generic_runtime_type(identity, param.wrap_vec())
        }
        None => resolver_identity(
            param,
            type_params,
            TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
            directive_set,
            imports,
        ),
        Some(target) if !target.opaque_types().is_empty() => {
            let owner = TypeOwner::Field(key);
            let constructed = |keyword, imports: &mut _| {
                let mut opaque = |_: &_, _: &mut _| TypeScriptType::Keyword(keyword).wrap_ok();
                let record = typescript_type(target, owner, &mut opaque, imports)?;
                constructed_field(record, imports)
            };
            let accepted = constructed(TypeScriptKeyword::Any, imports)?;
            let expected = constructed(TypeScriptKeyword::Unknown, imports)?;
            let resolver = |value, imports: &mut _| {
                let type_params = type_params.clone();
                resolver_type(param.clone(), type_params, value, directive_set, imports)
            };
            let accepted = resolver(accepted, imports)?;
            let expected = resolver(expected, imports)?;
            let constraint =
                resolver(TypeScriptType::Keyword(TypeScriptKeyword::Unknown), imports)?;
            let function = TypeScriptType::reference(
                imports.identifier(LocalName::Generated(RESOLVER_TYPE_PARAM))?,
            );
            // TypeScript infers `unknown` at each `_` if the constraint has the
            // target.
            let check = TypeScriptType::Conditional(
                ConditionalType {
                    check: function.clone(),
                    extends: accepted,
                    true_type: TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                    false_type: expected,
                }
                .boxed(),
            );
            identity(
                constraint,
                TypeScriptType::Intersection(vec![function, check]),
                imports,
            )
        }
        Some(target) => {
            let ty = imports.iso_type(TypeOwner::Field(key), target)?;
            let application = match target {
                FieldType::Entity(entity) => opaque_application(entity, entities),
                FieldType::Parameter(_) | FieldType::Opaque(_) => None,
            };
            let record = if application.is_some() {
                // The conditional defers resolving the entity type until
                // TypeScript infers the literal type parameter.
                TypeScriptType::Conditional(
                    ConditionalType {
                        check: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                        extends: TypeScriptType::reference(
                            imports.identifier(LocalName::Generated(LITERAL_TYPE_PARAM))?,
                        ),
                        true_type: ty,
                        false_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                    }
                    .boxed(),
                )
            } else {
                ty
            };
            let constructed = constructed_field(record, imports)?;
            resolver_identity(param, type_params, constructed, directive_set, imports)
        }
    }
}

fn constructed_field(
    record: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    imports.generic_runtime_type(RuntimeTypeName::ConstructedField, record.wrap_vec())
}

fn resolver_identity(
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    value: TypeScriptType,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let constraint = resolver_type(param, type_params, value, directive_set, imports)?;
    let function = imports.identifier(LocalName::Generated(RESOLVER_TYPE_PARAM))?;
    identity(constraint, TypeScriptType::reference(function), imports)
}

fn resolver_type(
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    value: TypeScriptType,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let result = match directive_set {
        SelectableDeclarationDirectiveSet::None => value,
        SelectableDeclarationDirectiveSet::Disposable => imports.item_cleanup_pair(value)?,
    };
    TypeScriptType::Function(
        FunctionType {
            type_params,
            params: TypedName {
                name: imports.identifier(LocalName::Generated("input"))?,
                type_: param,
            }
            .wrap_vec(),
            return_type: result,
        }
        .boxed(),
    )
    .wrap_ok()
}

fn identity(
    constraint: TypeScriptType,
    field: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let function = imports.identifier(LocalName::Generated(RESOLVER_TYPE_PARAM))?;
    TypeScriptType::Function(
        FunctionType {
            type_params: TypeParam {
                name: function,
                constraint: constraint.wrap_some(),
            }
            .wrap_vec(),
            params: TypedName {
                name: imports.identifier(LocalName::Generated("field"))?,
                type_: field,
            }
            .wrap_vec(),
            return_type: TypeScriptType::reference(function),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn opaque_application(
    target: &EntityType<FieldType>,
    entities: &BTreeMap<EntityName, EntityKeyword>,
) -> Option<()> {
    if matches!(
        entities.get(target.name().reference()),
        Some(EntityKeyword::Entity)
    ) {
        return ().wrap_some();
    }
    target
        .arguments()
        .iter()
        .find_map(|argument| match argument {
            FieldType::Entity(entity) => opaque_application(entity, entities),
            FieldType::Parameter(_) | FieldType::Opaque(_) => None,
        })
}

fn entity_overload(
    name: EntityName,
    keyword: EntityKeyword,
    imports: &mut ModuleImports,
) -> Result<DeclarationOverload, IdentifierError> {
    DeclarationOverload {
        header: format!("{keyword} {name}"),
        returns: match keyword {
            EntityKeyword::Entity => imports.runtime_type(RuntimeTypeName::Entity)?,
            EntityKeyword::Struct | EntityKeyword::Enum => {
                TypeScriptType::Keyword(TypeScriptKeyword::Void)
            }
        },
    }
    .wrap_ok()
}

/// `MatchesWhitespaceAndString<'field User.bestFriend', T>` accepts any literal
/// that starts with `field User.bestFriend`, so the overload for
/// `field User.bestFriendId` must come first.
fn overload_order(a: &str, b: &str) -> Ordering {
    if a.starts_with(b) || b.starts_with(a) {
        b.len().cmp(a.len().reference())
    } else {
        a.cmp(b)
    }
}
