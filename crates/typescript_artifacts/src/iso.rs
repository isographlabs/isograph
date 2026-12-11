use std::cmp::Ordering;
use std::collections::BTreeSet;

use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredField, DeclaredFieldTarget, SelectableDeclarationDirectiveSet,
};
use prelude::Postfix;

use common_lang_types::ConstExportName;

use crate::ArtifactError;
use crate::module::{
    FunctionSignature, Import, ImportKind, ImportSpecifier, ThrowingFunction, TypeParam,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName, sorted_group,
};
use crate::names::{
    ENTRYPOINT, PARAM_TYPE, RUNTIME, artifact_from_artifact_folder, entity_alias,
    entrypoint_import_name, param_type_name,
};
use crate::project::Project;

const ISO_TS: &str = "iso.ts";
const ISO: &str = "iso";
const LITERAL_TYPE_PARAM: &str = "T";

const ENTITY: &str = "Entity";
const MATCHES_WHITESPACE_AND_STRING: &str = "MatchesWhitespaceAndString";
const IDENTITY_WITH_INPUT: &str = "IdentityWithInput";
const DISPOSABLE_IDENTITY_WITH_INPUT: &str = "DisposableIdentityWithInput";
const IDENTITY_WITH_INPUT_TO: &str = "IdentityWithInputTo";
const DISPOSABLE_IDENTITY_WITH_INPUT_TO: &str = "DisposableIdentityWithInputTo";

const UNEXPECTED_INVOCATION: &str = "iso: Unexpected invocation at runtime. Either the Babel \
    transform was not set up, or it failed to identify this call site. Make sure it is being \
    used verbatim as `iso`.";

