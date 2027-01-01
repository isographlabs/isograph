use std::collections::BTreeMap;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{
    EntityHead, EntityType, FieldType, IsoType, OpaqueBuiltIn, TypeParameterName,
    infallible_promise_type, unit_type,
};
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
use crate::directive_set::{
    EnumDirectiveSet, RecordKeyDirectiveSet, enum_directive_set, record_key_directive_set,
    written_description,
};
use crate::plugin::{
    self, Entity, Enum, ExportOfPlugin, PluginFile, PluginName, Struct, plugin_entity,
};
use crate::resolve_selection::payload_is_type_parameter;
use crate::schema::{
    CompletionCandidate, EntityKeyword, EntityLiteral, VariantCandidate, keyword_of_declaration,
    literal_item, member_key, unknown_entity_diagnostic,
};
use crate::selectable_definition::type_parameters_in;
use crate::{ClientId, CompilationProfile, IsographDb, LiteralId, SelectableKey};

/// The first definition of a name counts, and the order of the variants decides
/// which one is first. A plugin is first, so the error is at the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntityDefinitionId {
    Plugin(PluginName),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CanBeUnwrapped {
    Allowed,
    NotAllowed,
}

impl From<EnumDirectiveSet> for CanBeUnwrapped {
    fn from(directive_set: EnumDirectiveSet) -> Self {
        match directive_set {
            EnumDirectiveSet::Unwrappable => Self::Allowed,
            EnumDirectiveSet::None => Self::NotAllowed,
        }
    }
}

