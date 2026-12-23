use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{EntityName, VariantName};
use indexmap::{IndexSet, set::Slice};
use intern::Lookup;
use iso_types::{EntityType, IsoType, NamedEntity, Payload, Shape, TypeParameterName, built_in};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    BracketError, ChunkContentItem, EntityBody, EntityDeclaration, NonBracketToken,
    NonBracketTokenKind, ParseError, Slot, TypeAnnotation, TypeArgumentList,
    TypeParameterNameWrapper, UnparsedChunkItems, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique, vacant_entry_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::schema::{SourceIsoLiteralItem, entity_literal, source_entity_definitions};
use crate::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, UnknownEntityError, ValidationError,
    entity_named, named_type_head,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::From, thiserror::Error)]
pub enum NameProblem {
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

impl NameProblem {
    /// `None` for an invalid declaration, whose errors are reported where they
    /// are written.
    pub(crate) fn validation_error(self) -> Option<ValidationError> {
        match self {
            NameProblem::UnknownEntity(error) => ValidationError::UnknownEntity(error).wrap_some(),
            NameProblem::InvalidDeclaration(_) => None,
        }
    }
}

#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    validity_of_reachable(name, |current| local_shape(db, client, current))
}

#[memo]
pub fn entity_host_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    validity_of_reachable(name, |current| {
        literal_host_validity(db, client, current).dereference()?;
        local_shape(db, client, current)
    })
}

#[memo]
fn literal_host_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    if let Some(literal) = entity_literal(db, client, name)?
        && !TProfile::HostLanguage::literal_errors(literal.extraction, literal.parsed).is_empty()
    {
        return NameProblem::InvalidDeclaration(name).wrap_err();
    }
    ().wrap_ok()
}

/// Checks `name` and each entity that its declaration reaches.
fn validity_of_reachable<'db>(
    name: EntityName,
    lookup: impl Fn(EntityName) -> Result<&'db NamedEntity, NameProblem>,
) -> Result<(), NameProblem> {
    let mut visited = BTreeSet::new();
    let mut pending = name.wrap_vec();
    while let Some(current) = pending.pop() {
        if visited.insert(current) {
            let entity = lookup(current).map_err(|error| {
                if current == name {
                    error
                } else {
                    NameProblem::InvalidDeclaration(name)
                }
            })?;
            push_dependencies(entity.shape.reference(), &mut pending);
        }
    }
    ().wrap_ok()
}

pub fn entity_host_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem> {
    entity_host_validity(db, client, name).dereference()?;
    local_shape(db, client, name)
}