/// `iso.ts`: one overload of `iso` per `entity` literal, `field` literal and entrypoint, and
/// the implementation, which throws.
pub(crate) fn iso_module(project: &Project<'_>) -> Result<TypeScriptModule, ArtifactError> {
    let declarations = project.declarations;
    let field_overloads = declarations
        .fields
        .iter()
        .map(|field| {
            let (identity, returns) = field_return_type(project, field)?;
            (
                identity,
                Overload {
                    literal: format!("field {}.{}", field.key.entity, field.key.selectable),
                    returns,
                },
            )
                .wrap_ok()
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let entity_overloads = declarations.entities.iter().map(|entity| Overload {
        literal: format!("entity {}", entity.name),
        returns: TypeScriptType::reference(ENTITY),
    });
    let entrypoint_overloads = declarations.entrypoints.iter().map(|entrypoint| Overload {
        literal: format!(
            "entrypoint {}.{}",
            entrypoint.field.entity, entrypoint.field.selectable
        ),
        returns: TypeScriptType::typeof_query(
            entrypoint_import_name(entrypoint.field).as_str(),
            &[],
            Vec::new(),
        ),
    });
    let runtime_names: BTreeSet<&str> = declarations
        .entities
        .first()
        .map(|_| ENTITY)
        .into_iter()
        .chain(field_overloads.iter().map(|(identity, _)| *identity))
        .collect();
    let mut overloads: Vec<Overload> = entity_overloads
        .chain(entrypoint_overloads)
        .chain(field_overloads.into_iter().map(|(_, overload)| overload))
        .collect();
    overloads.sort_by(|a, b| overload_order(a.literal.as_str(), b.literal.as_str()));
    let runtime_names: BTreeSet<&str> = overloads
        .first()
        .map(|_| MATCHES_WHITESPACE_AND_STRING)
        .into_iter()
        .chain(runtime_names)
        .collect();

    let runtime_import = (!runtime_names.is_empty()).then(|| {
        Import::named(
            ImportKind::Type,
            runtime_names
                .into_iter()
                .map(ImportSpecifier::plain)
                .collect(),
            RUNTIME.to_owned(),
        )
    });
    let target_imports = Import::named_by_module(
        ImportKind::Type,
        declarations
            .fields
            .iter()
            .filter_map(|field| match field.target {
                DeclaredFieldTarget::Opaque => None,
                DeclaredFieldTarget::To(target) => target.wrap_some(),
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|target| {
                let entity = project.entity(target)?;
                (
                    project.source_from_artifact_folder(entity.path),
                    ImportSpecifier::renamed(entity.context.lookup(), entity_alias(entity.name)),
                )
                    .wrap_ok()
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?,
    );
    let entrypoint_imports = declarations
        .entrypoints
        .iter()
        .map(|entrypoint| {
            Import::default_binding(
                ImportKind::Type,
                entrypoint_import_name(entrypoint.field),
                artifact_from_artifact_folder(entrypoint.field, ENTRYPOINT),
            )
        })
        .collect();
    let param_imports = declarations
        .fields
        .iter()
        .map(|field| {
            Import::named(
                ImportKind::Type,
                ImportSpecifier::plain(param_type_name(field.key).as_str()).wrap_vec(),
                artifact_from_artifact_folder(field.key, PARAM_TYPE),
            )
        })
        .collect();

    TypeScriptModule {
        path: ArtifactPath(ISO_TS.to_owned()),
        imports: [
            runtime_import.into_iter().collect(),
            sorted_group(target_imports),
            sorted_group(entrypoint_imports),
            sorted_group(param_imports),
        ]
        .concat(),
        items: overloads
            .into_iter()
            .map(|overload| TypeScriptItem::ExportedFunctionOverload(overload.signature()))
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
            .collect(),
    }
    .wrap_ok()
}

/// One overload of `iso`: the literal it accepts and what it returns.
struct Overload {
    literal: String,
    returns: TypeScriptType,
}

impl Overload {
    /// `iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>): <returns>`
    fn signature(self) -> FunctionSignature {
        let literal_type = || TypeScriptType::reference(LITERAL_TYPE_PARAM);
        FunctionSignature {
            name: ISO.to_owned(),
            type_params: TypeParam(LITERAL_TYPE_PARAM.to_owned()).wrap_vec(),
            params: TypedName {
                name: "literal".to_owned(),
                type_: TypeScriptType::Intersection(vec![
                    literal_type(),
                    TypeScriptType::generic(
                        MATCHES_WHITESPACE_AND_STRING,
                        vec![TypeScriptType::StringLiteral(self.literal), literal_type()],
                    ),
                ]),
            }
            .wrap_vec(),
            return_type: self.returns,
        }
    }
}

/// The runtime type a field's overload returns, and the return type itself.
fn field_return_type(
    project: &Project<'_>,
    field: &DeclaredField<ConstExportName>,
) -> Result<(&'static str, TypeScriptType), ArtifactError> {
    let param = TypeScriptType::reference(param_type_name(field.key).as_str());
    let identity = match (field.target, field.directive_set) {
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            IDENTITY_WITH_INPUT
        }
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            DISPOSABLE_IDENTITY_WITH_INPUT
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            IDENTITY_WITH_INPUT_TO
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            DISPOSABLE_IDENTITY_WITH_INPUT_TO
        }
    };
    let args = match field.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => vec![
            param,
            TypeScriptType::typeof_query(
                entity_alias(project.entity(target)?.name).as_str(),
                &[],
                Vec::new(),
            ),
        ],
    };
    (identity, TypeScriptType::generic(identity, args)).wrap_ok()
}

/// Upstream's `sort_field_name` on the whole literal text: when one text starts with the other,
/// the longer is first; otherwise byte order. `MatchesWhitespaceAndString<'field User.bestFriend',
/// T>` accepts a literal that starts with `field User.bestFriend`, so `field User.bestFriendId` is
/// tried first.
fn overload_order(a: &str, b: &str) -> Ordering {
    if a.starts_with(b) || b.starts_with(a) {
        b.len().cmp(&a.len())
    } else {
        a.cmp(b)
    }
}
