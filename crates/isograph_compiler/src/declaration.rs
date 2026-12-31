use std::borrow::Borrow;
use std::collections::BTreeSet;

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, VariantName};
use indexmap::{IndexSet, set::Slice};
use intern::Lookup;
use iso_types::{EntityType, IsoType, NamedEntity, Payload, Shape, TypeParameterName};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, TypeAnnotation, TypeArgumentList, TypeParameterList,
    TypeParameterNameWrapper, WrappedType, complete, every_item, items_that_parsed,
};
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan};

use crate::directive_set::{Directive, directive_named, readonly_directive_of};
use crate::entity_definition::{
    entity_body, entity_is_defined, every_type_parameter_parsed, named_type_head,
    named_type_parameters, record_key_type, variant_payload, wrapper_payload,
};
use crate::plugin::{check_plugin_entity, plugin_config_has_error};
use crate::resolve_selection::TypeArguments;
use crate::schema::unknown_entity_diagnostic;
use crate::validation::{DirectiveTarget, check_directives};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralSpan};

pub(crate) fn unknown_entity_message(name: EntityName) -> String {
    format!("Entity `{name}` is not defined.")
}

/// The error of a use of `name`, which is not defined. `None` when a plugin can
/// define it and has an error in the config, or when a plugin returned an error
/// for it that is reported elsewhere.
pub(crate) fn undefined_entity_message<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<String> {
    if let Err(message) = check_plugin_entity(db, client, name) {
        return message;
    }
    (!plugin_config_has_error(db))
        .to_option()
        .map(|()| unknown_entity_message(name))
}

/// The entity with the type of each member.
pub fn entity_host_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<NamedEntity> {
    let body = entity_body(db, client, name)
        .as_ref()
        .ok_or_else(|| unknown_entity_diagnostic(name))?;
    let invalid = || Diagnostic::new(format!("The declaration of `{name}` has an error."), None);
    let type_parameters = named_type_parameters(db, client, name).ok_or_else(invalid)?;
    let declared = EntityType::declared(name, type_parameters);
    let shape = match body.as_ref().map_err(|_| invalid())? {
        ConstructorShape::Opaque => Shape::Opaque,
        ConstructorShape::Wrapper => {
            let payload = wrapper_payload(db, client, declared.reference());
            Shape::Struct(Payload::Wrapper(payload.map_err(|()| invalid())?))
        }
        ConstructorShape::Record(MemberNames::Complete(keys)) => {
            let keys = keys.keys().map(|key| {
                let ty = record_key_type(db, client, declared.reference(), key.dereference())?;
                (key.dereference(), ty).wrap_ok()
            });
            let keys = keys.collect::<Result<_, ()>>().map_err(|()| invalid())?;
            Shape::Struct(Payload::Record(keys))
        }
        ConstructorShape::Enum(MemberNames::Complete(variants)) => {
            let variants = variants.keys().map(|variant| {
                let payload =
                    variant_payload(db, client, declared.reference(), variant.dereference())?;
                (variant.dereference(), payload).wrap_ok()
            });
            let variants = variants.collect::<Result<_, ()>>();
            Shape::Enum(variants.map_err(|()| invalid())?)
        }
        ConstructorShape::Record(MemberNames::Incomplete(_))
        | ConstructorShape::Enum(MemberNames::Incomplete(_)) => return invalid().wrap_err(),
    };
    NamedEntity {
        type_parameters: type_parameters.to(),
        shape,
    }
    .wrap_ok()
}

pub(crate) fn resolve_wrapper<T>(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<T>,
) -> Option<T> {
    let items = every_item(wrapped.0.reference())?;
    let [item] = items.as_slice() else {
        return None;
    };
    resolve(item.item.0.reference())
}

/// The names in a list of type parameters, each once. `Err` has the names that
/// parsed when a part of the list did not.
pub(crate) type TypeParameterNames =
    Result<Box<Slice<TypeParameterName>>, Box<Slice<TypeParameterName>>>;

pub(crate) fn type_parameter_names(
    list: Option<Result<&TypeParameterList, ()>>,
) -> TypeParameterNames {
    let names = list
        .into_iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>()
        .into_boxed_slice();
    match list {
        None => names.wrap_ok(),
        Some(Ok(list)) if every_item(list.0.reference()).is_some() => names.wrap_ok(),
        Some(_) => names.wrap_err(),
    }
}

