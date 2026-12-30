use std::collections::BTreeMap;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{EntityHead, EntityType, IsoType, TypeParameterName, unit_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, MissingBody, RecordDeclaration, Slot, TypeAnnotation,
    TypeParameterList, UnparsedChunkItems, WrappedType, canonical_type, complete,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{
    check_type, every_parameter_parsed, resolve_wrapper, type_parameter_names, unchecked_type,
};
use crate::declaration_index::definitions_of_entity;
use crate::directive_set::{RecordKeyDirectiveSet, record_key_directive_set, written_description};
use crate::field_declaration::parameter_names;
use crate::schema::{
    EntityKeyword, EntityLiteral, keyword_of, literal_item, member_key, unknown_entity_diagnostic,
};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralId, SelectableKey};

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

/// The first definition of an entity. It has no positions, and nobody has
/// checked that the entities in its types exist.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntityDefinition {
    description: Option<DescriptionValue>,
    /// `Err` when the list did not parse.
    type_parameters: Result<Box<Slice<TypeParameterName>>, ()>,
    /// `false` when text that did not parse can declare a type parameter.
    every_type_parameter_parsed: bool,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    body: Result<EntityDefinitionBody, MissingBody>,
}

/// A type that cannot be read is `Err`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum EntityDefinitionBody {
    Opaque,
    Wrapper(Result<IsoType, ()>),
    Struct {
        members: MemberNames<ValueKeyName, Result<IsoType, ()>>,
        /// The key with `@id`. `Err` when no key has it and a part that could
        /// declare it did not parse.
        id: Result<Option<ValueKeyName>, ()>,
    },
    /// `None` is a variant without a payload.
    Enum(MemberNames<VariantName, Option<Result<IsoType, ()>>>),
}

impl EntityDefinition {
    fn keys(&self) -> Option<&MemberNames<ValueKeyName, Result<IsoType, ()>>> {
        let Ok(EntityDefinitionBody::Struct { members, .. }) = self.body.as_ref() else {
            return None;
        };
        members.wrap_some()
    }

    fn variants(&self) -> Option<&MemberNames<VariantName, Option<Result<IsoType, ()>>>> {
        let Ok(EntityDefinitionBody::Enum(variants)) = self.body.as_ref() else {
            return None;
        };
        variants.wrap_some()
    }
}

fn definition_of_literal(declaration: &EntityDeclaration) -> EntityDefinition {
    let list = type_parameter_list(declaration);
    let scope = parameter_names(list).collect::<IndexSet<_>>();
    let member_type = |annotation: &WithSpan<TypeAnnotation>| {
        unchecked_type(scope.as_slice(), annotation.item.reference())
    };
    let payload_type = |payload: &WrappedType| {
        resolve_wrapper(payload, &|annotation| member_type(annotation).ok()).ok_or(())
    };
    let body = match declaration.body.as_ref() {
        None => EntityDefinitionBody::Opaque.wrap_ok(),
        Some(Err(missing)) => missing.dereference().wrap_err(),
        Some(Ok(body)) => match body.item.reference() {
            EntityBody::Wrapper(payload) => EntityDefinitionBody::Wrapper(payload_type(payload)),
            EntityBody::Record(record) => EntityDefinitionBody::Struct {
                members: member_names(record.0.as_slice(), |key| {
                    (key.key.item.0, member_type(key.type_.reference()))
                }),
                id: id_key(record),
            },
            EntityBody::Enum(variants) => {
                EntityDefinitionBody::Enum(member_names(variants.0.as_slice(), |variant| {
                    let payload = variant.payload.as_ref();
                    let payload = payload.map(|payload| payload_type(payload.item.reference()));
                    (variant.name.item.0, payload)
                }))
            }
        }
        .wrap_ok(),
    };
    EntityDefinition {
        description: written_description(declaration.directive_set.as_ref()),
        type_parameters: declared_type_parameters(declaration),
        every_type_parameter_parsed: every_parameter_parsed(list),
        body,
    }
}

fn id_key(record: &RecordDeclaration) -> Result<Option<ValueKeyName>, ()> {
    let keys = || items_that_parsed(record.0.reference()).map(|key| key.item.reference());
    let id =
        keys().find(|key| matches!(record_key_directive_set(key), Ok(RecordKeyDirectiveSet::Id)));
    if let Some(id) = id {
        return id.key.item.0.wrap_some().wrap_ok();
    }
    complete(record.0.reference()).ok_or(())?;
    if keys().any(|key| record_key_directive_set(key).is_err()) {
        return ().wrap_err();
    }
    None.wrap_ok()
}

