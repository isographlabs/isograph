use std::collections::BTreeMap;

use common_lang_types::{DescriptionValue, EntityName, ValueKeyName, VariantName};
use indexmap::{IndexSet, set::Slice};
use iso_types::{EntityHead, EntityType, IsoType, TypeParameterName, unit_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, MissingBody, Slot, TypeAnnotation, UnparsedChunkItems,
    WrappedType, canonical_type, complete, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{resolve_type_with, resolve_wrapper, type_parameter_names};
use crate::declaration_index::definitions_of_entity;
use crate::directive_set::written_description;
use crate::schema::{EntityKeyword, EntityLiteral, keyword_of, literal_item, record_keys};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralId};

/// Where an entity is defined. The order is the order of the definitions: the
/// first one of a name counts, and each later one is an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntityDefinitionId {
    /// A literal with `@readonly`.
    ReadOnly(LiteralId),
    Literal(LiteralId),
}

impl EntityDefinitionId {
    pub(crate) fn literal(self) -> Option<LiteralId> {
        match self {
            Self::ReadOnly(literal) | Self::Literal(literal) => literal.wrap_some(),
        }
    }
}

/// The first definition of an entity, without its description and without the
/// types of its members.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntityDefinition {
    /// `Err` when the list did not parse.
    type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    body: Result<ConstructorShape, MissingBody>,
}

/// `None` when the entity is not defined, as in each memo below.
#[memo]
fn entity_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityDefinition> {
    let definition = entity_definitions(db, client, name).next()?;
    EntityDefinition {
        type_parameters: definition.type_parameters,
        body: definition.body.map(ConstructorShape::without_payloads),
    }
    .wrap_some()
}

#[memo]
pub(crate) fn entity_is_defined<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    entity_definition(db, client, name).is_some()
}

/// `Err` when the list did not parse.
#[memo]
fn type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<Box<Slice<TypeParameterName>>, ()>> {
    let definition = entity_definition(db, client, name).as_ref()?;
    definition.type_parameters.clone().wrap_some()
}

/// The names of the keys or variants, and which variants have a payload. `Err`
/// when nothing that parsed follows `struct` or `enum`.
#[memo]
pub fn entity_body<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<ConstructorShape, MissingBody>> {
    let definition = entity_definition(db, client, name).as_ref()?;
    definition.body.clone().wrap_some()
}

#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityKeyword> {
    let definition = entity_definition(db, client, name).as_ref()?;
    keyword_of(definition.body.reference()).wrap_some()
}

/// `false` when the entity can have a key that did not parse.
#[memo]
pub(crate) fn every_key_parsed<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    let definition = entity_definition(db, client, name).as_ref();
    definition.is_some_and(|definition| {
        !matches!(
            definition.body,
            Err(MissingBody::Struct) | Ok(ConstructorShape::Record(MemberNames::Incomplete(_)))
        )
    })
}

/// Whether the entity declares the variant, and whether that variant has a
/// payload. `Err` when the variant can be one that did not parse.
#[memo]
pub(crate) fn declared_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> Result<Option<Option<()>>, ()> {
    let definition = entity_definition(db, client, entity).as_ref().ok_or(())?;
    match definition.body.as_ref().map_err(|_| ())? {
        ConstructorShape::Enum(variants) => variants
            .get(variant.reference())
            .map(Option::<&Option<()>>::copied)
            .ok_or(()),
        ConstructorShape::Opaque | ConstructorShape::Wrapper(()) | ConstructorShape::Record(_) => {
            None.wrap_ok()
        }
    }
}

pub fn entity_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<DescriptionValue> {
    entity_definitions(db, client, name).next()?.description
}

/// The names that the definition gives to the type parameters. `None` when the
/// entity is not defined or its type parameters did not parse.
pub fn named_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<&Slice<TypeParameterName>> {
    type_parameters(db, client, name).as_ref()?.as_deref().ok()
}

/// `None` when the entity is not defined, and `Err` when its type parameters
/// did not parse.
#[memo]
pub(crate) fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<EntityHead, ()>> {
    type_parameters(db, client, name)
        .as_ref()?
        .as_ref()
        .map(|parameters| EntityHead::new(name, parameters))
        .map_err(Postfix::dereference)
        .wrap_some()
}

/// One definition of an entity.
pub(crate) struct EntitySource<'db> {
    pub literal: EntityLiteral<'db>,
    pub description: Option<DescriptionValue>,
    /// `Err` when the list did not parse.
    pub type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    pub body: Result<ConstructorShape<&'db WrappedType>, MissingBody>,
}

/// The type in the parentheses of a wrapper or of a variant, as the definition
/// writes it. `None` when it did not parse.
pub(crate) fn written_type(payload: &WrappedType) -> Option<String> {
    resolve_wrapper(payload, &|annotation| {
        canonical_type(annotation.item.reference()).wrap_some()
    })
}

/// The literals that define `name`, the first definition first.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntitySource<'_>> {
    definitions_of_entity(db, client, name)
        .iter()
        .filter_map(|definition| {
            let literal = literal_item(db, definition.literal()?)?.entity()?;
            let declaration = literal.item;
            EntitySource {
                literal,
                description: written_description(declaration.directive_set.as_ref()),
                type_parameters: declared_type_parameters(declaration),
                body: declared_body(declaration),
            }
            .wrap_some()
        })
}

