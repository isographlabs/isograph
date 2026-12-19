use std::cmp::Ordering;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, EntrypointKey, HostLanguage,
    IsographDb, SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names,
    declared_field, declared_field_keys, declared_iso_field, entity_keyword, entrypoint_keys,
    field_declaration, field_declaration_diagnostic, iso_declarations,
};
use isograph_parser::canonical_header;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError};
use crate::imports::{ModuleImports, RuntimeTypeName};
use crate::module::{
    FunctionSignature, FunctionType, ThrowingFunction, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::entrypoint_folder;
use crate::output_type::field_type_parameters;
use crate::{TypeScriptLiteralContext, printed};

const ISO_TS: &str = "iso.ts";
const ISO: &str = "iso";
const LITERAL_TYPE_PARAM: &str = "T";
const FIELD_TYPE_PARAM: &str = "F";
const FIELD: &str = "field";
const INPUT: &str = "input";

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
    let mut overloads = declared_field_keys(db, client)
        .iter()
        .map(|key| {
            let declared = declared_field(db, client, key.dereference()).clone_err()?;
            let declaration = field_declaration(db, client, key.dereference())
                .as_ref()
                .ok_or_else(|| field_declaration_diagnostic(key.dereference()))?;
            let field = declared_iso_field(db, client, key.dereference())?;
            let record = field
                .to()
                .map(|to| {
                    imports.iso_type(
                        iso_declarations(db, client)
                            .validated
                            .declarations
                            .reference(),
                        to,
                    )
                })
                .transpose()?;
            field_overload(
                key.dereference(),
                canonical_header(declaration.declaration.reference()),
                FieldShape {
                    directive_set: declared.directive_set,
                    record,
                    type_parameters: field_type_parameters(field)?,
                },
                &mut imports,
            )
            .map_err(Diagnostic::from)
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    overloads.extend(
        declared_entity_names(db, client)
            .iter()
            .map(|entity| {
                let keyword = entity_keyword(db, client, entity.dereference())
                    .clone_err()?
                    .dereference();
                entity_overload(entity.dereference(), keyword, &mut imports)
                    .map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<Vec<_>>>()?,
    );
    overloads.extend(
        entrypoint_keys(db, client)
            .iter()
            .map(|entrypoint| entrypoint_overload(db, client, entrypoint, &mut imports))
            .collect::<DiagnosticResult<Vec<_>>>()?,
    );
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
                    name: Identifier::try_from(ISO)?,
                    type_params: Vec::new(),
                    params: TypedName {
                        name: Identifier::try_from("_literal")?,
                        type_: TypeScriptType::Keyword(TypeScriptKeyword::String),
                    }
                    .wrap_vec(),
                    return_type: TypeScriptType::Keyword(TypeScriptKeyword::Never),
                },
                message: UNEXPECTED_INVOCATION.to_owned(),
            })
            .wrap_ok(),
        ))
        .collect::<Result<Vec<_>, IdentifierError>>()?;
    let path = ArtifactPath::try_from(ISO_TS.to_owned())?;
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
        let literal_type_param = Identifier::try_from(LITERAL_TYPE_PARAM)?;
        let literal_type = || TypeScriptType::reference(literal_type_param.clone());
        FunctionSignature {
            name: Identifier::try_from(ISO)?,
            type_params: TypeParam::plain(literal_type_param.clone()).wrap_vec(),
            params: TypedName {
                name: Identifier::try_from("literal")?,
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

/// What the overload of a field depends on besides its key and its header.
struct FieldShape {
    directive_set: SelectableDeclarationDirectiveSet,
    /// The type after `to`, and `None` for a field declared without `to`.
    record: Option<TypeScriptType>,
    type_parameters: Vec<Identifier>,
}

/// `header` is the canonical header of the field's declaration. A field
/// declared without `to` and without type parameters returns
/// `IdentityWithInput` or `DisposableIdentityWithInput`. Any other field
/// returns `<F extends <type parameters>(input: param) => returned>(field: F)
/// => F`, where `returned` is the `ConstructedField` of the type after `to`,
/// or `unknown` without `to`, in an `ItemCleanupPair` for a field declared
/// `@disposable`.
fn field_overload(
    key: SelectableKey,
    header: String,
    shape: FieldShape,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    let param = imports.param_type(
        key,
        shape
            .type_parameters
            .iter()
            .cloned()
            .map(TypeScriptType::reference)
            .collect(),
    )?;
    let returns = match (shape.record, shape.type_parameters.is_empty()) {
        (None, true) => match shape.directive_set {
            SelectableDeclarationDirectiveSet::None(_) => imports
                .generic_runtime_type(RuntimeTypeName::IdentityWithInput, param.wrap_vec())?,
            SelectableDeclarationDirectiveSet::Disposable(_) => imports.generic_runtime_type(
                RuntimeTypeName::DisposableIdentityWithInput,
                param.wrap_vec(),
            )?,
        },
        (record, _) => {
            let value = match record {
                None => TypeScriptType::Keyword(TypeScriptKeyword::Unknown),
                Some(record) => imports
                    .generic_runtime_type(RuntimeTypeName::ConstructedField, record.wrap_vec())?,
            };
            let returned = match shape.directive_set {
                SelectableDeclarationDirectiveSet::None(_) => value,
                SelectableDeclarationDirectiveSet::Disposable(_) => {
                    imports.item_cleanup_pair(value)?
                }
            };
            identity_of(FunctionType {
                type_params: shape
                    .type_parameters
                    .into_iter()
                    .map(TypeParam::plain)
                    .collect(),
                params: TypedName {
                    name: Identifier::try_from(INPUT)?,
                    type_: param,
                }
                .wrap_vec(),
                return_type: returned,
            })?
        }
    };
    Overload {
        literal: header,
        returns,
    }
    .wrap_ok()
}

/// `<F extends function>(field: F) => F`
fn identity_of(function: FunctionType) -> Result<TypeScriptType, IdentifierError> {
    let field_type = Identifier::try_from(FIELD_TYPE_PARAM)?;
    TypeScriptType::Function(
        FunctionType {
            type_params: TypeParam {
                name: field_type.clone(),
                constraint: TypeScriptType::Function(function.boxed()).wrap_some(),
            }
            .wrap_vec(),
            params: TypedName {
                name: Identifier::try_from(FIELD)?,
                type_: TypeScriptType::reference(field_type.clone()),
            }
            .wrap_vec(),
            return_type: TypeScriptType::reference(field_type),
        }
        .boxed(),
    )
    .wrap_ok()
}

/// A `struct` or `enum` literal is a statement, so its overload returns
/// `void`.
fn entity_overload(
    entity: EntityName,
    keyword: EntityKeyword,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("{keyword} {entity}"),
        returns: match keyword {
            EntityKeyword::Entity => imports.runtime_type(RuntimeTypeName::Entity)?,
            EntityKeyword::Struct | EntityKeyword::Enum => {
                TypeScriptType::Keyword(TypeScriptKeyword::Void)
            }
        },
    }
    .wrap_ok()
}

/// The literal is `entrypoint <record>.<name><type arguments>`, with the
/// field's own type arguments.
fn entrypoint_overload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: &EntrypointKey,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Overload>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let own_type_arguments = entrypoint
        .type_arguments
        .iter()
        .skip(
            declared_iso_field(db, client, entrypoint.field)?
                .parent_type_parameters()
                .len(),
        )
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    Overload {
        literal: format!(
            "entrypoint {}.{}{}",
            entrypoint.record,
            entrypoint.field.selectable,
            if own_type_arguments.is_empty() {
                String::new()
            } else {
                format!("<{}>", own_type_arguments.join(", "))
            }
        ),
        returns: imports.entrypoint_type(entrypoint_folder(db, client, entrypoint)?)?,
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
