use std::cmp::Ordering;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, EntityKeyword, HostLanguage, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names, declared_field,
    declared_field_keys, declared_iso_field, entity_keyword, entrypoint_keys, field_declaration,
    field_declaration_diagnostic, iso_declarations,
};
use isograph_parser::canonical_header;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError};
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
            let record = declared_iso_field(db, client, key.dereference())?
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
                declared.directive_set,
                record,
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
            .map(|entrypoint| entrypoint_overload(entrypoint.dereference(), &mut imports))
            .collect::<Result<Vec<_>, IdentifierError>>()?,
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
            type_params: TypeParam(literal_type_param.clone()).wrap_vec(),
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

/// `header` is the canonical header of the field's declaration. `record` is
/// the type after `to`, and `None` for a field declared without `to`.
fn field_overload(
    key: SelectableKey,
    header: String,
    directive_set: SelectableDeclarationDirectiveSet,
    record: Option<TypeScriptType>,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    let identity = match (record.as_ref(), directive_set) {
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
    let param = imports.param_type(key)?;
    let args = std::iter::once(param).chain(record).collect();
    Overload {
        literal: header,
        returns: imports.generic_runtime_type(identity, args)?,
    }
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