pub(crate) fn names_that_parsed(names: &TypeParameterNames) -> &Slice<TypeParameterName> {
    let (Ok(names) | Err(names)) = names;
    names
}

pub(crate) fn type_parameter_list<TList: Borrow<TypeParameterList>>(
    list: Option<&Result<WithSpan<TList>, ()>>,
) -> Option<Result<&TypeParameterList, ()>> {
    list.map(|list| {
        let list = list.as_ref().map_err(Postfix::dereference)?;
        Borrow::<TypeParameterList>::borrow(&list.item).wrap_ok()
    })
}

/// `false` when text that did not parse can declare a type parameter.
pub(crate) fn every_parameter_parsed(list: Option<Result<&TypeParameterList, ()>>) -> bool {
    list.is_none_or(|list| list.is_ok_and(|list| complete(list.0.reference()).is_some()))
}

fn type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    mut report: impl FnMut(Diagnostic<LiteralSpan>),
) -> IndexSet<TypeParameterName> {
    let mut parameters = IndexSet::new();
    declaration
        .type_parameters
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|parameter| {
            // The compiler or another tool can own a declaration with
            // `@readonly`, so the author cannot rename its parameters.
            if readonly_directive_of(declaration).is_some() {
                insert_type_parameter(&mut parameters, parameter.item.0, &mut |message| {
                    report(Diagnostic::new(message, LiteralSpan(parameter.location)));
                });
            } else {
                check_type_parameter(db, client, &mut parameters, parameter, &mut report);
            }
        });
    parameters
}

pub(crate) fn check_type_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: &mut IndexSet<TypeParameterName>,
    parameter: &WithSpan<TypeParameterNameWrapper>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    check_type_parameter_name(db, client, parameters, parameter.item.0, &mut |message| {
        report(Diagnostic::new(message, LiteralSpan(parameter.location)));
    });
}

pub(crate) fn check_type_parameter_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameters: &mut IndexSet<TypeParameterName>,
    name: TypeParameterName,
    report: &mut impl FnMut(String),
) {
    if insert_type_parameter(parameters, name, report).is_some()
        && entity_is_defined(db, client, name.unchecked_conversion()).dereference()
    {
        report(format!(
            "The type parameter `{name}` has the name of a type, so the name would refer to two types."
        ));
    }
}

/// `None` if `parameters` has the name already, which is an error.
fn insert_type_parameter(
    parameters: &mut IndexSet<TypeParameterName>,
    name: TypeParameterName,
    report: &mut impl FnMut(String),
) -> Option<()> {
    if let Some(message) = type_parameter_name_error(name) {
        report(message);
    }
    if parameters.insert(name) {
        return ().wrap_some();
    }
    report(format!(
        "The type parameter `{name}` is declared more than once."
    ));
    None
}

fn invalid_initial<T: Lookup + Copy>(name: T) -> Option<T> {
    (!name.lookup().starts_with(char::is_uppercase))
        .to_option()
        .map(|()| name)
}

pub fn entity_name_error(name: EntityName) -> Option<String> {
    invalid_initial(name)
        .map(|name| format!("The type name `{name}` must start with an uppercase letter."))
}

pub fn variant_name_error(name: VariantName) -> Option<String> {
    invalid_initial(name)
        .map(|name| format!("The variant name `{name}` must start with an uppercase letter."))
}

pub fn type_parameter_name_error(name: TypeParameterName) -> Option<String> {
    invalid_initial(name).map(|name| {
        format!("The type parameter name `{name}` must start with an uppercase letter.")
    })
}

