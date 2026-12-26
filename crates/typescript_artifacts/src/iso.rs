use std::cmp::Ordering;
use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, LoadableText};
use intern::Lookup;
use iso_calls::ISO;
use iso_types::{EntityType, IsoType, TypeParameterName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_field_keys, embedded_entity_names,
    field_directive_set, field_header, field_target, loadable_literals, named_type_parameters,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName, TypeOwner};
use crate::module::{
    ConditionalType, FunctionSignature, FunctionType, ThrowingFunction, TupleMember, TypeParam,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{ERROR, GeneratedModule, equal_parameter_name, loadable_hash};
use crate::{TypeScriptLiteralContext, printed};

const LITERAL_TYPE_PARAM: &str = "T";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

#[memo(raw)]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(iso_module(db, client)?)
}

/// Each embedded declaration has an overload of `iso`.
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
    let error = imports.identifier(LocalName::Generated(ERROR))?;
    let entities = embedded_entity_names(db, client);
    let mut declarations = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let key = key.dereference();
            let header = field_header(db, client, key).clone_err()?.clone();
            let target = field_target(db, client, key).as_ref();
            let target = target.map(ErrClone::clone_err).transpose()?;
            let directives = field_directive_set(db, client, key).clone_err()?;
            let type_params = imports.field_parameters(db, client, key)?;
            let param = imports.param_type(key, TypeParam::arguments(type_params.as_slice()))?;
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
    entities.iter().try_for_each(|(name, keyword)| {
        let name = name.dereference();
        let returns = match keyword {
            EntityKeyword::Entity => {
                let parameters = named_type_parameters(db, client, name).ok_or_else(|| {
                    Diagnostic::new(
                        format!("The type parameters of `{name}` have an error."),
                        None,
                    )
                })?;
                opaque_entity_type(parameters.iter().copied(), &mut imports)?
            }
            EntityKeyword::Struct | EntityKeyword::Enum => {
                TypeScriptType::Keyword(TypeScriptKeyword::Void)
            }
        };
        declarations.push(DeclarationOverload {
            header: format!("{keyword} {name}"),
            returns,
        });
        ().wrap_ok::<Diagnostic>()
    })?;
    declarations.sort_by(|a, b| overload_order(a.header.as_str(), b.header.as_str()));
    let loadables = loadable_literals(db, client)
        .iter()
        .map(|text| {
            LoadableOverload {
                text: text.dereference(),
                returns: imports.loadable_type(loadable_hash(text.dereference()))?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let file = GeneratedModule::Iso;
    let items = declarations
        .into_iter()
        .map(Overload::Declaration)
        .chain(loadables.into_iter().map(Overload::Loadable))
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
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

enum Overload {
    Declaration(DeclarationOverload),
    Loadable(LoadableOverload),
}

/// `iso<T>(literal: T & MatchesWhitespaceAndString<'<header>', T>)`
struct DeclarationOverload {
    header: String,
    returns: TypeScriptType,
}

/// ``iso<T>(literal: T & MatchesExactString<`<text>`, T>)``
struct LoadableOverload {
    text: LoadableText,
    returns: TypeScriptType,
}

impl Overload {
    fn signature(self, imports: &mut ModuleImports) -> Result<FunctionSignature, IdentifierError> {
        let (matches, text, returns) = match self {
            Self::Declaration(DeclarationOverload { header, returns }) => (
                RuntimeTypeName::MatchesWhitespaceAndString,
                TypeScriptType::StringLiteral(header),
                returns,
            ),
            Self::Loadable(LoadableOverload { text, returns }) => (
                RuntimeTypeName::MatchesExactString,
                TypeScriptType::TemplateLiteral(text.lookup().to_owned()),
                returns,
            ),
        };
        let literal = imports.identifier(LocalName::Generated(LITERAL_TYPE_PARAM))?;
        let matches = imports
            .generic_runtime_type(matches, vec![text, TypeScriptType::reference(literal)])?;
        FunctionSignature {
            name: imports.identifier(LocalName::Generated(ISO))?,
            type_params: TypeParam::unconstrained(literal).wrap_vec(),
            params: TypedName {
                name: imports.identifier(LocalName::Generated("literal"))?,
                type_: TypeScriptType::Intersection(vec![
                    TypeScriptType::reference(literal),
                    matches,
                ]),
            }
            .wrap_vec(),
            return_type: returns,
        }
        .wrap_ok()
    }
}

fn field_overload(
    key: SelectableKey,
    param: TypeScriptType,
    type_params: Vec<TypeParam>,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&IsoType>,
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
            let ty = imports.iso_type(TypeOwner::Field(key), target)?;
            let record = if matches!(target, IsoType::Entity(entity) if opaque_application(entity, entities).is_some())
            {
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

/// `Entity`, or `GenericEntity<readonly [equalT: Equal<unknown>]>` for an
/// entity with the type parameter `T`.
fn opaque_entity_type(
    parameters: impl ExactSizeIterator<Item = TypeParameterName>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    if parameters.len() == 0 {
        return imports.runtime_type(RuntimeTypeName::Entity);
    }
    let unknown = TypeScriptType::Keyword(TypeScriptKeyword::Unknown);
    let equal = imports.generic_runtime_type(RuntimeTypeName::Equal, unknown.wrap_vec())?;
    let equals = parameters
        .map(|parameter| {
            TupleMember {
                label: Identifier::try_from(equal_parameter_name(parameter))?,
                type_: equal.clone(),
            }
            .wrap_ok()
        })
        .collect::<Result<_, IdentifierError>>()?;
    imports.generic_runtime_type(
        RuntimeTypeName::GenericEntity,
        TypeScriptType::Tuple(equals).wrap_vec(),
    )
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
