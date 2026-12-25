use std::collections::BTreeMap;

use common_lang_types::{DescriptionValue, EntityName, ValueKeyName, VariantName};
use indexmap::{IndexSet, set::Slice};
use iso_types::{
    BuiltIn, EntityHead, EntityType, IsoType, Payload, Shape, TypeParameterName, built_in,
    unit_type, written_payload,
};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, MissingBody, Slot, TypeAnnotation, UnparsedChunkItems,
    WrappedType, canonical_type, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{resolve_type_with, resolve_wrapper, type_parameter_names};
use crate::declaration_index::{definitions_in_order, literals_declaring_entity};
use crate::directive_set::written_description;
use crate::schema::{EntityKeyword, EntityLiteral, keyword_of, literal_item, record_keys};
use crate::{ClientId, CompilationProfile, HostLanguage, IsographDb};

/// The first definition of an entity, without its description and without the
/// types of its members.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityDefinition {
    /// `Err` when the list did not parse.
    pub type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    pub body: Result<ConstructorShape, MissingBody>,
}

impl EntityDefinition {
    pub fn keyword(&self) -> EntityKeyword {
        keyword_of(self.body.reference())
    }
}

/// `None` when the entity is not defined.
#[memo]
pub fn entity_definition<TProfile: CompilationProfile>(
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
    let definition = entity_definition(db, client, name).as_ref()?;
    definition.type_parameters.as_deref().ok()
}

/// `None` when the entity is not defined, and `Err` when its type parameters
/// did not parse.
#[memo]
pub(crate) fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<EntityHead, ()>> {
    entity_definition(db, client, name)
        .as_ref()?
        .type_parameters
        .as_ref()
        .map(|parameters| EntityHead::new(name, parameters))
        .map_err(Postfix::dereference)
        .wrap_some()
}

/// One definition of an entity.
pub(crate) struct EntitySource<'db, THost: HostLanguage> {
    /// `None` when no file contains the definition.
    pub literal: Option<EntityLiteral<'db, THost>>,
    pub description: Option<DescriptionValue>,
    /// `Err` when the list did not parse.
    pub type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    pub body: Result<ConstructorShape<PayloadSource<'db>>, MissingBody>,
}

#[derive(Clone, Copy)]
pub(crate) enum PayloadSource<'db> {
    Annotation(&'db WrappedType),
    Type(&'db IsoType),
}

impl PayloadSource<'_> {
    /// The type as the definition writes it. `None` when it did not parse.
    pub fn written_type(self) -> Option<String> {
        match self {
            Self::Annotation(wrapped) => resolve_wrapper(wrapped, &|annotation| {
                canonical_type(annotation.item.reference()).wrap_some()
            }),
            Self::Type(ty) => ty.to_string().wrap_some(),
        }
    }
}

/// Every definition of `name`, the first definition first.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntitySource<'_, TProfile::HostLanguage>> {
    definitions_in_order(name, literals_declaring_entity(db, client, name)).filter_map(
        move |literal| match literal {
            None => built_in(name).map(built_in_source),
            Some(literal) => literal_item(db, literal)?.entity().map(declared_source),
        },
    )
}

fn built_in_source<THost: HostLanguage>(entry: &BuiltIn) -> EntitySource<'_, THost> {
    EntitySource {
        literal: None,
        description: entry.description.wrap_some(),
        type_parameters: entry.entity.type_parameters.clone().wrap_ok(),
        body: built_in_body(entry.entity.shape.reference()).wrap_ok(),
    }
}

fn declared_source<THost: HostLanguage>(
    literal: EntityLiteral<'_, THost>,
) -> EntitySource<'_, THost> {
    let declaration = literal.item;
    EntitySource {
        literal: literal.wrap_some(),
        description: written_description(declaration.directive_set.as_ref()),
        type_parameters: declared_type_parameters(declaration),
        body: declared_body(declaration),
    }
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

fn built_in_body(shape: &Shape) -> ConstructorShape<PayloadSource<'_>> {
    match shape {
        Shape::Opaque => ConstructorShape::Opaque,
        Shape::Struct(Payload::Wrapper(ty)) => ConstructorShape::Wrapper(PayloadSource::Type(ty)),
        Shape::Struct(Payload::Record(keys)) => ConstructorShape::Record(MemberNames::Complete(
            keys.keys().map(|key| (key.dereference(), ())).collect(),
        )),
        Shape::Enum(variants) => ConstructorShape::Enum(MemberNames::Complete(
            variants
                .iter()
                .map(|(name, payload)| {
                    (
                        name.dereference(),
                        written_payload(payload).map(PayloadSource::Type),
                    )
                })
                .collect(),
        )),
    }
}

pub(crate) fn declared_body(
    declaration: &EntityDeclaration,
) -> Result<ConstructorShape<PayloadSource<'_>>, MissingBody> {
    let Some(body) = declaration.body.as_ref() else {
        return ConstructorShape::Opaque.wrap_ok();
    };
    let body = body.as_ref().map_err(Postfix::dereference)?;
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => {
            ConstructorShape::Wrapper(PayloadSource::Annotation(wrapped))
        }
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
                    payload.map(|wrapped| PayloadSource::Annotation(wrapped.item.reference())),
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
    if every_item(slots).is_some() {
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
    let definition = entity_definition(db, client, name).as_ref()?;
    EntityType::declared(name, definition.type_parameters.as_ref().ok()?).wrap_some()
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
    entity_definition(db, client, record.name())
        .as_ref()
        .and_then(|definition| {
            let parameters = definition.type_parameters.as_ref().ok()?;
            declared.with_arguments(parameters, record.arguments())
        })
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
    let entry = definition
        .literal
        .and_then(|source| record_keys(source.item, key).next())
        .ok_or(())?;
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
    payload: PayloadSource<'_>,
) -> Result<IsoType, ()> {
    match payload {
        PayloadSource::Type(ty) => ty.clone().wrap_ok(),
        PayloadSource::Annotation(wrapped) => resolve_wrapper(wrapped, &|annotation| {
            resolve_member(db, client, type_parameters, annotation).ok()
        })
        .ok_or(()),
    }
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
