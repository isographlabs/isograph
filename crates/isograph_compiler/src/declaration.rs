use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::EntityName;
use isograph_parser::{
    EntityBody, EntityDeclaration, TypeAnnotation, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
use span::{WithSpan, WithSpanPostfix};

use crate::schema::entity_literal;
use crate::{
    ClientId, CompilationProfile, IsoSyntax, IsographDb, UnknownEntityError, ValidationError,
    named_type_head,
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
    entity_validity_without(db, client, name, BTreeSet::new())
}

fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    mut visited: BTreeSet<EntityName>,
) -> Result<(), NameProblem> {
    let mut pending = name.wrap_vec();
    while let Some(current) = pending.pop() {
        if visited.insert(current) {
            let names = entity_dependencies(db, client, current)
                .as_ref()
                .map_err(|error| {
                    if current == name {
                        error.dereference()
                    } else {
                        NameProblem::InvalidDeclaration(name)
                    }
                })?;
            pending.extend(names.iter().copied());
        }
    }
    ().wrap_ok()
}

#[memo]
fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<BTreeSet<EntityName>, NameProblem> {
    let mut names = BTreeSet::new();
    let Some(literal) = entity_literal(db, client, name)? else {
        return names.wrap_ok();
    };
    if !literal.errors.is_empty() {
        return NameProblem::InvalidDeclaration(name).wrap_err();
    }
    let mut result = ().wrap_ok();
    entity_declaration_check(db, client, literal.item, |item| match item {
        Ok(dependency) => {
            names.insert(dependency.item);
        }
        Err(_) => result = NameProblem::InvalidDeclaration(name).wrap_err(),
    });
    result.map(|()| names)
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
                entity_validity_without(db, client, name, BTreeSet::from([declaration.name.item.0]))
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
                head.apply(Vec::new())
                    .map(|ty| ty.name().with_span(name.location))
                    .map_err(|error| {
                        ValidationError::TypeArgumentCount(error).with_span(annotation.location)
                    })
            })
            .wrap_some()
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
