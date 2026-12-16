use std::cmp::Ordering;

use common_lang_types::{DiagnosticResult, EntityName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, DeclaredField, DeclaredFieldTarget, HostLanguage,
    IsographDb, SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names,
    declared_field, declared_field_keys, entrypoint_keys,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::imports::{ModuleImports, RuntimeTypeName};
use crate::module::{
    FunctionSignature, ThrowingFunction, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType, TypedName,
};
use crate::{TypeScriptLiteralContext, printed};

const ISO_TS: &str = "iso.ts";
const ISO: &str = "iso";
const LITERAL_TYPE_PARAM: &str = "T";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

/// `iso.ts`.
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

/// Builds the module `iso.ts`. The module declares one overload of `iso` for each `entity`
/// literal, `field` literal and entrypoint, followed by an implementation that throws.
pub(crate) fn iso_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let mut overloads = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let declared = declared_field(db, client, key.entity, key.selectable).clone_err()?;
            field_overload(key.dereference(), declared, &mut imports).wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    overloads.extend(
        declared_entity_names(db, client)
            .iter()
            .map(|entity| entity_overload(entity.dereference(), &mut imports)),
    );
    overloads.extend(
        entrypoint_keys(db, client)
            .iter()
            .map(|entrypoint| entrypoint_overload(entrypoint.dereference(), &mut imports)),
    );
    overloads.sort_by(|a, b| overload_order(a.literal.as_str(), b.literal.as_str()));
    let items = overloads
        .into_iter()
        .map(|overload| TypeScriptItem::ExportedFunctionOverload(overload.signature(&mut imports)))
        .chain(std::iter::once(TypeScriptItem::ExportedThrowingFunction(
            ThrowingFunction {
                signature: FunctionSignature {
                    name: ISO.to_owned(),
                    type_params: Vec::new(),
                    params: TypedName {
                        name: "_literal".to_owned(),
                        type_: TypeScriptType::Keyword(TypeScriptKeyword::String),
                    }
                    .wrap_vec(),
                    return_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                },
                message: UNEXPECTED_INVOCATION.to_owned(),
            },
        )))
        .collect::<Vec<_>>();
    let path = ArtifactPath(ISO_TS.to_owned());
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
    /// `iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>): <returns>`
    fn signature(self, imports: &mut ModuleImports) -> FunctionSignature {
        let literal_type = || TypeScriptType::reference(LITERAL_TYPE_PARAM);
        FunctionSignature {
            name: ISO.to_owned(),
            type_params: TypeParam(LITERAL_TYPE_PARAM.to_owned()).wrap_vec(),
            params: TypedName {
                name: "literal".to_owned(),
                type_: TypeScriptType::Intersection(vec![
                    literal_type(),
                    imports.generic_runtime_type(
                        RuntimeTypeName::MatchesWhitespaceAndString,
                        vec![TypeScriptType::StringLiteral(self.literal), literal_type()],
                    ),
                ]),
            }
            .wrap_vec(),
            return_type: self.returns,
        }
    }
}

fn field_overload(
    key: SelectableKey,
    declared: &DeclaredField,
    imports: &mut ModuleImports,
) -> Overload {
    let identity = match (declared.target, declared.directive_set) {
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInput
        }
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInput
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInputTo
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInputTo
        }
    };
    let param = imports.param_type(key);
    let args = match declared.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => vec![param, imports.entity_type(target)],
    };
    Overload {
        literal: format!("field {}.{}", key.entity, key.selectable),
        returns: imports.generic_runtime_type(identity, args),
    }
}

fn entity_overload(entity: EntityName, imports: &mut ModuleImports) -> Overload {
    Overload {
        literal: format!("entity {entity}"),
        returns: imports.runtime_type(RuntimeTypeName::Entity),
    }
}

fn entrypoint_overload(entrypoint: SelectableKey, imports: &mut ModuleImports) -> Overload {
    Overload {
        literal: format!("entrypoint {}.{}", entrypoint.entity, entrypoint.selectable),
        returns: imports.entrypoint_type(entrypoint),
    }
}

/// Orders literal texts as upstream's `sort_field_name` does. When one text starts with the
/// other, the longer text comes first. Otherwise the texts are in byte order.
/// `MatchesWhitespaceAndString<'field User.bestFriend', T>` accepts any literal that starts with
/// `field User.bestFriend`, so the overload for `field User.bestFriendId` must come first.
fn overload_order(a: &str, b: &str) -> Ordering {
    if a.starts_with(b) || b.starts_with(a) {
        b.len().cmp(&a.len())
    } else {
        a.cmp(b)
    }
}
