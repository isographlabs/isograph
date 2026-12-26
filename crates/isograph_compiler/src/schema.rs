use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, LoadableText,
    RelativePathToSourceFile, SelectableName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::string_key::Intern;
use iso_types::{
    BUILT_INS, EntityHead, EntityType, IsoType, Payload, Shape, TypeParameterName, built_in,
    written_payload,
};
use isograph_parser::{
    EntityBody, EntityDeclaration, IsoLiteralItem, MissingBody, RecordKeyDeclaration,
    TypeAnnotation, VariantDeclaration, canonical_entity_name, canonical_type, items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::{Span, WithSpan};

use crate::declaration::{
    resolve_payload, resolve_type_with, resolve_wrapper, resolved_type_parameters,
    unknown_entity_message,
};
use crate::declaration_index::{DeclaredName, declaration_index, literals_declaring};
use crate::directive_set::written_description;
use crate::field_declaration::{field_declaration_diagnostic, field_literal, field_target};
use crate::resolve_selection::{fields_with_literals, selected_field};
use crate::selectable_definition::SelectableDefinition;
use crate::validation::SelectableKey;
use crate::{
    ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteral, IsoLiteralStartIndex,
    IsographDb, LiteralId, LiteralSpan, NameProblem, fields_named, iso_literal, iso_literal_start,
    parsed_iso_literal,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub keyword: EntityKeyword,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub parent_entity: EntityName,
    pub key: SelectableKey,
    pub description: Option<DescriptionValue>,
    pub kind: SelectableKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    Opaque,
    To(Option<EntityName>),
}

impl SelectableKind {
    pub fn target_entity(self) -> Option<EntityName> {
        match self {
            SelectableKind::Opaque => None,
            SelectableKind::To(target) => target,
        }
    }
}

impl Selectable {
    pub fn target_entity(&self) -> Option<EntityName> {
        self.kind.target_entity()
    }
}

pub type LiteralContextOf<TProfile> =
    <<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::LiteralContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: FileSpan,
}

impl DefinitionLocation {
    /// The location of the name of a definition in an iso literal.
    pub fn of_name(
        path: RelativePathToSourceFile,
        literal_start: IsoLiteralStartIndex,
        name: span::Span,
    ) -> Self {
        DefinitionLocation {
            path,
            span: LiteralSpan(name).in_file(literal_start),
        }
    }
}

pub fn name_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: Span,
) -> Option<DefinitionLocation> {
    DefinitionLocation::of_name(literal.path, iso_literal_start(db, literal)?, name).wrap_some()
}

/// The location of each definition of `name`. A built-in entity has a
/// definition without a location, which is the first one.
pub fn entity_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    built_in(name).map(|_| None).into_iter().chain(
        std::iter::once_with(move || source_entity_definitions(db, client, name))
            .flatten()
            .map(move |source| name_location(db, source.id, source.item.name.location)),
    )
}

pub fn selectable_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = DefinitionLocation> {
    source_selectable_definitions(db, client, key)
        .filter_map(move |source| name_location(db, source.id, source.item.name().location))
}

/// The location of the name that `literal` declares, when `literal` declares a
/// selectable.
pub(crate) fn selectable_name_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<DefinitionLocation> {
    let source = literal_item(db, literal)?.selectable()?;
    name_location(db, literal, source.item.name().location)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct EntityMember {
    pub entity: EntityName,
    pub member: MemberName,
}

pub(crate) use iso_types::MemberName;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MemberType {
    Key((ValueKeyName, IsoType)),
    Variant((VariantName, IsoType)),
}

/// The definitions of the key `name` of `entity`, whose keys are those of its
/// first definition. A built-in key has no location.
pub fn value_key_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: ValueKeyName,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    let provided = built_in(entity)
        .and_then(|entry| provided_member(entry.entity.shape.reference(), MemberName::Key(name)))
        .map(|_| None);
    provided.into_iter().chain(
        std::iter::once_with(move || entity_literal(db, client, entity).ok().flatten())
            .flatten()
            .flat_map(move |source| {
                record_keys(source.item, name)
                    .map(move |entry| name_location(db, source.id, entry.key.location))
            }),
    )
}

