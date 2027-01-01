use std::collections::BTreeMap;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{EntityHead, EntityType, IsoType, TypeParameterName, unit_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, MissingBody, RecordDeclaration, Slot, TypeAnnotation,
    UnparsedChunkItems, WrappedType, complete, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{
    TypeParameterNames, check_type, every_parameter_parsed, names_that_parsed, resolve_wrapper,
    type_parameter_list, type_parameter_names, unchecked_type,
};
use crate::declaration_index::definitions_of_entity;
use crate::directive_set::{RecordKeyDirectiveSet, record_key_directive_set, written_description};
use crate::plugin::{
    Entity, ExportOfPlugin, PluginFile, PluginName, Struct, plugin_entity, plugin_entity_with_files,
};
use crate::schema::{
    CompletionCandidate, EntityKeyword, EntityLiteral, VariantCandidate, literal_item, member_key,
    unknown_entity_diagnostic,
};
use crate::{ClientId, CompilationProfile, IsographDb, LiteralId, SelectableKey};

/// Where an entity is defined. The order is the order of the definitions: the
/// first one of a name counts, and each later one is an error. A plugin is
/// first, so the error is at the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntityDefinitionId {
    Plugin(PluginName),
    /// A literal with `@readonly`.
    ReadOnly(LiteralId),
    Literal(LiteralId),
}

impl EntityDefinitionId {
    pub(crate) fn literal(self) -> Option<LiteralId> {
        match self {
            Self::Plugin(_) => None,
            Self::ReadOnly(literal) | Self::Literal(literal) => literal.wrap_some(),
        }
    }
}

/// The first definition of an entity, the same for every source. It has no
/// positions, and nobody has checked that the entities in its types exist.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntityDefinition {
    description: Option<DescriptionValue>,
    type_parameters: TypeParameterNames,
    /// `false` when text that did not parse can declare a type parameter.
    every_type_parameter_parsed: bool,
    /// `Err` when nothing that parsed follows `struct` or `enum`.
    body: Result<EntityDefinitionBody, MissingBody>,
}

