use std::collections::BTreeMap;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{EntityHead, EntityType, IsoType, TypeParameterName, unit_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    EntityBody, EntityDeclaration, MissingBody, Slot, TypeAnnotation, UnparsedChunkItems,
    WrappedType, canonical_entity_name, canonical_type, complete, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{resolve_type_with, resolve_wrapper, type_parameter_names};
use crate::declaration_index::literals_declaring_entity;
use crate::directive_set::{RecordKeyDirectiveSet, record_key_directive_set, written_description};
use crate::schema::{
    CompletionCandidate, EntityKeyword, EntityLiteral, VariantCandidate, declared_keys, keyword_of,
    literal_item, variants,
};
use crate::{ClientId, CompilationProfile, IsographDb};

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
    let source = entity_source(db, client, name)?;
    EntityDefinition {
        type_parameters: source.type_parameters(),
        body: source.body(),
    }
    .wrap_some()
}

pub fn entity_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<DescriptionValue> {
    entity_source(db, client, name)?.description()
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

/// The first definition of an entity, which is the one that the compiler uses.
/// The methods return names, types and texts, and no syntax nodes.
#[derive(Clone, Copy)]
pub(crate) struct EntitySource<'db> {
    declaration: &'db EntityDeclaration,
}

/// `None` when the entity is not defined.
pub(crate) fn entity_source<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntitySource<'_>> {
    let declaration = entity_definitions(db, client, name).next()?.item;
    EntitySource { declaration }.wrap_some()
}

impl EntitySource<'_> {
    fn description(self) -> Option<DescriptionValue> {
        written_description(self.declaration.directive_set.as_ref())
    }

    /// `Err` when the list did not parse.
    fn type_parameters(self) -> Result<Box<Slice<TypeParameterName>>, ()> {
        declared_type_parameters(self.declaration)
    }

    /// `None` when text in the list did not parse. That text can hold a type
    /// parameter.
    pub(crate) fn complete_type_parameters(self) -> Option<()> {
        let Some(list) = self.declaration.type_parameters.as_ref() else {
            return ().wrap_some();
        };
        complete(list.as_ref().ok()?.item.0.iter())
    }

    /// The name and the type parameters, like `Pair<T>`.
    pub(crate) fn text(self) -> String {
        canonical_entity_name(self.declaration)
    }

    /// `Err` when nothing that parsed follows `struct` or `enum`.
    fn body(self) -> Result<ConstructorShape, MissingBody> {
        declared_body(self.declaration).map(ConstructorShape::without_payloads)
    }

    /// The key with `@id`. `None` when no key has it. `Err` when no key has it
    /// and a part that could declare it did not parse.
    pub(crate) fn id_key(self) -> DiagnosticResult<Option<ValueKeyName>> {
        declared_id_key(self.declaration)
    }

    /// The keys that a value writes, by name, with the types as they are
    /// written.
    pub(crate) fn keys(self) -> Vec<CompletionCandidate<ValueKeyName>> {
        let mut candidates = BTreeMap::new();
        declared_keys(self.declaration).for_each(|key| {
            candidates
                .entry(key.key.item.0)
                .or_insert_with(|| CompletionCandidate {
                    name: key.key.item.0,
                    description: written_description(key.directive_set.as_ref()),
                    detail: canonical_type(key.type_.item.reference()).wrap_some(),
                });
        });
        candidates.into_values().collect()
    }

    /// The variants, by name, with the payloads as they are written.
    pub(crate) fn variants(self) -> Vec<VariantCandidate> {
        declared_variants(self.declaration)
    }

    fn wrapper_type<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Result<IsoType, ()> {
        let Ok(ConstructorShape::Wrapper(payload)) = declared_body(self.declaration) else {
            return ().wrap_err();
        };
        resolve_payload(db, client, self.declaration, payload)
    }

    fn variant_type<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        variant: VariantName,
    ) -> Result<IsoType, ()> {
        let Ok(ConstructorShape::Enum(variants)) = declared_body(self.declaration) else {
            return ().wrap_err();
        };
        match variants.declared(variant.reference()).ok_or(())? {
            Some(payload) => resolve_payload(db, client, self.declaration, payload),
            None => unit_type().wrap_ok(),
        }
    }

    fn key_type<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        key: ValueKeyName,
    ) -> Result<IsoType, ()> {
        let mut keys = declared_keys(self.declaration);
        let entry = keys.find(|entry| entry.key.item.0 == key).ok_or(())?;
        resolve_member(db, client, self.declaration, entry.type_.reference())
    }
}