/// `None` when the entity is not defined, as in each memo below.
#[memo]
fn entity_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityDefinition> {
    let source = entity_definitions(db, client, name).next()?;
    definition_of_literal(source.literal.item).wrap_some()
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

/// `false` when text that did not parse can declare a type parameter.
#[memo]
pub(crate) fn every_type_parameter_parsed<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    let definition = entity_definition(db, client, name).as_ref();
    definition.is_some_and(|definition| definition.every_type_parameter_parsed)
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
    let body = definition.body.as_ref().map_err(Postfix::dereference);
    body.map(|body| match body {
        EntityDefinitionBody::Opaque => ConstructorShape::Opaque,
        EntityDefinitionBody::Wrapper(_) => ConstructorShape::Wrapper(()),
        EntityDefinitionBody::Struct { members, .. } => {
            ConstructorShape::Record(members.map(|_| ()))
        }
        EntityDefinitionBody::Enum(variants) => {
            ConstructorShape::Enum(variants.map(|payload| payload.as_ref().map(|_| ())))
        }
    })
    .wrap_some()
}

#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityKeyword> {
    keyword_of(entity_body(db, client, name).as_ref()?).wrap_some()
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
            Err(MissingBody::Struct)
                | Ok(EntityDefinitionBody::Struct {
                    members: MemberNames::Incomplete(_),
                    ..
                })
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
        EntityDefinitionBody::Enum(variants) => variants
            .get(variant.reference())
            .map(|variant| variant.map(|payload| payload.as_ref().map(|_| ())))
            .ok_or(()),
        EntityDefinitionBody::Opaque
        | EntityDefinitionBody::Wrapper(_)
        | EntityDefinitionBody::Struct { .. } => None.wrap_ok(),
    }
}

#[memo]
pub fn entity_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<DescriptionValue> {
    entity_definition(db, client, name).as_ref()?.description
}

/// The key of `entity` that has `@id`. `None` when no key has it. `Err` when no
/// key has it and a part that could declare it did not parse.
#[memo]
pub(crate) fn id_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<Option<SelectableKey>> {
    let definition = entity_definition(db, client, entity).as_ref();
    let definition = definition.ok_or_else(|| unknown_entity_diagnostic(entity))?;
    let id = match definition.body.as_ref() {
        Ok(EntityDefinitionBody::Struct { id, .. }) => id.dereference(),
        Err(MissingBody::Struct) => ().wrap_err(),
        Ok(
            EntityDefinitionBody::Opaque
            | EntityDefinitionBody::Wrapper(_)
            | EntityDefinitionBody::Enum(_),
        )
        | Err(MissingBody::Enum) => None.wrap_ok(),
    };
    id.map_err(|()| Diagnostic::new(format!("A key of `{entity}` did not parse."), None))?
        .map(|key| member_key(db, client, entity, key.unchecked_conversion()))
        .wrap_ok()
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

/// One definition of an entity, with its literal.
pub(crate) struct EntitySource<'db> {
    pub literal: EntityLiteral<'db>,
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
                body: declared_body(declaration),
            }
            .wrap_some()
        })
}

/// `Err` when a part of the list did not parse.
pub(crate) fn declared_type_parameters(
    declaration: &EntityDeclaration,
) -> Result<Box<Slice<TypeParameterName>>, ()> {
    type_parameter_names(type_parameter_list(declaration)).map(IndexSet::into_boxed_slice)
}

fn type_parameter_list(declaration: &EntityDeclaration) -> Option<Result<&TypeParameterList, ()>> {
    declaration.type_parameters.as_ref().map(|list| match list {
        Ok(list) => list.item.reference().wrap_ok(),
        Err(()) => ().wrap_err(),
    })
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
    let definition = entity_definition(db, client, entity).as_ref().ok_or(())?;
    let Ok(EntityDefinitionBody::Wrapper(payload)) = definition.body.as_ref() else {
        return ().wrap_err();
    };
    checked_type(db, client, definition.type_parameters.reference(), payload)
}

#[memo]
fn declared_variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> Result<IsoType, ()> {
    let definition = entity_definition(db, client, entity).as_ref().ok_or(())?;
    let variants = definition.variants().ok_or(())?;
    match variants.declared(variant.reference()).ok_or(())? {
        Some(payload) => checked_type(db, client, definition.type_parameters.reference(), payload),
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
    let definition = entity_definition(db, client, entity).as_ref().ok_or(())?;
    let keys = definition.keys().ok_or(())?;
    let type_ = keys.declared(key.reference()).ok_or(())?;
    checked_type(db, client, definition.type_parameters.reference(), type_)
}

fn checked_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Result<Box<Slice<TypeParameterName>>, ()>,
    type_: &Result<IsoType, ()>,
) -> Result<IsoType, ()> {
    let type_parameters = type_parameters.as_ref().map_err(Postfix::dereference)?;
    let type_ = type_.as_ref().map_err(Postfix::dereference)?;
    check_type(db, client, type_parameters, type_).map_err(|_| ())
}