/// The definitions of the variant `name` of `entity`, whose variants are those
/// of its first definition. A built-in variant has no location.
pub fn variant_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    let provided = built_in(entity)
        .and_then(|entry| {
            provided_member(entry.entity.shape.reference(), MemberName::Variant(name))
        })
        .map(|_| None);
    provided.into_iter().chain(
        std::iter::once_with(move || entity_literal(db, client, entity).ok().flatten())
            .flatten()
            .flat_map(move |source| {
                variants(source.item, name)
                    .map(move |variant| name_location(db, source.id, variant.name.location))
            }),
    )
}

fn provided_member(shape: &Shape, member: MemberName) -> Option<MemberType> {
    match (shape, member) {
        (Shape::Struct(Payload::Record(keys)), MemberName::Key(key)) => {
            MemberType::Key((key, keys.get(key.reference())?.clone()))
        }
        (Shape::Enum(variants), MemberName::Variant(name)) => {
            MemberType::Variant((name, variants.get(name.reference())?.clone()))
        }
        _ => return None,
    }
    .wrap_some()
}

fn record_keys(
    declaration: &EntityDeclaration,
    key: ValueKeyName,
) -> impl Iterator<Item = &RecordKeyDeclaration> {
    declared_keys(declaration).filter(move |entry| entry.key.item.0 == key)
}

fn declared_keys(declaration: &EntityDeclaration) -> impl Iterator<Item = &RecordKeyDeclaration> {
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Record(record) => record.wrap_some(),
            EntityBody::Wrapper(_) | EntityBody::Enum(_) => None,
        })
        .flat_map(|record| items_that_parsed(record.0.reference()))
        .map(|entry| entry.item.reference())
}

fn variants(
    declaration: &EntityDeclaration,
    name: VariantName,
) -> impl Iterator<Item = &VariantDeclaration> {
    declared_variants(declaration).filter(move |variant| variant.name.item.0 == name)
}

fn declared_variants(declaration: &EntityDeclaration) -> impl Iterator<Item = &VariantDeclaration> {
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Enum(variants) => variants.wrap_some(),
            EntityBody::Record(_) | EntityBody::Wrapper(_) => None,
        })
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .map(|variant| variant.item.reference())
}

#[memo]
pub fn variant_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> Option<(String, Option<String>, Option<DescriptionValue>)> {
    let Some(literal) = entity_literal(db, client, entity).ok()? else {
        let member = EntityMember {
            entity,
            member: MemberName::Variant(name),
        };
        let (parent, MemberType::Variant((_, payload))) =
            member_type(db, client, member).as_ref()?
        else {
            return None;
        };
        return (
            parent.to_string(),
            written_payload(payload).map(ToString::to_string),
            None,
        )
            .wrap_some();
    };
    let variant = variants(literal.item, name).next()?;
    variant_signature_of_declaration(literal.item, variant).wrap_some()
}

pub fn variant_signature_of_declaration(
    parent: &EntityDeclaration,
    variant: &VariantDeclaration,
) -> (String, Option<String>, Option<DescriptionValue>) {
    let candidate = variant_candidate(variant);
    (
        canonical_entity_name(parent),
        candidate.detail,
        candidate.description,
    )
}

fn variant_candidate(variant: &VariantDeclaration) -> CompletionCandidate<VariantName> {
    let payload = variant.payload.as_ref().and_then(|wrapped| {
        resolve_wrapper(wrapped.item.reference(), &|annotation| {
            canonical_type(annotation.item.reference()).wrap_some()
        })
    });
    CompletionCandidate {
        name: variant.name.item.0,
        detail: payload,
        description: written_description(variant.directive_set.as_ref()),
    }
}

/// What a hover shows about a key of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeySignature {
    /// The parent as its declaration writes it, like `Pair<T>`.
    pub parent: String,
    pub type_: String,
    pub description: Option<DescriptionValue>,
}

pub fn key_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Option<KeySignature> {
    let literal = entity_literal(db, client, entity).ok()??;
    let declaration = record_keys(literal.item, key).next()?;
    key_signature_of_declaration(literal.item, declaration).wrap_some()
}

