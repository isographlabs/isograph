use std::cmp::Ordering;
use std::collections::BTreeMap;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName, VariableName,
};
use intern::Lookup;
use iso_types::{EntityType, IsoType};
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, EntityKeyword, HostLanguage,
    IsographDb, ReaderSelection, ReaderSelectionSet, SelectableDeclarationDirectiveSet,
    SelectableKey, declared_entity_names, declared_field_keys, entrypoint_keys,
    field_argument_names, field_directive_set, field_target, selectable_reader_selection_set,
    selection_set_target,
};
use isograph_parser::Boolean;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeTypeName};
use crate::iso_type::{WrapperForm, wrapper_form};
use crate::module::{
    BooleanLiteral, ConditionalType, FunctionSignature, IndexedAccess, MemberKey, ThrowingFunction,
    TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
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
            let mut mismatches = Vec::new();
            if let Some(selection_set) =
                selectable_reader_selection_set(db, client, key.entity, key.selectable)
                    .clone_err()?
            {
                push_argument_mismatches(
                    db,
                    client,
                    key.entity,
                    selection_set,
                    &mut imports,
                    &mut mismatches,
                )?;
            }
            field_overload(
                key.dereference(),
                directives.dereference(),
                target.as_ref(),
                mismatches,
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
    checked: Option<(Identifier, Vec<TypeScriptType>)>,
}

/// `mismatches` holds one `ArgumentMismatch` for each argument in the
/// declaration selection set of the field that is not a variable. When it
/// holds one, the overload returns `CheckedArguments<<identity>, <mismatches>>`.
fn field_overload<'a>(
    key: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&'a EntityType>,
    mismatches: Vec<TypeScriptType>,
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
        checked: if mismatches.is_empty() {
            None
        } else {
            (
                imports.runtime_type_identifier(RuntimeTypeName::CheckedArguments)?,
                mismatches,
            )
                .wrap_some()
        },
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
        let identity = TypeScriptType::generic(self.identity, args);
        let returns = match self.checked {
            None => identity,
            Some((check, mismatches)) => {
                TypeScriptType::generic(check, vec![identity, TypeScriptType::Union(mismatches)])
            }
        };
        Overload {
            literal: format!("field {}.{}", self.key.entity, self.key.selectable),
            returns,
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

/// Pushes `ArgumentMismatch<<argument>, <parameter>, <message>>` for each
/// argument that is not a variable, of each selection of `selection_set`, a
/// selection set on `entity`, at any depth. `<argument>` is the type of the
/// value, with `never` for a nested variable, which
/// every type accepts. `<parameter>` is the type of the parameter that the
/// argument fills.
fn push_argument_mismatches<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selection_set: &ReaderSelectionSet<VariableName>,
    imports: &mut ModuleImports,
    mismatches: &mut Vec<TypeScriptType>,
) -> DiagnosticResult<()> {
    selection_set.0.values().try_for_each(|selection| {
        let selected = SelectableKey {
            entity,
            selectable: selection.name,
        };
        if selection
            .arguments
            .iter()
            .any(|argument| !matches!(argument, ArgumentValue::Variable(_)))
        {
            let names = field_argument_names(db, client, entity, selection.name).clone_err()?;
            selection
                .arguments
                .iter()
                .zip(names.iter())
                .enumerate()
                .filter(|(_, (argument, _))| !matches!(argument, ArgumentValue::Variable(_)))
                .try_for_each(|(position, (argument, name))| {
                    let mut message = String::new();
                    write_selection(selection, &mut message);
                    message.push_str(": ");
                    write_value(argument, &mut message);
                    message.push_str(" does not fit ");
                    message.push_str(name.lookup());
                    let parameter = TypeScriptType::IndexedAccess(
                        IndexedAccess {
                            object: imports.parameters_type(selected)?,
                            index: position,
                        }
                        .boxed(),
                    );
                    mismatches.push(imports.generic_runtime_type(
                        RuntimeTypeName::ArgumentMismatch,
                        vec![
                            argument_type(argument)?,
                            parameter,
                            TypeScriptType::StringLiteral(message),
                        ],
                    )?);
                    ().wrap_ok::<IdentifierError>()
                })?;
        }
        if let Some(nested) = selection.selection_set.as_ref() {
            let target = selection_set_target(db, client, entity, selection.name)
                .clone_err()?
                .dereference();
            push_argument_mismatches(db, client, target, nested, imports, mismatches)?;
        }
        ().wrap_ok()
    })
}

fn argument_type(
    value: &ArgumentValue<VariableName>,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    let kind = |name| (MemberKey::Kind, TypeScriptType::StringLiteral(name));
    let payload = |value| {
        let key = MemberKey::Named(PropertyName::try_from("value")?);
        argument_type(value).map(|ty| (key, ty))
    };
    match value {
        ArgumentValue::Variable(_) => TypeScriptType::Keyword(TypeScriptKeyword::Never),
        ArgumentValue::String(string) => TypeScriptType::StringLiteral(string.lookup().to_owned()),
        ArgumentValue::Number(number) => TypeScriptType::NumberLiteral(number.dereference()),
        ArgumentValue::Boolean(Boolean::True) => {
            TypeScriptType::BooleanLiteral(BooleanLiteral::True)
        }
        ArgumentValue::Boolean(Boolean::False) => {
            TypeScriptType::BooleanLiteral(BooleanLiteral::False)
        }
        ArgumentValue::Object(entries) => {
            return entries
                .iter()
                .map(|(key, entry)| {
                    (
                        MemberKey::Named(PropertyName::try_from(key.lookup())?),
                        argument_type(entry)?,
                    )
                        .wrap_ok()
                })
                .collect::<Result<_, _>>()
                .map(TypeScriptType::Object);
        }
        ArgumentValue::List(items) => {
            return items
                .iter()
                .map(argument_type)
                .collect::<Result<_, _>>()
                .map(TypeScriptType::UnlabelledTuple);
        }
        ArgumentValue::Wrapper(wrapper) => match wrapper_form(wrapper.declared_payload.reference())
        {
            WrapperForm::BrandedPrimitive => return argument_type(wrapper.payload.reference()),
            WrapperForm::KindAndValue => TypeScriptType::Object(BTreeMap::from([
                kind(wrapper.entity.to_string()),
                payload(wrapper.payload.reference())?,
            ])),
        },
        ArgumentValue::Variant(variant) => {
            let tag = format!("{}.{}", variant.entity, variant.variant);
            let mut members = BTreeMap::from([kind(tag)]);
            if let Some(value) = variant.payload.as_ref() {
                let (key, ty) = payload(value)?;
                members.insert(key, ty);
            }
            TypeScriptType::Object(members)
        }
    }
    .wrap_ok()
}

/// `<name>(<argument>, ...)`, or `<name>` without arguments.
fn write_selection(selection: &ReaderSelection<VariableName>, out: &mut String) {
    out.push_str(selection.name.lookup());
    if selection.arguments.is_empty() {
        return;
    }
    out.push('(');
    write_separated(selection.arguments.iter(), out, write_value);
    out.push(')');
}

/// The value as an iso literal writes it.
fn write_value(value: &ArgumentValue<VariableName>, out: &mut String) {
    match value {
        ArgumentValue::Variable(name) => out.push_str(name.lookup()),
        ArgumentValue::String(string) => {
            out.push('"');
            out.push_str(string.lookup());
            out.push('"');
        }
        ArgumentValue::Number(number) => out.push_str(number.lookup()),
        ArgumentValue::Boolean(Boolean::True) => out.push_str("true"),
        ArgumentValue::Boolean(Boolean::False) => out.push_str("false"),
        ArgumentValue::Object(entries) => {
            if entries.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{ ");
            write_separated(entries.iter(), out, |(key, entry), out| {
                out.push_str(key.lookup());
                out.push_str(": ");
                write_value(entry, out);
            });
            out.push_str(" }");
        }
        ArgumentValue::List(items) => {
            out.push('[');
            write_separated(items.iter(), out, write_value);
            out.push(']');
        }
        ArgumentValue::Wrapper(wrapper) => {
            out.push_str(wrapper.entity.lookup());
            out.push('(');
            write_value(wrapper.payload.reference(), out);
            out.push(')');
        }
        ArgumentValue::Variant(variant) => {
            out.push_str(variant.entity.lookup());
            out.push('.');
            out.push_str(variant.variant.lookup());
            if let Some(payload) = variant.payload.as_ref() {
                out.push('(');
                write_value(payload, out);
                out.push(')');
            }
        }
    }
}

fn write_separated<T>(
    items: impl Iterator<Item = T>,
    out: &mut String,
    mut write: impl FnMut(T, &mut String),
) {
    items.enumerate().for_each(|(index, item)| {
        if index > 0 {
            out.push_str(", ");
        }
        write(item, out);
    });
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