/// A type that cannot be read is `Err`.
#[derive(Clone, Debug, PartialEq, Eq)]
enum EntityDefinitionBody {
    /// The type of the entity in the host language. `None` for an `entity`
    /// literal.
    Opaque(Option<ExportOfPlugin>),
    Wrapper(Result<IsoType, ()>),
    Struct(StructBody),
    Enum(MemberNames<VariantName, Variant>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StructBody {
    members: MemberNames<ValueKeyName, Member>,
    /// The key with `@id`. `Err` when no key has it and a part that could
    /// declare it did not parse.
    id: Result<Option<ValueKeyName>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    pub(crate) type_: Result<IsoType, ()>,
    pub(crate) description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Variant {
    /// `None` when the variant has no payload.
    payload: Option<Result<IsoType, ()>>,
    description: Option<DescriptionValue>,
}

impl EntityDefinition {
    fn keys(&self) -> Option<&MemberNames<ValueKeyName, Member>> {
        let Ok(EntityDefinitionBody::Struct(body)) = self.body.as_ref() else {
            return None;
        };
        body.members.reference().wrap_some()
    }

    fn variants(&self) -> Option<&MemberNames<VariantName, Variant>> {
        let Ok(EntityDefinitionBody::Enum(variants)) = self.body.as_ref() else {
            return None;
        };
        variants.wrap_some()
    }
}

fn definition_of_literal(declaration: &EntityDeclaration) -> EntityDefinition {
    let list = type_parameter_list(declaration.type_parameters.as_ref());
    let type_parameters = type_parameter_names(list);
    let scope = names_that_parsed(type_parameters.reference());
    let member_type =
        |annotation: &WithSpan<TypeAnnotation>| unchecked_type(scope, annotation.item.reference());
    let payload_type = |payload: &WrappedType| {
        resolve_wrapper(payload, &|annotation| member_type(annotation).ok()).ok_or(())
    };
    let body = match declaration.body.as_ref() {
        None => EntityDefinitionBody::Opaque(None).wrap_ok(),
        Some(Err(missing)) => missing.dereference().wrap_err(),
        Some(Ok(body)) => match body.item.reference() {
            EntityBody::Wrapper(payload) => EntityDefinitionBody::Wrapper(payload_type(payload)),
            EntityBody::Record(record) => EntityDefinitionBody::Struct(StructBody {
                members: member_names(record.0.as_slice(), |key| {
                    let member = Member {
                        type_: member_type(key.type_.reference()),
                        description: written_description(key.directive_set.as_ref()),
                    };
                    (key.key.item.0, member)
                }),
                id: id_key(record),
            }),
            EntityBody::Enum(variants) => {
                EntityDefinitionBody::Enum(member_names(variants.0.as_slice(), |variant| {
                    let payload = variant.payload.as_ref();
                    let member = Variant {
                        payload: payload.map(|payload| payload_type(payload.item.reference())),
                        description: written_description(variant.directive_set.as_ref()),
                    };
                    (variant.name.item.0, member)
                }))
            }
        }
        .wrap_ok(),
    };
    EntityDefinition {
        description: written_description(declaration.directive_set.as_ref()),
        type_parameters,
        every_type_parameter_parsed: every_parameter_parsed(list),
        body,
    }
}

fn definition_of_plugin_entity(plugin: PluginName, entity: &Entity) -> EntityDefinition {
    let body = match entity {
        Entity::Opaque(export) => {
            let export = export.dereference();
            EntityDefinitionBody::Opaque(ExportOfPlugin { plugin, export }.wrap_some())
        }
        Entity::Struct(Struct { id, members }) => {
            let id = id.as_ref().map(|(name, type_)| (name, type_));
            let members = members.iter().chain(id).map(|(name, type_)| {
                let member = Member {
                    type_: type_.clone().wrap_ok(),
                    description: None,
                };
                (name.dereference(), member)
            });
            EntityDefinitionBody::Struct(StructBody {
                members: MemberNames::Complete(members.collect()),
                id: id.map(|(name, _)| name.dereference()).wrap_ok(),
            })
        }
        Entity::Enum(variants) => {
            let variants = variants.iter().map(|(name, payload)| {
                let variant = Variant {
                    payload: payload.clone().map(Ok),
                    description: None,
                };
                (name.dereference(), variant)
            });
            EntityDefinitionBody::Enum(MemberNames::Complete(variants.collect()))
        }
    };
    EntityDefinition {
        description: None,
        type_parameters: IndexSet::new().into_boxed_slice().wrap_ok(),
        every_type_parameter_parsed: true,
        body: body.wrap_ok(),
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
    let first = definitions_of_entity(db, client, name).first()?;
    match first.dereference() {
        EntityDefinitionId::Plugin(plugin) => plugin_entity(db, client, plugin, name)
            .as_ref()
            .ok()?
            .as_ref()
            .map(|entity| definition_of_plugin_entity(plugin, entity)),
        EntityDefinitionId::ReadOnly(literal) | EntityDefinitionId::Literal(literal) => {
            let literal = literal_item(db, literal)?.entity()?;
            definition_of_literal(literal.item).wrap_some()
        }
    }
}

/// Whether the project, a plugin or the compiler defines the type `name`.
#[memo]
pub fn entity_is_defined<TProfile: CompilationProfile>(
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
    let names = definition.type_parameters.clone();
    names.map_err(|_| ()).wrap_some()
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
        EntityDefinitionBody::Opaque(_) => ConstructorShape::Opaque,
        EntityDefinitionBody::Wrapper(_) => ConstructorShape::Wrapper,
        EntityDefinitionBody::Struct(body) => ConstructorShape::Record(body.members.map(|_| ())),
        EntityDefinitionBody::Enum(variants) => {
            ConstructorShape::Enum(variants.map(|variant| variant.payload.as_ref().map(|_| ())))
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
    match entity_definition(db, client, name).as_ref()?.body.as_ref() {
        Ok(EntityDefinitionBody::Opaque(_)) => EntityKeyword::Entity,
        Ok(EntityDefinitionBody::Wrapper(_) | EntityDefinitionBody::Struct(_))
        | Err(MissingBody::Struct) => EntityKeyword::Struct,
        Ok(EntityDefinitionBody::Enum(_)) | Err(MissingBody::Enum) => EntityKeyword::Enum,
    }
    .wrap_some()
}

/// The export of a plugin that is the type of the opaque entity `name` in the
/// host language. `None` for an `entity` literal.
#[memo]
pub fn opaque_entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<ExportOfPlugin> {
    match entity_definition(db, client, name).as_ref()?.body.as_ref() {
        Ok(EntityDefinitionBody::Opaque(export)) => export.dereference(),
        Ok(_) | Err(_) => None,
    }
}

/// The files that a plugin returns with the entity `name`.
pub fn entity_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<(PluginName, &[PluginFile<TProfile::HostLanguage>])> {
    let definitions = definitions_of_entity(db, client, name);
    let Some(EntityDefinitionId::Plugin(plugin)) = definitions.first().copied() else {
        return None;
    };
    let entity = plugin_entity_with_files(db, client, plugin, name);
    let entity = entity.as_ref().ok()?.as_ref()?;
    (plugin, entity.files.as_slice()).wrap_some()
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
                | Ok(EntityDefinitionBody::Struct(StructBody {
                    members: MemberNames::Incomplete(_),
                    ..
                }))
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
            .map(|variant| variant.map(|variant| variant.payload.as_ref().map(|_| ())))
            .ok_or(()),
        EntityDefinitionBody::Opaque(_)
        | EntityDefinitionBody::Wrapper(_)
        | EntityDefinitionBody::Struct(_) => None.wrap_ok(),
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
        Ok(EntityDefinitionBody::Struct(body)) => body.id,
        Err(MissingBody::Struct) => ().wrap_err(),
        Ok(
            EntityDefinitionBody::Opaque(_)
            | EntityDefinitionBody::Wrapper(_)
            | EntityDefinitionBody::Enum(_),
        )
        | Err(MissingBody::Enum) => None.wrap_ok(),
    };
    id.map_err(|()| Diagnostic::new(format!("A key of `{entity}` did not parse."), None))?
        .map(|key| member_key(db, client, entity, key.unchecked_conversion()))
        .wrap_ok()
}

/// The first key called `key`. `None` also when the entity has no such key.
#[memo]
pub(crate) fn declared_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Option<Member> {
    let keys = entity_definition(db, client, entity).as_ref()?.keys()?;
    keys.declared(key.reference()).cloned()
}

/// What a hover shows about a key of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySignature {
    /// The parent with its type parameters, like `Pair<T>`.
    pub parent: String,
    /// `None` when the type did not parse, or when a type parameter in it has
    /// type arguments, like `T<String>`.
    pub type_: Option<String>,
    pub description: Option<DescriptionValue>,
}

#[memo]
pub fn key_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Option<KeySignature> {
    let keys = entity_definition(db, client, entity).as_ref()?.keys()?;
    let member = keys.declared(key.reference())?;
    let parent = declared_type(db, client, entity).as_ref();
    KeySignature {
        parent: parent.map_or_else(|| entity.to_string(), EntityType::to_string),
        type_: written_type(member.type_.reference()),
        description: member.description,
    }
    .wrap_some()
}

/// The keys that a value of `entity` writes, by name, with the types as they
/// are written.
#[memo]
pub fn keys_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Vec<CompletionCandidate<ValueKeyName>> {
    entity_definition(db, client, entity)
        .as_ref()
        .and_then(EntityDefinition::keys)
        .into_iter()
        .flat_map(MemberNames::parsed)
        .map(|(name, member)| CompletionCandidate {
            name: name.dereference(),
            description: member.description,
            detail: written_type(member.type_.reference()),
        })
        .collect()
}

/// A variant of `entity`, with the payload as it is written.
#[memo]
pub(crate) fn variant_candidate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> Option<VariantCandidate> {
    let variants = entity_definition(db, client, entity).as_ref()?.variants()?;
    let variant = variants.declared(name.reference())?;
    candidate_of_variant(name, variant).wrap_some()
}

/// The variants of the enum, by name, with the payloads as they are written.
#[memo]
pub fn variants_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Vec<VariantCandidate> {
    entity_definition(db, client, entity)
        .as_ref()
        .and_then(EntityDefinition::variants)
        .into_iter()
        .flat_map(MemberNames::parsed)
        .map(|(name, variant)| candidate_of_variant(name.dereference(), variant))
        .collect()
}

fn candidate_of_variant(name: VariantName, variant: &Variant) -> VariantCandidate {
    let payload = variant.payload.as_ref();
    VariantCandidate {
        candidate: CompletionCandidate {
            name,
            description: variant.description,
            detail: payload.and_then(written_type),
        },
        payload: payload.map(|_| ()),
    }
}

fn written_type(type_: &Result<IsoType, ()>) -> Option<String> {
    type_.as_ref().ok().map(IsoType::to_string)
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

/// The literals that define `name`, the first definition first.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntityLiteral<'_>> {
    definitions_of_entity(db, client, name)
        .iter()
        .filter_map(|definition| literal_item(db, definition.literal()?)?.entity())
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
    let variant = variants.declared(variant.reference()).ok_or(())?;
    match variant.payload.as_ref() {
        Some(payload) => checked_type(db, client, definition.type_parameters.reference(), payload),
        None => unit_type().wrap_ok(),
    }
}

/// The type of the member `key` of the struct `entity`, such as `Number` for
/// `lat` of `struct Location { lat: Number, lng: Number }`. `entity_body`
/// returns the names of the members. `Err` if `entity` is not a struct with
/// this member, or if the type of the member has an error.
#[memo]
pub fn declared_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Result<IsoType, ()> {
    let definition = entity_definition(db, client, entity).as_ref().ok_or(())?;
    let keys = definition.keys().ok_or(())?;
    let member = keys.declared(key.reference()).ok_or(())?;
    checked_type(
        db,
        client,
        definition.type_parameters.reference(),
        member.type_.reference(),
    )
}

fn checked_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &TypeParameterNames,
    type_: &Result<IsoType, ()>,
) -> Result<IsoType, ()> {
    let type_parameters = type_parameters.as_ref().map_err(|_| ())?;
    let type_ = type_.as_ref().map_err(Postfix::dereference)?;
    check_type(db, client, type_parameters, type_).map_err(|_| ())
}