pub fn key_signature_of_declaration(
    parent: &EntityDeclaration,
    key: &RecordKeyDeclaration,
) -> KeySignature {
    KeySignature {
        parent: canonical_entity_name(parent),
        type_: canonical_type(key.type_.item.reference()),
        description: written_description(key.directive_set.as_ref()),
    }
}

#[memo]
pub(crate) fn member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<(EntityType, MemberType)> {
    let parent = |parameters: &Slice<TypeParameterName>| {
        EntityHead::resolve(member.entity, || parameters.wrap_some())?
            .apply::<()>(
                parameters
                    .iter()
                    .copied()
                    .map(IsoType::Parameter)
                    .map(Ok)
                    .collect(),
            )
            .ok()?
            .ok()
    };
    let Some(literal) = entity_literal(db, client, member.entity).ok()? else {
        let entry = built_in(member.entity)?;
        return (
            parent(entry.entity.type_parameters.as_ref())?,
            provided_member(entry.entity.shape.reference(), member.member)?,
        )
            .wrap_some();
    };
    let parameters = resolved_type_parameters(literal.item).ok()?;
    let resolve = |annotation: &WithSpan<TypeAnnotation>| {
        resolve_type_with(db, client, parameters.as_slice(), annotation, &mut |_| {}).ok()
    };
    let ty = match member.member {
        MemberName::Key(key) => {
            let entry = record_keys(literal.item, key).next()?;
            MemberType::Key((key, resolve(entry.type_.reference())?))
        }
        MemberName::Variant(name) => {
            let variant = variants(literal.item, name).next()?;
            let payload = resolve_payload(variant, resolve.reference())?;
            MemberType::Variant((name, payload))
        }
    };
    (parent(parameters.as_slice())?, ty).wrap_some()
}

#[memo]
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    if let Some(entry) = built_in(entity_name) {
        return Entity {
            name: entity_name,
            keyword: keyword_of_shape(entry.entity.shape.reference()),
            description: entry.description.wrap_some(),
        }
        .wrap_ok();
    }
    let source = first_entity_literal(db, client, entity_name)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))?;
    entity_of_declaration(source.item).wrap_ok()
}

pub fn entity_of_declaration(declaration: &EntityDeclaration) -> Entity {
    Entity {
        name: declaration.name.item.0,
        keyword: keyword_of(declaration),
        description: written_description(declaration.directive_set.as_ref()),
    }
}

fn unknown_entity_diagnostic(entity: EntityName) -> Diagnostic {
    Diagnostic::new(unknown_entity_message(entity), None)
}

#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Selectable> {
    field_literal(db, client, key)
        .map(|source| selectable_of_declaration(key, source.item))
        .ok_or_else(|| field_declaration_diagnostic(key))
}

#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<SelectableKind> {
    selectable_named(db, client, key)
        .clone_err()
        .map(|selectable| selectable.kind)
}

/// Each text of a top-level `fn`.
#[memo]
pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<LoadableText> {
    literals_declaring(db, client, DeclaredName::Loadable)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference()))
        .map(|source| loadable_text(source.literal.iso_literal_text.as_str()))
        .collect()
}

pub fn loadable_text(iso_literal_text: &str) -> LoadableText {
    iso_literal_text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .intern()
        .to()
}

#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    field_names(db, client)
        .iter()
        .flat_map(|name| fields_named(db, client, name.dereference()))
        .filter_map(|parent| parent.as_ref().ok())
        .filter(|candidate| candidate.overlaps.is_empty())
        .map(|candidate| candidate.key)
        .collect()
}

#[memo]
fn field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableName> {
    declaration_index(db, client)
        .keys()
        .filter_map(|name| match name {
            DeclaredName::Selectable(name) => name.dereference().wrap_some(),
            DeclaredName::Entity(_) | DeclaredName::Loadable => None,
        })
        .collect()
}

#[memo]
pub fn embedded_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    entity_names(db, client)
        .iter()
        .filter_map(|name| {
            let source = source_entity_definitions(db, client, name.dereference())
                .find(|source| source.literal.context.is_some())?;
            (name.dereference(), keyword_of(source.item)).wrap_some()
        })
        .collect()
}

#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    let declared = declaration_index(db, client)
        .keys()
        .filter_map(|name| match name {
            DeclaredName::Entity(name) => name.dereference().wrap_some(),
            DeclaredName::Selectable(_) | DeclaredName::Loadable => None,
        });
    BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .chain(declared)
        .collect()
}

pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)>> {
    entity_literal(db, client, name)
        .map(|source| {
            source.and_then(|literal| {
                (literal.id.path, literal.literal.context.as_ref()?).wrap_some()
            })
        })
        .map_err(|_| unknown_entity_diagnostic(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum EntityKeyword {
    Entity,
    Struct,
    Enum,
}

pub(crate) fn keyword_of_shape(shape: &Shape) -> EntityKeyword {
    match shape {
        Shape::Opaque => EntityKeyword::Entity,
        Shape::Struct(_) => EntityKeyword::Struct,
        Shape::Enum(_) => EntityKeyword::Enum,
    }
}

pub(crate) fn keyword_of(declaration: &EntityDeclaration) -> EntityKeyword {
    match declaration.body.as_ref() {
        None => EntityKeyword::Entity,
        Some(Err(MissingBody::Struct)) => EntityKeyword::Struct,
        Some(Err(MissingBody::Enum)) => EntityKeyword::Enum,
        Some(Ok(body)) => match body.item {
            EntityBody::Wrapper(_) | EntityBody::Record(_) => EntityKeyword::Struct,
            EntityBody::Enum(_) => EntityKeyword::Enum,
        },
    }
}

#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<EntityHead, NameProblem> {
    let parameters = entity_literal(db, client, name)
        .map_err(|()| NameProblem::UnknownEntity(name))?
        .map(|literal| resolved_type_parameters(literal.item))
        .transpose()?;
    EntityHead::resolve(name, || parameters.as_ref().map(IndexSet::as_slice))
        .ok_or(NameProblem::InvalidDeclaration(name))
}

/// The type parameters of an entity, as its definition names them.
pub fn named_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<IndexSet<TypeParameterName>, NameProblem> {
    if let Some(entry) = built_in(name) {
        return entry
            .entity
            .type_parameters
            .iter()
            .copied()
            .collect::<IndexSet<_>>()
            .wrap_ok();
    }
    let literal = first_entity_literal(db, client, name).ok_or(NameProblem::UnknownEntity(name))?;
    resolved_type_parameters(literal.item)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCandidate<Name = SelectableName> {
    pub name: Name,
    pub description: Option<DescriptionValue>,
    pub detail: Option<String>,
}

#[memo]
pub fn variants_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Vec<CompletionCandidate<VariantName>> {
    if let Some(entry) = built_in(entity) {
        let Shape::Enum(variants) = entry.entity.shape.reference() else {
            return Vec::new();
        };
        return variants
            .iter()
            .map(|(name, payload)| CompletionCandidate {
                name: name.dereference(),
                detail: written_payload(payload).map(ToString::to_string),
                description: None,
            })
            .collect();
    }
    let Some(literal) = first_entity_literal(db, client, entity) else {
        return Vec::new();
    };
    let mut candidates = BTreeMap::new();
    declared_variants(literal.item).for_each(|variant| {
        candidates
            .entry(variant.name.item.0)
            .or_insert_with(|| variant_candidate(variant));
    });
    candidates.into_values().collect()
}

/// The keys that a value of `entity` writes, by name.
#[memo]
pub fn keys_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> Vec<CompletionCandidate<ValueKeyName>> {
    let Ok(Some(literal)) = entity_literal(db, client, entity) else {
        return Vec::new();
    };
    let mut candidates = BTreeMap::new();
    declared_keys(literal.item).for_each(|key| {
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

/// The fields that a selection on `record` can name, by name, each with the
/// types that `record` gives to the type parameters of its parent.
pub(crate) fn fields_of_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
) -> impl Iterator<Item = (SelectableKey, BTreeMap<TypeParameterName, IsoType>)> {
    field_names(db, client)
        .iter()
        .filter_map(move |name| selected_field(db, client, record, name.dereference()))
}

#[memo]
pub fn selectables_for_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: IsoType,
) -> Vec<CompletionCandidate> {
    fields_of_record(db, client, record.reference())
        .filter_map(|(key, bindings)| {
            let selectable = selectable_named(db, client, key).as_ref().ok()?;
            let detail = field_target(db, client, key)
                .as_ref()
                .ok()
                .and_then(Option::as_ref)
                .map(|target| target.substitute(bindings.reference()).to_string())
                .or_else(|| selectable.target_entity().map(|name| name.to_string()));
            CompletionCandidate {
                name: key.selectable,
                description: selectable.description,
                detail,
            }
            .wrap_some()
        })
        .collect()
}

type EntityLiteral<'db, THost> = SourceIsoLiteralItem<'db, THost, &'db EntityDeclaration>;

pub(crate) fn entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<Option<EntityLiteral<'_, TProfile::HostLanguage>>, ()> {
    if built_in(name).is_some() {
        return None.wrap_ok();
    }
    first_entity_literal(db, client, name).map(Some).ok_or(())
}

pub(crate) fn first_entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityLiteral<'_, TProfile::HostLanguage>> {
    source_entity_definitions(db, client, name).next()
}

pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntityLiteral<'_, TProfile::HostLanguage>> {
    literals_declaring(db, client, DeclaredName::Entity(name))
        .iter()
        .filter_map(move |literal| literal_item(db, literal.dereference())?.entity())
}

/// The definitions of the field of `key`, the first one first. A definition
/// whose parent does not resolve has no key.
pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = SelectableLiteral<'_, TProfile::HostLanguage>> {
    let first = fields_named(db, client, key.selectable)
        .iter()
        .position(|parent| parent.as_ref().is_ok_and(|candidate| candidate.key == key));
    fields_with_literals(db, client, key.selectable)
        .enumerate()
        .filter_map(move |(index, (literal, parent))| {
            let first = first?;
            if index != first {
                parent
                    .as_ref()
                    .ok()?
                    .overlaps
                    .iter()
                    .find(|overlap| overlap.earlier == first)?;
            }
            literal_item(db, literal)?.selectable()
        })
}