/// `Err` when a part of the list did not parse.
pub(crate) fn declared_type_parameters(
    declaration: &EntityDeclaration,
) -> Result<Box<Slice<TypeParameterName>>, ()> {
    let list = declaration.type_parameters.as_ref();
    type_parameter_names(list.map(|list| match list {
        Ok(list) => list.item.reference().wrap_ok(),
        Err(()) => ().wrap_err(),
    }))
    .map(IndexSet::into_boxed_slice)
}

pub(crate) fn declared_body(
    declaration: &EntityDeclaration,
) -> Result<ConstructorShape<&WrappedType>, MissingBody> {
    let Some(body) = declaration.body.as_ref() else {
        return ConstructorShape::Opaque.wrap_ok();
    };
    let body = body.as_ref().map_err(Postfix::dereference)?;
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => ConstructorShape::Wrapper(wrapped),
        EntityBody::Record(record) => {
            ConstructorShape::Record(member_names(record.0.as_slice(), |member| {
                (member.key.item.0, ())
            }))
        }
        EntityBody::Enum(variants) => {
            ConstructorShape::Enum(member_names(variants.0.as_slice(), |variant| {
                let payload = variant.payload.as_ref();
                (
                    variant.name.item.0,
                    payload.map(|wrapped| wrapped.item.reference()),
                )
            }))
        }
    }
    .wrap_ok()
}

fn member_names<'a, T, K: Ord, V>(
    slots: &'a [WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>],
    member: impl Fn(&'a T) -> (K, V),
) -> MemberNames<K, V> {
    let mut members = BTreeMap::new();
    items_that_parsed(slots).for_each(|item| {
        let (name, value) = member(item.item.reference());
        members.entry(name).or_insert(value);
    });
    if complete(slots).is_some() {
        MemberNames::Complete(members)
    } else {
        MemberNames::Incomplete(members)
    }
}

/// The type of an entity with its own type parameters as the arguments, like
/// `Option<T>`. `None` when the entity is not defined or its type parameters
/// did not parse.
#[memo]
pub(crate) fn declared_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityType> {
    EntityType::declared(name, named_type_parameters(db, client, name)?).wrap_some()
}

/// The type in the parentheses of `struct Cursor(String)`. `Err` when the
/// definition has no such type, or when the type has an error.
pub(crate) fn wrapper_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
) -> Result<IsoType, ()> {
    let declared = declared_wrapper_payload(db, client, record.name()).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

/// The payload of a variant, which is `Unit` if it declares none. `Err` when
/// the definition has no such variant, or when the type has an error.
pub(crate) fn variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
    variant: VariantName,
) -> Result<IsoType, ()> {
    let declared = declared_variant_payload(db, client, record.name(), variant).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

/// `Err` when the definition has no such key, or when the type has an error.
pub(crate) fn record_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
    key: ValueKeyName,
) -> Result<IsoType, ()> {
    let declared = declared_key_type(db, client, record.name(), key).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

/// The type of a member of `record`, whose definition writes `declared`.
fn with_type_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declared: &IsoType,
    record: &EntityType,
) -> Result<IsoType, ()> {
    named_type_parameters(db, client, record.name())
        .and_then(|parameters| declared.with_arguments(parameters, record.arguments()))
        .ok_or(())
}

#[memo]
fn declared_wrapper_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Result<IsoType, ()> {
    let definition = entity_definitions(db, client, entity).next().ok_or(())?;
    let Ok(ConstructorShape::Wrapper(payload)) = definition.body else {
        return ().wrap_err();
    };
    resolve_payload(db, client, definition.type_parameters.reference(), payload)
}

#[memo]
fn declared_variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> Result<IsoType, ()> {
    let definition = entity_definitions(db, client, entity).next().ok_or(())?;
    let Ok(ConstructorShape::Enum(variants)) = definition.body.as_ref() else {
        return ().wrap_err();
    };
    match variants.declared(variant.reference()).ok_or(())? {
        Some(payload) => resolve_payload(
            db,
            client,
            definition.type_parameters.reference(),
            payload.dereference(),
        ),
        None => unit_type().wrap_ok(),
    }
}

#[memo]
fn declared_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Result<IsoType, ()> {
    let definition = entity_definitions(db, client, entity).next().ok_or(())?;
    let entry = record_keys(definition.literal.item, key).next().ok_or(())?;
    resolve_member(
        db,
        client,
        definition.type_parameters.reference(),
        entry.type_.reference(),
    )
}

fn resolve_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Result<Box<Slice<TypeParameterName>>, ()>,
    payload: &WrappedType,
) -> Result<IsoType, ()> {
    resolve_wrapper(payload, &|annotation| {
        resolve_member(db, client, type_parameters, annotation).ok()
    })
    .ok_or(())
}

fn resolve_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Result<Box<Slice<TypeParameterName>>, ()>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, ()> {
    let type_parameters = type_parameters.as_ref().map_err(Postfix::dereference)?;
    resolve_type_with(db, client, type_parameters, annotation, &mut |_| {}).map_err(|_| ())
}
