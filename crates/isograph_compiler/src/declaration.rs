use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, VariantName};
use indexmap::{IndexSet, set::Slice};
use intern::Lookup;
use iso_types::{
    EntityType, IsoType, NamedEntity, Payload, Shape, TypeParameterName, built_in, unit_type,
};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, Slot, TypeAnnotation, TypeArgumentList, TypeParameterList,
    TypeParameterNameWrapper, UnparsedChunkItems, VariantDeclaration, WrappedType, every_item,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique, vacant_entry_if_unique};
use span::{Span, WithSpan};

use crate::directive_set::{directive_named, id_directive};
use crate::schema::first_entity_literal;
use crate::validation::{DirectiveTarget, check_directives};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralSpan, entity_named, named_type_head};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(EntityName),
    InvalidDeclaration(EntityName),
}

impl NameProblem {
    /// `None` for an invalid declaration, whose errors are reported where they
    /// are written.
    pub(crate) fn message(self) -> Option<String> {
        match self {
            NameProblem::UnknownEntity(name) => unknown_entity_message(name).wrap_some(),
            NameProblem::InvalidDeclaration(_) => None,
        }
    }
}

impl From<NameProblem> for Diagnostic {
    fn from(problem: NameProblem) -> Self {
        let message = match problem {
            NameProblem::UnknownEntity(name) => unknown_entity_message(name),
            NameProblem::InvalidDeclaration(name) => {
                format!("The declaration of `{name}` has an error.")
            }
        };
        Diagnostic::new(message, None)
    }
}

pub(crate) fn unknown_entity_message(name: EntityName) -> String {
    format!("Entity `{name}` is not defined.")
}

pub fn entity_host_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem> {
    if let Some(entry) = built_in(name) {
        return entry.entity.reference().wrap_ok();
    }
    resolved_declaration(db, client, name)
        .as_ref()
        .map_err(Postfix::dereference)
}

#[memo]
fn resolved_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<NamedEntity, NameProblem> {
    let literal = first_entity_literal(db, client, name).ok_or(NameProblem::UnknownEntity(name))?;
    let invalid = NameProblem::InvalidDeclaration(name);
    let type_parameters = resolved_type_parameters(literal.item)?;
    let shape = match literal.item.body.as_ref() {
        None => Shape::Opaque,
        Some(body) => {
            let body = body.as_ref().map_err(|_| invalid)?;
            resolve_body(body.item.reference(), &|annotation| {
                resolve_type_with(
                    db,
                    client,
                    type_parameters.as_slice(),
                    annotation,
                    &mut |_| {},
                )
                .ok()
            })
            .ok_or(invalid)?
        }
    };
    NamedEntity {
        type_parameters: type_parameters.into_boxed_slice(),
        shape,
    }
    .wrap_ok()
}