fn local_shape<TProfile: CompilationProfile>(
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
    let literal = source_entity_definitions(db, client, name)
        .next()
        .ok_or(UnknownEntityError(name))?;
    let invalid = NameProblem::InvalidDeclaration(name);
    let errors = literal.parsed.errors.as_slice();
    let type_parameters = resolved_type_parameters(db, client, literal.item, errors)?;
    let shape = match entity_body(literal.reference())? {
        None => Shape::Opaque,
        Some(body) => {
            if parse_error_in(body.location, errors).is_some() {
                return invalid.wrap_err();
            }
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

/// `None` for an opaque entity. `Err` when the body can be in text that did not
/// parse.
fn entity_body<'a>(
    literal: &SourceIsoLiteralItem<'a, impl HostLanguage, EntityDeclaration>,
) -> Result<Option<&'a WithSpan<EntityBody>>, NameProblem> {
    let invalid = NameProblem::InvalidDeclaration(literal.item.name.item.0);
    let Some(body) = literal.item.body.as_ref() else {
        return match literal.unparsed_rest().and_then(possible_type_or_body) {
            Some(()) => invalid.wrap_err(),
            None => None.wrap_ok(),
        };
    };
    body.as_ref().map(Some).map_err(|_| invalid)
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
            items_that_parsed(record.0.reference()).try_for_each(|member| {
                vacant_entry_if_unique(&mut fields, member.item.key.item.0)
                    .ok()?
                    .insert(resolve(member.item.type_.reference())?);
                ().wrap_some()
            })?;
            Shape::Struct(Payload::Record(fields))
        }
        EntityBody::Enum(variants) => {
            let mut entries = BTreeMap::new();
            items_that_parsed(variants.0.reference()).try_for_each(|variant| {
                let payload = match variant.item.payload.as_ref() {
                    Some(payload) => {
                        resolve_wrapper(payload.item.reference(), resolve)?.wrap_some()
                    }
                    None => None,
                };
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

pub(crate) fn resolve_wrapper<T>(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<T>,
) -> Option<T> {
    let [slot] = wrapped.0.as_slice() else {
        return None;
    };
    let slot = slot.item.as_ref().ok()?;
    if slot.extra.is_some() {
        return None;
    }
    resolve(slot.item.item.0.reference())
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
            shape: builtin.entity.shape.reference().to(),
        }
        .wrap_ok();
    }
    let literal = source_entity_definitions(db, client, name)
        .next()
        .ok_or(UnknownEntityError(name))?;
    let errors = literal.parsed.errors.as_slice();
    let parameters = resolved_type_parameters(db, client, literal.item, errors)?;
    let shape = match entity_body(literal.reference())? {
        None => ConstructorShape::Opaque,
        Some(body) => match body.item.reference() {
            EntityBody::Wrapper(wrapper) => {
                ConstructorShape::Wrapper(resolve_wrapper(wrapper, &|annotation| {
                    if annotation_is_unparsed(annotation, errors).is_some() {
                        return None;
                    }
                    crate::resolve_selection::record_type(
                        db,
                        client,
                        parameters.as_slice(),
                        annotation,
                    )
                    .ok()
                }))
            }
            EntityBody::Record(record) => ConstructorShape::Record(member_names(
                body.location,
                literal.reference(),
                record.0.as_slice(),
                |member| member.item.item.key.item.0,
                |key| {
                    let lost = key.extra.as_ref().and_then(possible_type_or_body);
                    lost.is_none().to_option()
                },
            )),
            EntityBody::Enum(variants) => ConstructorShape::Enum(member_names(
                body.location,
                literal.reference(),
                variants.0.as_slice(),
                |variant| variant.item.item.name.item.0,
                |variant| {
                    let payload = variant.item.item.payload.as_ref().map(|_| ());
                    let lost = variant.extra.as_ref().and_then(possible_type_or_body);
                    if payload.is_none() && lost.is_some() {
                        return None;
                    }
                    payload.wrap_some()
                },
            )),
        },
    };
    NamedEntity {
        type_parameters: parameters.into_boxed_slice(),
        shape,
    }
    .wrap_ok()
}

fn member_names<T, K: Ord, V>(
    body: Span,
    literal: &SourceIsoLiteralItem<'_, impl HostLanguage, EntityDeclaration>,
    slots: &[WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>],
    name: impl Fn(&Slot<T, UnparsedChunkItems>) -> K,
    value: impl Fn(&Slot<T, UnparsedChunkItems>) -> Option<V>,
) -> MemberNames<K, V> {
    let mut members = BTreeMap::new();
    slots
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok())
        .for_each(|slot| {
            members.entry(name(slot)).or_insert_with(|| value(slot));
        });
    let members = members
        .into_iter()
        .filter_map(|(name, value)| (name, value?).wrap_some())
        .collect();
    if literal.unparsed_rest().is_some()
        || lost_item(body, slots, literal.parsed.errors.as_slice()).is_some()
    {
        MemberNames::Incomplete(members)
    } else {
        MemberNames::Complete(members)
    }
}

/// `Some` when text that did not parse can be a part of the type, the payload
/// or the body before it. A comma or the name of another key ends that part.
pub(crate) fn possible_type_or_body(text: &WithSpan<UnparsedChunkItems>) -> Option<()> {
    let is_token = |item: &WithSpan<ChunkContentItem>, kind| {
        item.item == ChunkContentItem::NonBracket(NonBracketToken(kind))
    };
    let items = text.item.0.reference();
    items
        .iter()
        .enumerate()
        .take_while(|(index, item)| {
            !is_token(item, NonBracketTokenKind::Comma)
                && !items
                    .get(index + 1)
                    .is_some_and(|next| is_token(next, NonBracketTokenKind::Colon))
        })
        .any(|(_, item)| {
            is_token(item, NonBracketTokenKind::Identifier)
                || !matches!(item.item, ChunkContentItem::NonBracket(_))
        })
        .to_option()
}

/// `Some` when an item of the list can be in text that did not parse.
pub(crate) fn lost_item<T>(
    list: Span,
    slots: &[WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>],
    errors: &[WithSpan<ParseError>],
) -> Option<()> {
    (errors.iter().any(|error| {
        list.contains(error.location)
            && matches!(
                error.item,
                ParseError::Bracket(BracketError::UnmatchedOpen(_))
            )
    }) || slots
        .iter()
        .any(|slot| !slot.item.as_ref().is_ok_and(|slot| slot.extra.is_none())))
    .to_option()
}

pub(crate) fn type_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    ty: &IsoType,
) -> Option<()> {
    let mut names = Vec::new();
    push_type_dependencies(ty, &mut names);
    names
        .into_iter()
        .try_for_each(|name| entity_validity(db, client, name).as_ref().ok().copied())
}

