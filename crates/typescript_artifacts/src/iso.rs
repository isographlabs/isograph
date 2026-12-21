use std::cmp::Ordering;
use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName};
use iso_types::{EntityType, IsoType};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names, declared_field_keys,
    entrypoint_keys, field_directive_set, field_target,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName};
use crate::module::{
    ConditionalType, FunctionSignature, ThrowingFunction, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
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
    let fields = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let target = field_target(db, client, key.entity, key.selectable).clone_err()?;
            let directives = field_directive_set(
                db,
                client,
                EntityNameAndSelectableName {
                    parent_entity_name: key.entity,
                    selectable_name: key.selectable,
                },
            )
            .clone_err()?;
            field_overload(
                key.dereference(),
                directives.dereference(),
                target.as_ref(),
                &mut imports,
            )
            .map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let mut overloads = Vec::new();
    let entities = declared_entity_names(db, client);
    entities
        .iter()
        .try_for_each(|(name, keyword)| {
            entity_overload(name.dereference(), keyword.dereference(), &mut imports)
                .map(|overload| overloads.push(overload))
        })
        .map_err(Diagnostic::from)?;
    overloads.extend(
        entrypoint_keys(db, client)
            .iter()
            .map(|entrypoint| entrypoint_overload(entrypoint.dereference(), &mut imports))
            .collect::<Result<Vec<_>, IdentifierError>>()?,
    );
    let path = ArtifactPath::try_from(ISO_TS.to_owned())?;
    if !fields.is_empty() {
        imports.identifier(LocalName::Generated(LITERAL_TYPE_PARAM))?;
        imports.identifier(LocalName::Generated("literal"))?;
        imports.runtime_type_identifier(RuntimeTypeName::MatchesWhitespaceAndString)?;
        fields.into_iter().try_for_each(|field| {
            field
                .finish(&mut imports, entities.reference())
                .map(|overload| overloads.push(overload))
        })?;
    }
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

struct FieldOverload<'a> {
    key: SelectableKey,
    identity: Identifier,
    param: TypeScriptType,
    target: Option<&'a EntityType>,
}

fn field_overload<'a>(
    key: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&'a EntityType>,
    imports: &mut ModuleImports,
) -> Result<FieldOverload<'a>, IdentifierError> {
    let identity = match (target, directive_set) {
        (None, SelectableDeclarationDirectiveSet::None(_)) => RuntimeTypeName::IdentityWithInput,
        (None, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInput
        }
        (Some(_), SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInputTo
        }
        (Some(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInputTo
        }
    };
    FieldOverload {
        key,
        identity: imports.runtime_type_identifier(identity)?,
        param: imports.param_type(key)?,
        target,
    }
    .wrap_ok()
}

impl FieldOverload<'_> {
    fn finish(
        self,
        imports: &mut ModuleImports,
        entities: &BTreeMap<EntityName, EntityKeyword>,
    ) -> Result<Overload, IdentifierError> {
        let target = self
            .target
            .map(|target| {
                let ty = imports.iso_type(target)?;
                if opaque_application(target, entities).is_none() {
                    return ty.wrap_ok::<IdentifierError>();
                }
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
                .wrap_ok()
            })
            .transpose()?;
        let args = std::iter::once(self.param).chain(target).collect();
        Overload {
            literal: format!("field {}.{}", self.key.entity, self.key.selectable),
            returns: TypeScriptType::generic(self.identity, args),
        }
        .wrap_ok()
    }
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

fn entrypoint_overload(
    entrypoint: SelectableKey,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("entrypoint {}.{}", entrypoint.entity, entrypoint.selectable),
        returns: imports.entrypoint_type(entrypoint)?,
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
