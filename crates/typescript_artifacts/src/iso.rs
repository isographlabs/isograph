use std::cmp::Ordering;
use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
use iso_types::{EntityType, IsoType, type_arguments_text};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, EntrypointKey, HostLanguage,
    IsographDb, SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names,
    declared_field_keys, entrypoint_keys, field_directive_set, field_header, field_target,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::IdentifierError;
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::iso_type::typescript_entity_type;
use crate::module::{
    ConditionalType, FunctionSignature, FunctionType, ThrowingFunction, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::entrypoint_file;
use crate::{TypeScriptLiteralContext, printed};

const ISO_TS: &str = "iso.ts";
const ISO: &str = "iso";
const LITERAL_TYPE_PARAM: &str = "T";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

#[memo]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(iso_module(db, client)?)
}

/// The module `iso.ts` declares one overload of `iso` for each `entity`
/// literal, `field` literal and entrypoint, followed by an implementation that
/// throws.
pub(crate) fn iso_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let iso = imports.identifier(LocalName::Generated(ISO))?;
    let implementation_parameter = imports.identifier(LocalName::Generated("_literal"))?;
    let error = imports.identifier(LocalName::Generated("Error"))?;
    let entities = declared_entity_names(db, client);
    let mut overloads = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let key = key.dereference();
            let literal = field_header(db, client, key).clone_err()?.clone();
            let target = field_target(db, client, key).clone_err()?;
            let directives = field_directive_set(db, client, key).clone_err()?;
            let type_params = imports.field_parameters(db, client, key)?;
            let param = imports.param_type(key, TypeParam::arguments(type_params.as_slice()))?;
            let returns = field_overload(
                key,
                param,
                type_params,
                directives.dereference(),
                target.as_ref(),
                entities.reference(),
                &mut imports,
            )?;
            Overload { literal, returns }.wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    entities
        .iter()
        .try_for_each(|(name, keyword)| {
            entity_overload(name.dereference(), keyword.dereference(), &mut imports)
                .map(|overload| overloads.push(overload))
        })
        .map_err(Diagnostic::from)?;
    entrypoint_keys(db, client)
        .checked()?
        .iter()
        .try_for_each(|entrypoint| {
            entrypoint_overload(db, client, entrypoint, &mut imports)
                .map(|overload| overloads.push(overload))
        })?;
    let path = ArtifactPath::try_from(ISO_TS.to_owned())?;
    overloads.sort_by(|a, b| overload_order(a.literal.as_str(), b.literal.as_str()));
    let items = overloads
        .into_iter()
        .map(|overload| {
            overload
                .signature(&mut imports)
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
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}

struct Overload {
    literal: String,
    returns: TypeScriptType,
}

impl Overload {
    /// ```ts
    /// iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>):
    ///   <returns>
    /// ```
    fn signature(self, imports: &mut ModuleImports) -> Result<FunctionSignature, IdentifierError> {
        let literal_type_param = imports.identifier(LocalName::Generated(LITERAL_TYPE_PARAM))?;
        let literal_type = || TypeScriptType::reference(literal_type_param);
        FunctionSignature {
            name: imports.identifier(LocalName::Generated(ISO))?,
            type_params: TypeParam::unconstrained(literal_type_param).wrap_vec(),
            params: TypedName {
                name: imports.identifier(LocalName::Generated("literal"))?,
                type_: TypeScriptType::Intersection(vec![
                    literal_type(),
                    imports.generic_runtime_type(
                        RuntimeTypeName::MatchesWhitespaceAndString,
                        vec![TypeScriptType::StringLiteral(self.literal), literal_type()],
                    )?,
                ]),
            }
            .wrap_vec(),
            return_type: self.returns,
        }
        .wrap_ok()
    }
}

fn field_overload(
    key: SelectableKey,
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&EntityType>,
    entities: &BTreeMap<EntityName, EntityKeyword>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match target {
        None if type_params.is_empty() => {
            let identity = match directive_set {
                SelectableDeclarationDirectiveSet::None(_) => RuntimeTypeName::IdentityWithInput,
                SelectableDeclarationDirectiveSet::Disposable(_) => {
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
        Some(target) => {
            let ty = typescript_entity_type(target, TypeOwner::Field(key), imports)?;
            let record = if opaque_application(target, entities).is_some() {
                // Inferring the entity export requires these overloads.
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
            let constructed = imports
                .generic_runtime_type(RuntimeTypeName::ConstructedField, record.wrap_vec())?;
            resolver_identity(param, type_params, constructed, directive_set, imports)
        }
    }
}

fn resolver_identity(
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    value: TypeScriptType,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let result = match directive_set {
        SelectableDeclarationDirectiveSet::None(_) => value,
        SelectableDeclarationDirectiveSet::Disposable(_) => imports.item_cleanup_pair(value)?,
    };
    let constraint = TypeScriptType::Function(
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
    );
    let function = imports.identifier(LocalName::Generated("F"))?;
    TypeScriptType::Function(
        FunctionType {
            type_params: TypeParam {
                name: function,
                constraint: constraint.wrap_some(),
            }
            .wrap_vec(),
            params: TypedName {
                name: imports.identifier(LocalName::Generated("field"))?,
                type_: TypeScriptType::reference(function),
            }
            .wrap_vec(),
            return_type: TypeScriptType::reference(function),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn opaque_application(
    target: &EntityType,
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
            IsoType::Entity(entity) => opaque_application(entity, entities),
            IsoType::Parameter(_) => None,
        })
}

fn entity_overload(
    name: EntityName,
    keyword: EntityKeyword,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("{keyword} {name}"),
        returns: match keyword {
            EntityKeyword::Entity => imports.runtime_type(RuntimeTypeName::Entity)?,
            EntityKeyword::Struct | EntityKeyword::Enum => {
                TypeScriptType::Keyword(TypeScriptKeyword::Void)
            }
        },
    }
    .wrap_ok()
}

fn entrypoint_overload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: &EntrypointKey,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Overload> {
    let (file, own) = entrypoint_file(db, client, entrypoint)?;
    Overload {
        literal: format!(
            "entrypoint {}.{}{}",
            entrypoint.record,
            entrypoint.field.selectable,
            type_arguments_text(own)
        ),
        returns: imports.entrypoint_type(file)?,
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
