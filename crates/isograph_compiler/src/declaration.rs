use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::EntityName;
use iso_types::{EntityType, IsoType, NamedEntity, Payload, Shape, built_in};
use isograph_parser::{
    EntityBody, EntityDeclaration, TypeAnnotation, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique, vacant_entry_if_unique};
use span::{WithSpan, WithSpanPostfix};

use crate::schema::{entity_literal, source_entity_definitions};
use crate::{
    ClientId, CompilationProfile, HostLanguage, IsoSyntax, IsographDb, UnknownEntityError,
    ValidationError, named_type_head,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::From, thiserror::Error)]
pub enum NameProblem {
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    entity_validity_without(name, BTreeSet::new(), |current| {
        local_shape(db, client, current)
    })
}

#[memo]
pub fn entity_host_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    entity_validity_without(name, BTreeSet::new(), |current| {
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

fn entity_validity_without<'db>(
    name: EntityName,
    mut visited: BTreeSet<EntityName>,
    lookup: impl Fn(EntityName) -> Result<&'db NamedEntity, NameProblem>,
) -> Result<(), NameProblem> {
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

pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem> {
    entity_validity(db, client, name).dereference()?;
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
        .map_err(|error| error.dereference())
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
    if !literal.parsed.errors.is_empty() || literal.item.type_parameters.is_some() {
        return invalid.wrap_err();
    }
    let shape = match literal.item.body.as_ref() {
        None => Shape::Opaque,
        Some(body) => {
            let body = body.as_ref().map_err(|_| invalid)?;
            resolve_body(body.item.reference(), &|annotation| {
                resolve_type(db, client, annotation)?
                    .ok()
                    .map(IsoType::Entity)
            })
            .ok_or(invalid)?
        }
    };
    NamedEntity {
        type_parameters: Box::default(),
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

fn resolve_wrapper(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<IsoType> {
    let [slot] = wrapped.0.as_slice() else {
        return None;
    };
    resolve(slot.item.as_ref().ok()?.item.item.0.reference())
}

fn push_dependencies(shape: &Shape, pending: &mut Vec<EntityName>) {
    let mut push = |ty: &IsoType| {
        if let IsoType::Entity(entity) = ty {
            pending.push(entity.name());
        }
    };
    match shape {
        Shape::Opaque => {}
        Shape::Struct(Payload::Wrapper(ty)) => push(ty),
        Shape::Struct(Payload::Record(fields)) => fields.values().for_each(push),
        Shape::Enum(variants) => variants.values().flatten().for_each(push),
    }
}

pub(crate) fn declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
) -> Vec<WithSpan<ValidationError>> {
    let mut errors = Vec::new();
    let mut checked = BTreeMap::new();
    entity_declaration_check(db, client, declaration, |item| match item {
        Err(error) => errors.push(error),
        Ok(dependency) => {
            let name = dependency.item;
            let result = checked.entry(name).or_insert_with(|| {
                entity_validity_without(
                    name,
                    BTreeSet::from([declaration.name.item.0]),
                    |current| local_shape(db, client, current),
                )
            });
            if result.is_err() {
                errors
                    .push(ValidationError::InvalidDeclaration(name).with_span(dependency.location));
            }
        }
    });
    errors
}

type DeclarationItem = Result<WithSpan<EntityName>, WithSpan<ValidationError>>;

fn entity_declaration_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    mut visit: impl FnMut(DeclarationItem),
) {
    if let Some(parameters) = declaration.type_parameters.as_ref() {
        if let Ok(parameters) = parameters {
            visit(
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::DeclarationTypeParameters)
                    .with_span(parameters.location)
                    .wrap_err(),
            );
        }
        return;
    }
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return;
    };
    let check_type = |annotation: &WithSpan<TypeAnnotation>| {
        resolve_type(db, client, annotation)
            .map(|result| result.map(|ty| ty.name().with_span(annotation.item.name.location)))
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => {
            check_wrapper(wrapped, body.location, check_type.reference(), &mut visit)
        }
        EntityBody::Record(record) => {
            let mut keys = BTreeSet::new();
            items_that_parsed(record.0.reference()).for_each(|member| {
                let key = member.item.key;
                if let Err(DuplicateKey(name)) = insert_into_set_if_unique(&mut keys, key.item.0) {
                    visit(
                        ValidationError::DuplicateRecordKey(name)
                            .with_span(key.location)
                            .wrap_err(),
                    );
                }
                if let Some(item) = check_type(member.item.type_.reference()) {
                    visit(item);
                }
            });
        }
        EntityBody::Enum(variants) => {
            let mut names = BTreeSet::new();
            items_that_parsed(variants.0.reference()).for_each(|variant| {
                let name = variant.item.name;
                if let Err(DuplicateKey(duplicate)) =
                    insert_into_set_if_unique(&mut names, name.item.0)
                {
                    visit(
                        ValidationError::DuplicateVariant(duplicate)
                            .with_span(name.location)
                            .wrap_err(),
                    );
                }
                if let Some(payload) = variant.item.payload.as_ref() {
                    check_wrapper(
                        payload.item.reference(),
                        payload.location,
                        check_type.reference(),
                        &mut visit,
                    );
                }
            });
        }
    }
}

fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
) -> Option<Result<EntityType, WithSpan<ValidationError>>> {
    if let Some(arguments) = annotation.item.arguments.as_ref() {
        return arguments.as_ref().ok().map(|list| {
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::DeclarationTypeArguments)
                .with_span(list.location)
                .wrap_err()
        });
    }
    let name = annotation.item.name;
    named_type_head(db, client, name.item.0)
        .as_ref()
        .map_err(|problem| {
            match problem.dereference() {
                NameProblem::UnknownEntity(error) => ValidationError::UnknownEntity(error),
                NameProblem::InvalidDeclaration(entity) => {
                    ValidationError::InvalidDeclaration(entity)
                }
            }
            .with_span(name.location)
        })
        .and_then(|head| {
            head.apply(Vec::new()).map_err(|error| {
                ValidationError::TypeArgumentCount(error).with_span(annotation.location)
            })
        })
        .wrap_some()
}

fn check_wrapper(
    wrapped: &WrappedType,
    location: span::Span,
    check_type: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<DeclarationItem>,
    visit: &mut impl FnMut(DeclarationItem),
) {
    let slots = wrapped.0.as_slice();
    if slots
        .iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
    {
        match slots {
            [_] => {}
            [] => visit(
                ValidationError::WrappedTypeCount
                    .with_span(location)
                    .wrap_err(),
            ),
            [_, second, ..] => visit(
                ValidationError::WrappedTypeCount
                    .with_span(second.location)
                    .wrap_err(),
            ),
        }
    }
    items_that_parsed(slots)
        .filter_map(|item| check_type(item.item.0.reference()))
        .for_each(visit);
}