/// It has no positions, and nobody has checked that the entities in its types
/// exist.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityDefinition {
    description: Option<DescriptionValue>,
    type_parameters: TypeParameterNames,
    every_type_parameter_parsed: bool,
    body: Result<EntityDefinitionBody, MissingBody>,
    /// `Err` when a directive that could be `@unwrappable` did not parse.
    can_be_unwrapped: Result<CanBeUnwrapped, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EntityDefinitionBody {
    Opaque(Option<ExportOfPlugin>),
    Wrapper(Result<IsoType, ()>),
    Struct(StructBody),
    Enum(MemberNames<VariantName, Variant>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StructBody {
    members: MemberNames<ValueKeyName, Member>,
    /// `Err` when no key has `@id` and a part that could declare it did not
    /// parse.
    id: Result<Option<ValueKeyName>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Member {
    pub(crate) type_: Result<IsoType, ()>,
    pub(crate) description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Variant {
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

    /// The first rule of `@unwrappable` that the enum breaks. Without a
    /// variant, the error is about the directive.
    pub(crate) fn unwrappable_error(&self) -> Option<(Option<VariantName>, String)> {
        let Ok(CanBeUnwrapped::Allowed) = self.can_be_unwrapped else {
            return None;
        };
        let variants = self.variants()?;
        let of_directive = |message| (None, message).wrap_some();
        let type_parameters = self.type_parameters.as_ref().ok()?;
        if type_parameters.len() != 1 {
            let count = type_parameters.len();
            return of_directive(format!("Expected one type parameter, found {count}."));
        }
        let type_parameter = type_parameters[0];
        let MemberNames::Complete(variants) = variants else {
            return None;
        };
        if variants.len() != 2 {
            let count = variants.len();
            return of_directive(format!("Expected two variants, found {count}."));
        }
        let (unwrapped, other) = variants
            .iter()
            .filter_map(|(name, variant)| (name, variant.payload.as_ref()?).wrap_some())
            .map(|(name, payload)| (name, payload.as_ref().ok()?).wrap_some())
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .partition::<Vec<_>, _>(|(_, payload)| {
                payload.dereference() == IsoType::Parameter(type_parameter).reference()
            });
        if unwrapped.len() != 1 {
            let count = unwrapped.len();
            return of_directive(format!(
                "Expected one variant with the payload `{type_parameter}`, found {count}."
            ));
        }
        let (name, payload) = other.first()?;
        type_parameters_in(FieldType::from((*payload).clone()).reference())
            .contains(type_parameter.reference())
            .to_option()
            .map(|()| {
                let message =
                    format!("Expected a type without `{type_parameter}`, found `{payload}`.");
                (name.dereference().dereference().wrap_some(), message)
            })
    }
}

pub(crate) fn definition_of_literal(declaration: &EntityDeclaration) -> EntityDefinition {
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
    let built_in = OpaqueBuiltIn::of_entity(declaration.name.item.0);
    let can_be_unwrapped = match (keyword_of_declaration(declaration), built_in) {
        (EntityKeyword::Enum, _) => enum_directive_set(declaration)
            .map(CanBeUnwrapped::from)
            .map_err(|_| ()),
        (EntityKeyword::Entity, Some(OpaqueBuiltIn::Cell)) => CanBeUnwrapped::Allowed.wrap_ok(),
        (EntityKeyword::Entity | EntityKeyword::Struct, _) => CanBeUnwrapped::NotAllowed.wrap_ok(),
    };
    EntityDefinition {
        description: written_description(declaration.directive_set.as_ref()),
        type_parameters,
        every_type_parameter_parsed: every_parameter_parsed(list),
        body,
        can_be_unwrapped,
    }
}

pub(crate) fn definition_of_plugin_entity(plugin: PluginName, entity: &Entity) -> EntityDefinition {
    let can_be_unwrapped = match entity.body.reference() {
        plugin::EntityBody::Enum(Enum { directive_set, .. }) => directive_set.dereference().to(),
        plugin::EntityBody::Opaque(_)
        | plugin::EntityBody::Wrapper(_)
        | plugin::EntityBody::Struct(_) => CanBeUnwrapped::NotAllowed,
    };
    let body = match entity.body.reference() {
        plugin::EntityBody::Opaque(export) => {
            let export = export.dereference();
            EntityDefinitionBody::Opaque(ExportOfPlugin { plugin, export }.wrap_some())
        }
        plugin::EntityBody::Wrapper(payload) => {
            EntityDefinitionBody::Wrapper(payload.clone().wrap_ok())
        }
        plugin::EntityBody::Struct(Struct { id, members }) => {
            let id = id.as_ref().map(|(name, member)| (name, member));
            let members = members.iter().chain(id).map(|(name, member)| {
                let member = Member {
                    type_: member.type_.clone().wrap_ok(),
                    description: member.description,
                };
                (name.dereference(), member)
            });
            EntityDefinitionBody::Struct(StructBody {
                members: MemberNames::Complete(members.collect()),
                id: id.map(|(name, _)| name.dereference()).wrap_ok(),
            })
        }
        plugin::EntityBody::Enum(Enum { variants, .. }) => {
            let variants = variants.iter().map(|(name, variant)| {
                let variant = Variant {
                    payload: variant.payload.clone().map(Ok),
                    description: variant.description,
                };
                (name.dereference(), variant)
            });
            EntityDefinitionBody::Enum(MemberNames::Complete(variants.collect()))
        }
    };
    let type_parameters = entity.type_parameters.iter().copied();
    EntityDefinition {
        description: entity.description,
        type_parameters: type_parameters
            .collect::<IndexSet<_>>()
            .into_boxed_slice()
            .wrap_ok(),
        every_type_parameter_parsed: true,
        body: body.wrap_ok(),
        can_be_unwrapped: can_be_unwrapped.wrap_ok(),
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

#[memo]
fn entity_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityDefinition> {
    let first = definitions_of_entity(db, client, name).first()?;
    match first.dereference() {
        EntityDefinitionId::Plugin(plugin) => plugin_entity(db, client, plugin, name)
            .ok()?
            .map(|entity| definition_of_plugin_entity(plugin, entity.value.reference())),
        EntityDefinitionId::ReadOnly(literal) | EntityDefinitionId::Literal(literal) => {
            let literal = literal_item(db, literal)?.entity()?;
            definition_of_literal(literal.item).wrap_some()
        }
    }
}

#[memo]
pub(crate) fn entity_is_defined<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    entity_definition(db, client, name).is_some()
}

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

pub fn entity_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<(PluginName, Vec<PluginFile<TProfile::HostLanguage>>)> {
    let definitions = definitions_of_entity(db, client, name);
    let Some(EntityDefinitionId::Plugin(plugin)) = definitions.first().copied() else {
        return None;
    };
    let entity = plugin_entity(db, client, plugin, name).ok()??;
    (plugin, entity.files).wrap_some()
}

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

#[memo]
pub(crate) fn can_be_unwrapped<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Result<CanBeUnwrapped, ()>> {
    let definition = entity_definition(db, client, name).as_ref()?;
    definition.can_be_unwrapped.wrap_some()
}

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySignature {
    pub parent: String,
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

#[memo]
pub(crate) fn declared_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityType> {
    EntityType::declared(name, named_type_parameters(db, client, name)?).wrap_some()
}

pub(crate) fn wrapper_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType<FieldType>,
) -> Result<FieldType, ()> {
    let declared = declared_wrapper_payload(db, client, record.name()).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

pub(crate) fn variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType<FieldType>,
    variant: VariantName,
) -> Result<FieldType, ()> {
    let declared = declared_variant_payload(db, client, record.name(), variant).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

pub(crate) fn record_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType<FieldType>,
    key: ValueKeyName,
) -> Result<FieldType, ()> {
    let declared = declared_key_type(db, client, record.name(), key).as_ref();
    with_type_arguments(db, client, declared.map_err(Postfix::dereference)?, record)
}

fn with_type_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declared: &IsoType,
    record: &EntityType<FieldType>,
) -> Result<FieldType, ()> {
    let declared = FieldType::from(declared.clone());
    named_type_parameters(db, client, record.name())
        .and_then(|parameters| declared.with_arguments(parameters, record.arguments()))
        .ok_or(())
}

#[memo]
pub(crate) fn declared_wrapper_payload<TProfile: CompilationProfile>(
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
pub(crate) fn declared_variant_payload<TProfile: CompilationProfile>(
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

/// The variants whose payload is the type argument of an enum with one, such as
/// `Ready` of `Async<T>`. `Cell` has none.
pub(crate) fn variants_with_type_argument<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> impl Iterator<Item = VariantName> {
    parsed_variants(db, client, entity)
        .filter(move |variant| payload_is_type_parameter(db, client, entity, *variant))
}

/// The variant with an `InfalliblePromise<Unit>`, such as `Pending` of
/// `Async<T>`.
pub(crate) fn variant_with_promise<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Option<VariantName> {
    let promise = infallible_promise_type(unit_type());
    parsed_variants(db, client, entity).find(|variant| {
        let payload = declared_variant_payload(db, client, entity, *variant);
        payload.as_ref() == Ok(promise.reference())
    })
}

fn parsed_variants<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> impl Iterator<Item = VariantName> {
    let variants = match entity_body(db, client, entity) {
        Some(Ok(ConstructorShape::Enum(variants))) => variants.parsed().wrap_some(),
        _ => None,
    };
    variants.into_iter().flat_map(BTreeMap::keys).copied()
}

#[memo]
pub(crate) fn declared_key_type<TProfile: CompilationProfile>(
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
    check_type(
        db,
        client,
        type_parameters,
        FieldType::from(type_.clone()).reference(),
    )
    .map(|()| type_.clone())
    .map_err(|_| ())
}