pub(crate) struct SourceIsoLiteralItem<'db, THost: HostLanguage, TItem = &'db IsoLiteralItem> {
    pub id: LiteralId,
    pub literal: &'db IsoLiteral<THost::LiteralContext>,
    pub item: TItem,
}

pub(crate) type SelectableLiteral<'db, THost> =
    SourceIsoLiteralItem<'db, THost, SelectableDefinition<'db>>;

impl<'db, THost: HostLanguage> SourceIsoLiteralItem<'db, THost> {
    pub(crate) fn entity(self) -> Option<EntityLiteral<'db, THost>> {
        let IsoLiteralItem::Entity(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            id: self.id,
            literal: self.literal,
            item,
        }
        .wrap_some()
    }

    pub(crate) fn selectable(self) -> Option<SelectableLiteral<'db, THost>> {
        SourceIsoLiteralItem {
            id: self.id,
            literal: self.literal,
            item: SelectableDefinition::of_item(self.item)?,
        }
        .wrap_some()
    }
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    let source = iso_literal(db, literal).as_ref()?;
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    SourceIsoLiteralItem {
        id: literal,
        literal: source,
        item: source.declaration(parsed).ok()??,
    }
    .wrap_some()
}

fn selectable_of_declaration(
    key: SelectableKey,
    definition: SelectableDefinition<'_>,
) -> Selectable {
    Selectable {
        key,
        parent_entity: definition.parent_name(),
        description: definition.description(),
        kind: selectable_kind_of_declaration(definition),
    }
}