fn push_dependencies(shape: &Shape, pending: &mut Vec<EntityName>) {
    let mut push = |ty: &IsoType| push_type_dependencies(ty, pending);
    match shape {
        Shape::Opaque => {}
        Shape::Struct(Payload::Wrapper(ty)) => push(ty),
        Shape::Struct(Payload::Record(fields)) => fields.values().for_each(push),
        Shape::Enum(variants) => variants.values().flatten().for_each(push),
    }
}

fn push_type_dependencies(ty: &IsoType, pending: &mut Vec<EntityName>) {
    if let IsoType::Entity(entity) = ty {
        pending.push(entity.name());
        entity
            .arguments()
            .iter()
            .for_each(|argument| push_type_dependencies(argument, pending));
    }
}

pub(crate) fn resolved_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    parse_errors: &[WithSpan<ParseError>],
) -> Result<IndexSet<TypeParameterName>, NameProblem> {
    let invalid = NameProblem::InvalidDeclaration(declaration.name.item.0);
    if let Some(list) = declaration.type_parameters.as_ref() {
        let list = list.as_ref().map_err(|()| invalid)?;
        if parse_error_in(list.location, parse_errors).is_some() {
            return invalid.wrap_err();
        }
    }
    let mut valid = ().wrap_ok();
    let parameters = type_parameters(db, client, declaration, |_| valid = invalid.wrap_err());
    valid.map(|()| parameters)
}

fn type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    mut report: impl FnMut(WithSpan<ValidationError>),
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
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    let key = parameter.item.0;
    if !parameters.insert(key) {
        report(ValidationError::DuplicateTypeParameter(key).with_span(parameter.location));
    } else if entity_named(db, client, key.unchecked_conversion()).is_ok() {
        report(ValidationError::ShadowingTypeParameter(key).with_span(parameter.location));
    }
}

fn invalid_initial<T: Lookup + Copy>(name: T) -> Option<T> {
    (!name.lookup().starts_with(char::is_uppercase))
        .to_option()
        .map(|()| name)
}

pub fn entity_name_error(name: EntityName) -> Option<ValidationError> {
    invalid_initial(name).map(ValidationError::EntityNameInitial)
}

pub fn variant_name_error(name: VariantName) -> Option<ValidationError> {
    invalid_initial(name).map(ValidationError::VariantNameInitial)
}