pub(crate) fn declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
) -> Vec<Diagnostic<LiteralSpan>> {
    let mut errors = Vec::new();
    let name = declaration.name;
    if let Some(message) = entity_name_error(name.item.0) {
        errors.push(Diagnostic::new(message, LiteralSpan(name.location)));
    }
    let parameters = type_parameters(db, client, declaration, |error| errors.push(error));
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return errors;
    };
    let mut check_type = |annotation: &WithSpan<TypeAnnotation>,
                          errors: &mut Vec<Diagnostic<LiteralSpan>>| {
        let _ = resolve_type_with(
            db,
            client,
            parameters.as_slice(),
            annotation,
            &mut |error| errors.push(error),
        );
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => {
            check_wrapper(wrapped, body.location, &mut check_type, &mut errors);
        }
        EntityBody::Record(record) => {
            let mut keys = BTreeSet::new();
            items_that_parsed(record.0.reference()).for_each(|member| {
                let key = member.item.key;
                if let Err(DuplicateKey(name)) = insert_into_set_if_unique(&mut keys, key.item.0) {
                    errors.push(Diagnostic::new(
                        format!("This record declares the key `{name}` more than once."),
                        LiteralSpan(key.location),
                    ));
                }
                check_type(member.item.type_.reference(), &mut errors);
                if let Some(list) = member.item.directive_set.as_ref() {
                    check_directives(
                        db,
                        client,
                        DirectiveTarget::RecordKey,
                        list.item.reference(),
                        &mut |error| errors.push(error),
                    );
                }
            });
            let id = Directive::Id.name();
            let ids = items_that_parsed(record.0.reference()).filter_map(|member| {
                directive_named(member.item.directive_set.as_ref()?.item.reference(), id)
            });
            errors.extend(ids.skip(1).map(|directive| {
                Diagnostic::new(
                    "A struct accepts `@id` on only one key. For an ID with several parts, use a struct as the type of the key.",
                    LiteralSpan(directive.location),
                )
            }));
        }
        EntityBody::Enum(variants) => {
            let mut names = BTreeSet::new();
            items_that_parsed(variants.0.reference()).for_each(|variant| {
                let name = variant.item.name;
                if let Some(message) = variant_name_error(name.item.0) {
                    errors.push(Diagnostic::new(message, LiteralSpan(name.location)));
                }
                if let Err(DuplicateKey(duplicate)) =
                    insert_into_set_if_unique(&mut names, name.item.0)
                {
                    errors.push(Diagnostic::new(
                        format!("This enum declares the variant `{duplicate}` more than once."),
                        LiteralSpan(name.location),
                    ));
                }
                if let Some(payload) = variant.item.payload.as_ref() {
                    check_wrapper(
                        payload.item.reference(),
                        payload.location,
                        &mut check_type,
                        &mut errors,
                    );
                }
                if let Some(list) = variant.item.directive_set.as_ref() {
                    check_directives(
                        db,
                        client,
                        DirectiveTarget::Variant,
                        list.item.reference(),
                        &mut |error| errors.push(error),
                    );
                }
            });
        }
    }
    errors
}

fn check_wrapper(
    wrapped: &WrappedType,
    location: Span,
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>, &mut Vec<Diagnostic<LiteralSpan>>),
    errors: &mut Vec<Diagnostic<LiteralSpan>>,
) {
    let slots = wrapped.0.as_slice();
    if let Some(items) = every_item(slots)
        && items.len() != 1
    {
        let location = items.get(1).map_or(location, |second| second.location);
        errors.push(Diagnostic::new(
            "A payload in parentheses holds exactly one type, as in `(String)`.",
            LiteralSpan(location),
        ));
    }
    items_that_parsed(slots).for_each(|item| check(item.item.0.reference(), errors));
}

pub(crate) fn scoped_type_parameter(
    type_parameters: &Slice<TypeParameterName>,
    name: EntityName,
) -> Option<TypeParameterName> {
    let parameter = name.unchecked_conversion::<TypeParameterName>();
    type_parameters
        .iter()
        .copied()
        .find(|key| key == parameter.reference())
}

pub(crate) fn unparsed_type() -> Diagnostic {
    Diagnostic::new("The type did not parse.", None)
}

pub(crate) fn invalid_type() -> Diagnostic {
    Diagnostic::new("The type has an error.", None)
}

pub(crate) fn resolve_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> DiagnosticResult<IsoType> {
    let name = annotation.item.name.item.0;
    if let Some(parameter) = scoped_type_parameter(type_parameters, name) {
        if let Some(arguments) = annotation.item.arguments.as_ref() {
            let arguments = arguments.as_ref().map_err(|_| unparsed_type())?;
            report(Diagnostic::new(
                format!("The type parameter `{parameter}` takes no type arguments."),
                LiteralSpan(annotation.location),
            ));
            let _ = resolve_type_arguments(arguments.item.as_ref(), |argument| {
                resolve_type_with(db, client, type_parameters, argument, report)
            });
            return invalid_type().wrap_err();
        }
        return IsoType::Parameter(parameter).wrap_ok();
    }
    resolve_entity_type_with(db, client, type_parameters, annotation, report).map(IsoType::Entity)
}