fn declared_id_key(declaration: &EntityDeclaration) -> DiagnosticResult<Option<ValueKeyName>> {
    let unparsed = || {
        Diagnostic::new(
            format!("A key of `{}` did not parse.", declaration.name.item.0),
            None,
        )
    };
    let record = match declaration.body.as_ref() {
        None | Some(Err(MissingBody::Enum)) => return None.wrap_ok(),
        Some(Err(MissingBody::Struct)) => return unparsed().wrap_err(),
        Some(Ok(body)) => match body.item.reference() {
            EntityBody::Record(record) => record,
            EntityBody::Wrapper(_) | EntityBody::Enum(_) => return None.wrap_ok(),
        },
    };
    let id = items_that_parsed(record.0.reference())
        .map(|key| key.item.reference())
        .find(|key| matches!(record_key_directive_set(key), Ok(RecordKeyDirectiveSet::Id)));
    if let Some(id) = id {
        return id.key.item.0.wrap_some().wrap_ok();
    }
    complete(record.0.reference()).ok_or_else(unparsed)?;
    items_that_parsed(record.0.reference())
        .try_for_each(|key| record_key_directive_set(key.item.reference()).map(|_| ()))?;
    None.wrap_ok()
}

fn declared_variants(declaration: &EntityDeclaration) -> Vec<VariantCandidate> {
    let Ok(ConstructorShape::Enum(
        MemberNames::Complete(payloads) | MemberNames::Incomplete(payloads),
    )) = declared_body(declaration)
    else {
        return Vec::new();
    };
    payloads
        .into_iter()
        .map(|(name, payload)| VariantCandidate {
            candidate: CompletionCandidate {
                name,
                description: variants(declaration, name)
                    .next()
                    .and_then(|variant| written_description(variant.directive_set.as_ref())),
                detail: payload.and_then(written_type),
            },
            payload: payload.map(|_| ()),
        })
        .collect()
}

fn resolve_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    payload: &WrappedType,
) -> Result<IsoType, ()> {
    resolve_wrapper(payload, &|annotation| {
        resolve_member(db, client, declaration, annotation).ok()
    })
    .ok_or(())
}

fn resolve_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, ()> {
    let type_parameters = declared_type_parameters(declaration)?;
    resolve_type_with(
        db,
        client,
        type_parameters.reference(),
        annotation,
        &mut |_| {},
    )
    .map_err(|_| ())
}

/// The type in the parentheses of a wrapper or of a variant, as the definition
/// writes it. `None` when it did not parse.
pub(crate) fn written_type(payload: &WrappedType) -> Option<String> {
    resolve_wrapper(payload, &|annotation| {
        canonical_type(annotation.item.reference()).wrap_some()
    })
}

/// The literal of every definition of `name`, the first definition first.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntityLiteral<'_>> {
    literals_declaring_entity(db, client, name)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference())?.entity())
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
    entity_source(db, client, entity)
        .ok_or(())?
        .wrapper_type(db, client)
}

#[memo]
fn declared_variant_payload<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> Result<IsoType, ()> {
    entity_source(db, client, entity)
        .ok_or(())?
        .variant_type(db, client, variant)
}

#[memo]
fn declared_key_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Result<IsoType, ()> {
    entity_source(db, client, entity)
        .ok_or(())?
        .key_type(db, client, key)
}