pub(crate) fn declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    parse_errors: &[WithSpan<ParseError>],
) -> Vec<WithSpan<ValidationError>> {
    let mut errors = Vec::new();
    let name = declaration.name;
    if let Some(error) = entity_name_error(name.item.0) {
        errors.push(error.with_span(name.location));
    }
    let parameters = type_parameters(db, client, declaration, |error| errors.push(error));
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return errors;
    };
    let mut check_type = |annotation: &WithSpan<TypeAnnotation>,
                          errors: &mut Vec<WithSpan<ValidationError>>| {
        let _ = check_parsed_annotations(
            db,
            client,
            parameters.as_slice(),
            annotation,
            parse_errors,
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
                    errors.push(ValidationError::DuplicateRecordKey(name).with_span(key.location));
                }
                check_type(member.item.type_.reference(), &mut errors);
            });
        }
        EntityBody::Enum(variants) => {
            let mut names = BTreeSet::new();
            items_that_parsed(variants.0.reference()).for_each(|variant| {
                let name = variant.item.name;
                if let Some(error) = variant_name_error(name.item.0) {
                    errors.push(error.with_span(name.location));
                }
                if let Err(DuplicateKey(duplicate)) =
                    insert_into_set_if_unique(&mut names, name.item.0)
                {
                    errors.push(
                        ValidationError::DuplicateVariant(duplicate).with_span(name.location),
                    );
                }
                if let Some(payload) = variant.item.payload.as_ref() {
                    check_wrapper(
                        payload.item.reference(),
                        payload.location,
                        &mut check_type,
                        &mut errors,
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
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>, &mut Vec<WithSpan<ValidationError>>),
    errors: &mut Vec<WithSpan<ValidationError>>,
) {
    let slots = wrapped.0.as_slice();
    if slots
        .iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
    {
        match slots {
            [_] => {}
            [] => errors.push(ValidationError::WrappedTypeCount.with_span(location)),
            [_, second, ..] => {
                errors.push(ValidationError::WrappedTypeCount.with_span(second.location));
            }
        }
    }
    items_that_parsed(slots).for_each(|item| check(item.item.0.reference(), errors));
}

fn scoped_type_parameter(
    type_parameters: &Slice<TypeParameterName>,
    name: EntityName,
) -> Option<TypeParameterName> {
    let parameter = name.unchecked_conversion::<TypeParameterName>();
    type_parameters
        .iter()
        .copied()
        .find(|key| key == parameter.reference())
}

pub(crate) fn check_parsed_annotations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError> {
    if annotation_is_unparsed(annotation, parse_errors).is_none() {
        return resolve_type_with(db, client, type_parameters, annotation, report);
    }
    let name = annotation.item.name;
    if scoped_type_parameter(type_parameters, name.item.0).is_none()
        && let Err(problem) = named_type_head(db, client, name.item.0)
        && let Some(error) = problem.validation_error()
    {
        report(error.with_span(name.location));
    }
    if let Some(Ok(arguments)) = annotation.item.arguments.as_ref() {
        items_that_parsed(arguments.item.0.reference()).for_each(|argument| {
            let _ = check_parsed_annotations(
                db,
                client,
                type_parameters,
                argument,
                parse_errors,
                report,
            );
        });
    }
    TypeResolutionError::Unparsed.wrap_err()
}

pub(crate) fn annotation_is_unparsed(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<()> {
    parse_error_in(annotation.location, parse_errors)
}

pub use isograph_parser::parse_error_in;

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum TypeResolutionError {
    #[error("The type did not parse.")]
    Unparsed,
    #[error("The type has an error.")]
    Invalid,
}

pub(crate) fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<EntityType, TypeResolutionError> {
    resolve_entity_type_with(db, client, Slice::new(), annotation, report)
}

pub(crate) fn resolve_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError> {
    let name = annotation.item.name.item.0;
    if let Some(parameter) = scoped_type_parameter(type_parameters, name) {
        if let Some(arguments) = annotation.item.arguments.as_ref() {
            let arguments = arguments
                .as_ref()
                .map_err(|_| TypeResolutionError::Unparsed)?;
            report(
                ValidationError::TypeParameterArguments(parameter).with_span(annotation.location),
            );
            let _ = resolve_type_arguments(arguments.item.as_ref(), |argument| {
                resolve_type_with(db, client, type_parameters, argument, report)
            });
            return TypeResolutionError::Invalid.wrap_err();
        }
        return IsoType::Parameter(parameter).wrap_ok();
    }
    resolve_entity_type_with(db, client, type_parameters, annotation, report).map(IsoType::Entity)
}

fn resolve_entity_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<EntityType, TypeResolutionError> {
    let name = annotation.item.name.item.0;
    let arguments = annotation
        .item
        .arguments
        .as_ref()
        .map(Result::as_ref)
        .transpose()
        .map_err(|_| TypeResolutionError::Unparsed)?;
    let head = named_type_head(db, client, name).dereference();
    if let Err(problem) = head
        && let Some(error) = problem.validation_error()
    {
        report(error.with_span(annotation.item.name.location));
    }
    let arguments = match arguments {
        None => Vec::new().wrap_ok(),
        Some(arguments) => resolve_type_arguments(arguments.item.as_ref(), |argument| {
            resolve_type_with(db, client, type_parameters, argument, report)
        }),
    };
    head.map_err(|_| TypeResolutionError::Invalid)?
        .apply(arguments?)
        .map_err(|error| {
            if lost_type_parameters(db, client, name).is_none() {
                report(ValidationError::TypeArgumentCount(error).with_span(annotation.location));
            }
            TypeResolutionError::Invalid
        })
}

/// `Some` when the type parameters can be missing from the parsed declaration,
/// because of an unmatched bracket or text that did not parse.
fn lost_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<()> {
    let literal = entity_literal(db, client, name).ok()??;
    if literal.item.type_parameters.is_some() {
        return None;
    }
    if literal.unparsed_rest().is_some() {
        return ().wrap_some();
    }
    match literal.item.body.as_ref()? {
        Ok(body) => literal.unmatched_bracket_before(body.location.wrap_some()),
        Err(_) => ().wrap_some(),
    }
}

pub(crate) fn resolve_type_arguments(
    arguments: &TypeArgumentList,
    mut resolve: impl FnMut(&WithSpan<TypeAnnotation>) -> Result<IsoType, TypeResolutionError>,
) -> Result<Vec<IsoType>, TypeResolutionError> {
    use TypeResolutionError::{Invalid, Unparsed};

    let resolved = arguments.0.iter().map(|slot| {
        let slot = slot.item.as_ref().map_err(|_| Unparsed)?;
        if slot.extra.is_some() {
            return Unparsed.wrap_err();
        }
        resolve(slot.item.reference())
    });
    resolved.fold(
        Vec::with_capacity(arguments.0.len()).wrap_ok(),
        |values, ty| match (values, ty) {
            (Ok(mut values), Ok(ty)) => {
                values.push(ty);
                values.wrap_ok()
            }
            (Err(Invalid), _) | (_, Err(Invalid)) => Invalid.wrap_err(),
            (Err(Unparsed), _) | (_, Err(Unparsed)) => Unparsed.wrap_err(),
        },
    )
}