/// The entity that `annotation` names. The caller has checked that the name is
/// not a type parameter.
pub(crate) fn resolve_entity_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> DiagnosticResult<EntityType> {
    let name = annotation.item.name.item.0;
    let head = named_type_head(db, client, name).dereference();
    if head.is_none()
        && let Some(message) = undefined_entity_message(db, client, name)
    {
        report(Diagnostic::new(
            message,
            LiteralSpan(annotation.item.name.location),
        ));
    }
    let arguments = match annotation.item.arguments.as_ref() {
        None => Vec::new().wrap_ok(),
        Some(Err(())) => unparsed_type().wrap_err(),
        Some(Ok(arguments)) => resolve_type_arguments(arguments.item.as_ref(), |argument| {
            resolve_type_with(db, client, type_parameters, argument, report)
        }),
    };
    head.and_then(Result::ok)
        .ok_or_else(invalid_type)?
        .apply(arguments?)
        .map_err(|error| {
            let arguments = annotation.item.arguments.as_ref();
            let every_parameter_parsed =
                every_type_parameter_parsed(db, client, name).dereference();
            if shorter_list_is_complete(
                error.passed,
                arguments,
                error.declared,
                every_parameter_parsed,
            )
            .is_some()
            {
                report(Diagnostic::new(
                    error.to_string(),
                    LiteralSpan(annotation.location),
                ));
            }
            invalid_type()
        })?
}

/// The type that `annotation` writes. Nothing checks that its entities exist
/// and take these type arguments. `Err` when a part did not parse, or when a
/// type parameter has type arguments.
pub(crate) fn unchecked_type(
    type_parameters: &Slice<TypeParameterName>,
    annotation: &TypeAnnotation,
) -> Result<IsoType, ()> {
    let name = annotation.name.item.0;
    let arguments = annotation.arguments.as_ref();
    if let Some(parameter) = scoped_type_parameter(type_parameters, name) {
        return match arguments {
            None => IsoType::Parameter(parameter).wrap_ok(),
            Some(_) => ().wrap_err(),
        };
    }
    let arguments = match arguments {
        None => Vec::new(),
        Some(list) => every_item(list.as_ref().map_err(Postfix::dereference)?.item.0.iter())
            .ok_or(())?
            .into_iter()
            .map(|argument| unchecked_type(type_parameters, argument.item.reference()))
            .collect::<Result<_, _>>()?,
    };
    IsoType::Entity(EntityType::new(name, arguments)).wrap_ok()
}

/// `type_`, whose entities nobody has checked yet, or the message of its first
/// error. The message is `None` when the error is in the declaration of an
/// entity, in the config or in a plugin.
pub(crate) fn check_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    type_: &IsoType,
) -> Result<IsoType, Option<String>> {
    let entity = match type_ {
        IsoType::Parameter(name) => {
            return scoped_type_parameter(type_parameters, name.unchecked_conversion())
                .map(IsoType::Parameter)
                .ok_or_else(|| {
                    format!("The type parameter `{name}` is not declared.").wrap_some()
                });
        }
        IsoType::Entity(entity) => entity,
    };
    let head = named_type_head(db, client, entity.name())
        .ok_or_else(|| undefined_entity_message(db, client, entity.name()))?;
    let arguments = entity
        .arguments()
        .iter()
        .map(|argument| check_type(db, client, type_parameters, argument).map(Ok))
        .collect::<Result<Vec<_>, _>>()?;
    head.map_err(|()| None)?
        .apply(arguments)
        .map_err(|error| error.to_string().wrap_some())?
        .map(IsoType::Entity)
}

/// `None` when the shorter of both lists can hold more than its number says.
pub(crate) fn shorter_list_is_complete(
    passed: usize,
    arguments: Option<&TypeArguments>,
    declared: usize,
    every_parameter_parsed: bool,
) -> Option<()> {
    if passed < declared {
        let arguments = arguments.into_iter().flatten();
        complete(arguments.flat_map(|list| list.item.0.iter()))
    } else {
        every_parameter_parsed.to_option()
    }
}

/// `resolve` is called for each argument that parsed. `Err` when an argument
/// did not parse.
pub(crate) fn resolve_type_arguments(
    arguments: &TypeArgumentList,
    resolve: impl FnMut(&WithSpan<TypeAnnotation>) -> DiagnosticResult<IsoType>,
) -> DiagnosticResult<Vec<DiagnosticResult<IsoType>>> {
    let types = items_that_parsed(arguments.0.reference())
        .map(resolve)
        .collect::<Vec<_>>();
    every_item(arguments.0.reference()).ok_or_else(unparsed_type)?;
    types.wrap_ok()
}