fn resolve_body(
    body: &EntityBody,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<Shape> {
    match body {
        EntityBody::Wrapper(wrapped) => {
            Shape::Struct(Payload::Wrapper(resolve_wrapper(wrapped, resolve)?))
        }
        EntityBody::Record(record) => {
            let mut fields = BTreeMap::new();
            every_item(record.0.reference())?
                .into_iter()
                .try_for_each(|member| {
                    vacant_entry_if_unique(&mut fields, member.item.key.item.0)
                        .ok()?
                        .insert(resolve(member.item.type_.reference())?);
                    ().wrap_some()
                })?;
            Shape::Struct(Payload::Record(fields))
        }
        EntityBody::Enum(variants) => {
            let mut entries = BTreeMap::new();
            every_item(variants.0.reference())?
                .into_iter()
                .try_for_each(|variant| {
                    let payload = resolve_payload(variant.item.reference(), resolve)?;
                    vacant_entry_if_unique(&mut entries, variant.item.name.item.0)
                        .ok()?
                        .insert(payload);
                    ().wrap_some()
                })?;
            Shape::Enum(entries)
        }
    }
    .wrap_some()
}

/// The type of the variant's payload, which is `Unit` if it declares none.
pub(crate) fn resolve_payload(
    variant: &VariantDeclaration,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<IsoType> {
    match variant.payload.as_ref() {
        Some(payload) => resolve_wrapper(payload.item.reference(), resolve),
        None => unit_type().wrap_some(),
    }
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

#[memo]
pub(crate) fn constructor_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<NamedEntity<ConstructorShape>, NameProblem> {
    if let Some(builtin) = built_in(name) {
        return NamedEntity {
            type_parameters: builtin.entity.type_parameters.clone(),
            shape: builtin.to(),
        }
        .wrap_ok();
    }
    let literal = first_entity_literal(db, client, name).ok_or(NameProblem::UnknownEntity(name))?;
    let parameters = resolved_type_parameters(literal.item)?;
    let shape = match literal.item.body.as_ref() {
        None => ConstructorShape::Opaque,
        Some(Err(_)) => return NameProblem::InvalidDeclaration(name).wrap_err(),
        Some(Ok(body)) => match body.item.reference() {
            EntityBody::Wrapper(wrapper) => {
                ConstructorShape::Wrapper(resolve_wrapper(wrapper, &|annotation| {
                    crate::resolve_selection::record_type(
                        db,
                        client,
                        parameters.as_slice(),
                        annotation,
                    )
                    .ok()
                }))
            }
            EntityBody::Record(record) => {
                ConstructorShape::Record(member_names(record.0.as_slice(), |member| {
                    (member.key.item.0, ())
                }))
            }
            EntityBody::Enum(variants) => {
                ConstructorShape::Enum(member_names(variants.0.as_slice(), |variant| {
                    (variant.name.item.0, variant.payload.as_ref().map(|_| ()))
                }))
            }
        },
    };
    NamedEntity {
        type_parameters: parameters.into_boxed_slice(),
        shape,
    }
    .wrap_ok()
}

fn member_names<T, K: Ord, V>(
    slots: &[WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>],
    member: impl Fn(&T) -> (K, V),
) -> MemberNames<K, V> {
    let mut members = BTreeMap::new();
    items_that_parsed(slots).for_each(|item| {
        let (name, value) = member(item.item.reference());
        members.entry(name).or_insert(value);
    });
    if every_item(slots).is_some() {
        MemberNames::Complete(members)
    } else {
        MemberNames::Incomplete(members)
    }
}

pub(crate) fn resolved_type_parameters(
    declaration: &EntityDeclaration,
) -> Result<IndexSet<TypeParameterName>, NameProblem> {
    let list = declaration.type_parameters.as_ref();
    type_parameter_names(list.map(|list| match list {
        Ok(list) => list.item.reference().wrap_ok(),
        Err(()) => ().wrap_err(),
    }))
    .map_err(|()| NameProblem::InvalidDeclaration(declaration.name.item.0))
}

/// The names that `list` declares, each once. `Err` when a part of the list did
/// not parse.
pub(crate) fn type_parameter_names(
    list: Option<Result<&TypeParameterList, ()>>,
) -> Result<IndexSet<TypeParameterName>, ()> {
    let Some(list) = list else {
        return IndexSet::new().wrap_ok();
    };
    every_item(list?.0.reference())
        .ok_or(())?
        .into_iter()
        .map(|parameter| parameter.item.0)
        .collect::<IndexSet<_>>()
        .wrap_ok()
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
            check_type_parameter(db, client, &mut parameters, parameter, &mut report);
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
    let key = parameter.item.0;
    if let Some(message) = type_parameter_name_error(key) {
        report(Diagnostic::new(message, LiteralSpan(parameter.location)));
    }
    if !parameters.insert(key) {
        report(Diagnostic::new(
            format!("The type parameter `{key}` is declared more than once."),
            LiteralSpan(parameter.location),
        ));
    } else if entity_named(db, client, key.unchecked_conversion()).is_ok() {
        report(Diagnostic::new(
            format!(
                "The type parameter `{key}` has the name of a type, so the name would refer to two types."
            ),
            LiteralSpan(parameter.location),
        ));
    }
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
            let id = id_directive().name;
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
    let head = named_type_head(db, client, annotation.item.name.item.0).dereference();
    if let Err(problem) = head
        && let Some(message) = problem.message()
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
    head.map_err(|_| invalid_type())?
        .apply(arguments?)
        .map_err(|error| {
            report(Diagnostic::new(
                error.to_string(),
                LiteralSpan(annotation.location),
            ));
            invalid_type()
        })?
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