pub(crate) fn selectable_kind_of_declaration(
    definition: SelectableDefinition<'_>,
) -> SelectableKind {
    match definition.target_type() {
        None => SelectableKind::Opaque,
        Some(target) => {
            SelectableKind::To(target.ok().map(|annotation| annotation.item.name.item.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{
        EntityKeyword, SelectableKind, declared_field_keys, embedded_entity_names,
        entity_definition_locations, entity_named, loadable_literals, loadable_text,
        selectable_definition_locations, selectable_kind,
    };
    use crate::test_profile::{CLIENT, DEMO, DEMO_LOADABLE, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb};

    const KINDS: &str = "
        iso(`entity User`)
        iso(`field Root.plain`)
        iso(`field Root.user to User`)
    ";

    fn kind_of(selectable: &str) -> DiagnosticResult<SelectableKind> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Root", selectable);
        selectable_kind(db.reference(), CLIENT, key).clone()
    }

    fn selection_set_target_of(selectable: &str) -> DiagnosticResult<EntityName> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Root", selectable);
        let literal = crate::field_declaration::field_literal(db.reference(), CLIENT, key)
            .ok_or_else(|| crate::field_declaration::field_declaration_diagnostic(key))?;
        crate::selectable_for_path::selectable_target(literal.item)
            .map(|annotation| annotation.item.name.item.0)
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message, None)
    }

    #[test]
    fn the_kind_of_a_field_is_what_follows_its_name() {
        assert_eq!(kind_of("plain"), SelectableKind::Opaque.wrap_ok());
        assert_eq!(
            kind_of("user"),
            SelectableKind::To("User".intern().to::<EntityName>().wrap_some()).wrap_ok()
        );
        assert_eq!(
            kind_of("missing"),
            error("Field `Root.missing` is not defined.").wrap_err()
        );
    }

    #[test]
    fn the_selection_set_target_is_the_entity_or_why_there_is_none() {
        assert_eq!(
            selection_set_target_of("user"),
            "User".intern().to::<EntityName>().wrap_ok()
        );
        assert_eq!(
            selection_set_target_of("plain"),
            error("Field `Root.plain` has no target to select into.").wrap_err()
        );
        assert_eq!(
            selection_set_target_of("missing"),
            error("Field `Root.missing` is not defined.").wrap_err()
        );
    }

    #[test]
    fn an_entity_that_no_source_file_defines_is_undefined() {
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            assert_eq!(
                entity_definition_locations(db.reference(), CLIENT, "Missing".intern().to()).next(),
                None,
                "{files:?}"
            );
        }
    }

    /// The path of the first definition of `name` and the paths of the later
    /// ones.
    fn entity_definition_paths(
        files: &[(&str, &str)],
        name: &str,
    ) -> Option<(String, Vec<String>)> {
        let db = db_with(files);
        let mut paths = entity_definition_locations(db.reference(), CLIENT, name.intern().to())
            .flatten()
            .map(|location| location.path.to_string());
        (paths.next()?, paths.collect()).wrap_some()
    }

    #[test]
    fn an_unclosed_standalone_body_preserves_the_next_definition_location() {
        let text = "enum State {\n  Open @description(\"été\")\nstruct Cursor(String)";
        let db = db_with(&[("types.iso", text)]);
        let definition =
            entity_definition_locations(db.reference(), CLIENT, "Cursor".intern().to())
                .next()
                .flatten()
                .expect("the file declares Cursor after the unclosed enum");
        assert_eq!(&text[definition.span.0.as_usize_range()], "Cursor");
    }

    #[test]
    fn a_standalone_opaque_entity_reports_its_keyword_and_defines_no_type() {
        let text = "struct Cursor(String)\nentity User";
        let db = db_with(&[("types.iso", text)]);
        let errors = crate::iso_literal_validation_errors_in_file(
            db.reference(),
            CLIENT,
            source_path("types.iso"),
        )
        .as_deref()
        .expect("the fixture includes types.iso");
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].message,
            "An opaque entity needs a host type. Declare it in an embedded iso call."
        );
        assert_eq!(&text[errors[0].location.0.as_usize_range()], "entity");
        assert_eq!(
            entity_definition_locations(db.reference(), CLIENT, "User".intern().to()).next(),
            None
        );
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity User`) iso(`entity User`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definition_locations(db.reference(), CLIENT, "User".intern().to());
        assert_eq!(
            definitions
                .flatten()
                .map(|location| location.span.0.start as usize)
                .collect::<Vec<_>>(),
            vec![
                text.find("User").expect("the test writes User"),
                text.rfind("User").expect("the test writes User"),
            ]
        );
    }

    #[test]
    fn the_definitions_of_an_entity_in_several_files_are_in_path_order() {
        assert_eq!(
            entity_definition_paths(
                &[
                    ("src/c.ts", KINDS),
                    ("src/b.ts", "iso(`entity User`)"),
                    ("src/a.ts", KINDS),
                ],
                "User"
            ),
            (
                "src/a.ts".to_owned(),
                vec!["src/b.ts".to_owned(), "src/c.ts".to_owned()]
            )
                .wrap_some()
        );
    }

    #[test]
    fn a_selectable_that_no_source_file_defines_is_undefined() {
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            let key = key("Root", "missing");
            assert_eq!(
                selectable_definition_locations(db.reference(), CLIENT, key).next(),
                None,
                "{files:?}"
            );
        }
    }

    #[test]
    fn a_field_with_an_unparsed_target_keeps_its_name() {
        let db = db_with(&[("src/a.ts", "iso(`field Root.a to`)")]);
        let key = key("Root", "a");
        assert_eq!(
            selectable_kind(db.reference(), CLIENT, key),
            SelectableKind::To(None).wrap_ok().reference()
        );
    }

    #[test]
    fn the_first_definition_of_a_selectable_is_the_first_in_path_order() {
        let db = db_with(&[
            ("src/b.ts", "iso(`field Root.plain to Root`)"),
            ("src/a.ts", KINDS),
        ]);
        let key = key("Root", "plain");
        assert_eq!(
            selectable_definition_locations(db.reference(), CLIENT, key)
                .map(|location| location.path.to_string())
                .collect::<Vec<_>>(),
            ["src/a.ts", "src/b.ts"]
        );
        assert_eq!(
            selectable_kind(db.reference(), CLIENT, key),
            SelectableKind::Opaque.wrap_ok().reference()
        );
    }

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_LOADABLE)]);
        let entities = embedded_entity_names(db.reference(), CLIENT);
        for entity in ["President", "Int", "Name"] {
            assert!(
                entities.contains_key(entity.intern().to::<EntityName>().reference()),
                "{entity}"
            );
        }
        let fields = declared_field_keys(db.reference(), CLIENT);
        for field in [key("Root", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(field.reference()), "{}", field.selectable);
        }
        assert_eq!(
            loadable_literals(db.reference(), CLIENT),
            &BTreeSet::from([loadable_text("fn() => HomePage")])
        );
    }

    #[test]
    fn the_text_of_a_loadable_has_lf_line_ends() {
        let db = db_with(&[
            ("src/lf.ts", "iso(`\nfn() => HomePage`)"),
            ("src/crlf.ts", "iso(`\r\nfn() => HomePage`)"),
            ("src/cr.ts", "iso(`\rfn() => HomePage`)"),
        ]);
        assert_eq!(
            loadable_literals(db.reference(), CLIENT),
            &BTreeSet::from([loadable_text("\nfn() => HomePage")])
        );
    }

    #[test]
    fn a_literal_written_in_two_files_is_one_name_or_key() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity User`) iso(`field User.name`) iso(`field Root.user to User`)",
            ),
            (
                "src/b.ts",
                "iso(`entity User`) iso(`field Root.user to User`)",
            ),
        ]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::from([("User".intern().to::<EntityName>(), EntityKeyword::Entity)])
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::from([key("Root", "user"), key("User", "name")])
        );
    }

    #[test]
    fn the_keyword_of_an_embedded_entity_is_not_the_one_of_an_earlier_iso_file() {
        let db = db_with(&[
            ("src/a.iso", "struct User(Number)"),
            ("src/b.ts", "iso(`entity User`)"),
        ]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::from([("User".intern().to::<EntityName>(), EntityKeyword::Entity)])
        );
    }

    #[test]
    fn an_empty_project_has_three_empty_sets() {
        let db = db_with(&[]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::new()
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::new()
        );
        assert_eq!(loadable_literals(db.reference(), CLIENT), &BTreeSet::new());
    }

    static ENTITY_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn entity_exists<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> bool {
        ENTITY_READS.fetch_add(1, Ordering::SeqCst);
        entity_named(db, client, name).is_ok()
    }

    #[test]
    fn a_reader_of_an_entity_does_not_run_after_its_literal_moves() {
        let name = "User".intern().to::<EntityName>();
        let mut db = db_with(&[("src/a.ts", "iso(`entity User`)")]);
        entity_exists(db.reference(), CLIENT, name);
        db.insert_disk_file(source_path("src/a.ts"), "\niso(`entity User`)".to_owned());
        entity_exists(db.reference(), CLIENT, name);
        assert_eq!(ENTITY_READS.load(Ordering::SeqCst), 1);
    }
}
