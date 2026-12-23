use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, LoadableText,
    RelativePathToSourceFile, SelectableName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use intern::string_key::Intern;
use iso_types::{
    BUILT_INS, EntityHead, EntityType, IsoType, Payload, Shape, TypeParameterName, built_in,
};
use isograph_parser::{
    BracketError, EntityBody, EntityDeclaration, IsoLiteralItem, MissingBody, ParseError,
    ParsedIsoLiteral, RecordKeyDeclaration, SelectableDeclaration, TypeAnnotation,
    UnparsedChunkItems, VariantDeclaration, canonical_entity_name, canonical_type,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::declaration::{
    annotation_is_unparsed, parse_error_in, resolve_type_with, resolve_wrapper,
    resolved_type_parameters,
};
use crate::declaration_index::{DeclaredName, declaration_index, literals_declaring};
use crate::field_declaration::{
    field_declaration_diagnostic, field_target, target_detail_of_declaration,
};
use crate::resolve_selection::{loadable_resolution, selected_field};
use crate::validation::{SelectableKey, UnknownEntityError};
use crate::{
    ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteralExtraction,
    IsoLiteralStartIndex, IsographDb, LiteralId, LiteralSpan, LoadableKey, NameProblem,
    fields_named, parsed_iso_literals_in_file,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub keyword: EntityKeyword,
    pub description: Option<DescriptionValue>,
    pub definition: Option<DefinitionLocation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub parent_entity: EntityName,
    pub key: SelectableKey,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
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

/// Every definition of one name, in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definitions<T> {
    pub first: T,
    pub later: Vec<T>,
}

impl<T> Definitions<T> {
    /// `None` when the name has no definition.
    pub(crate) fn of(definitions: impl IntoIterator<Item = T>) -> Option<Self> {
        let mut definitions = definitions.into_iter();
        let first = definitions.next()?;
        Definitions {
            first,
            later: definitions.collect(),
        }
        .wrap_some()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::once(self.first.reference()).chain(self.later.iter())
    }
}

pub fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = Entity> {
    let provided = built_in(name).map(|entry| Entity {
        name,
        keyword: match entry.entity.shape {
            Shape::Opaque => EntityKeyword::Entity,
            Shape::Struct(_) => EntityKeyword::Struct,
            Shape::Enum(_) => EntityKeyword::Enum,
        },
        description: entry.description.wrap_some(),
        definition: None,
    });
    provided.into_iter().chain(
        std::iter::once_with(move || source_entity_definitions(db, client, name))
            .flatten()
            .map(move |literal| Entity {
                name,
                keyword: keyword_of(literal.item),
                description: literal
                    .item
                    .description
                    .map(|description| description.item.0),
                definition: DefinitionLocation::of_name(
                    literal.path,
                    literal.extraction.iso_literal_start_index,
                    literal.item.name.location,
                )
                .wrap_some(),
            }),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityMember {
    pub entity: EntityName,
    pub member: MemberName,
}

pub use iso_types::MemberName;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberType {
    Key((ValueKeyName, IsoType)),
    Variant((VariantName, Option<IsoType>)),
}

pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    let provided = built_in(member.entity)
        .and_then(|entry| provided_member(entry.entity.shape.reference(), member.member))
        .map(|_| None);
    provided.into_iter().chain(
        std::iter::once_with(move || source_entity_definitions(db, client, member.entity))
            .flatten()
            .flat_map(move |literal| {
                let locations: Box<dyn Iterator<Item = Span> + '_> = match member.member {
                    MemberName::Key(key) => record_keys(literal.item, key)
                        .map(|entry| entry.key.location)
                        .boxed(),
                    MemberName::Variant(name) => variants(literal.item, name)
                        .map(|entry| entry.name.location)
                        .boxed(),
                };
                locations.map(move |location| {
                    DefinitionLocation::of_name(
                        literal.path,
                        literal.extraction.iso_literal_start_index,
                        location,
                    )
                    .wrap_some()
                })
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
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Record(record) => record.wrap_some(),
            EntityBody::Wrapper(_) | EntityBody::Enum(_) => None,
        })
        .flat_map(|record| items_that_parsed(record.0.reference()))
        .filter(move |entry| entry.item.key.item.0 == key)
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
            payload.as_ref().map(ToString::to_string),
            None,
        )
            .wrap_some();
    };
    let variant = variants(literal.item, name).next()?;
    variant_signature_of_declaration(literal.item, variant, literal.parsed.errors.as_slice())
        .wrap_some()
}

pub fn variant_signature_of_declaration(
    parent: &EntityDeclaration,
    variant: &VariantDeclaration,
    errors: &[WithSpan<ParseError>],
) -> (String, Option<String>, Option<DescriptionValue>) {
    let candidate = variant_candidate(variant, errors);
    (
        canonical_entity_name(parent),
        candidate.detail,
        candidate.description,
    )
}

fn variant_candidate(
    variant: &VariantDeclaration,
    errors: &[WithSpan<ParseError>],
) -> CompletionCandidate<VariantName> {
    let payload = variant.payload.as_ref().and_then(|wrapped| {
        if parse_error_in(wrapped.location, errors).is_some() {
            return None;
        }
        resolve_wrapper(wrapped.item.reference(), &|annotation| {
            canonical_type(annotation.item.reference()).wrap_some()
        })
    });
    CompletionCandidate {
        name: variant.name.item.0,
        detail: payload,
        description: variant.description.map(|description| description.item.0),
    }
}

#[memo]
pub fn member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<(EntityType, MemberType)> {
    let parent = |parameters: &Slice<TypeParameterName>| {
        EntityHead::resolve(member.entity, || parameters.wrap_some())?
            .apply(parameters.iter().copied().map(IsoType::Parameter).collect())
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
    let errors = literal.parsed.errors.as_slice();
    let parameters = resolved_type_parameters(db, client, literal.item, errors).ok()?;
    let resolve = |annotation: &WithSpan<TypeAnnotation>| {
        if annotation_is_unparsed(annotation, errors).is_some() {
            return None;
        }
        resolve_type_with(db, client, parameters.as_slice(), annotation, &mut |_| {}).ok()
    };
    let ty = match member.member {
        MemberName::Key(key) => {
            let entry = record_keys(literal.item, key).next()?;
            MemberType::Key((key, resolve(entry.type_.reference())?))
        }
        MemberName::Variant(name) => {
            let variant = variants(literal.item, name).next()?;
            let payload = match variant.payload.as_ref() {
                Some(wrapped) => {
                    if parse_error_in(wrapped.location, errors).is_some() {
                        return None;
                    }
                    resolve_wrapper(wrapped.item.reference(), resolve.reference())?.wrap_some()
                }
                None => None,
            };
            MemberType::Variant((name, payload))
        }
    };
    (parent(parameters.as_slice())?, ty).wrap_some()
}

pub fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<Definitions<Selectable>> {
    Definitions::of(
        source_selectable_definitions(db, client, key)
            .map(|source| selectable_of_declaration(key, source)),
    )
}

#[memo]
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    entity_definitions(db, client, entity_name)
        .next()
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}

fn unknown_entity_diagnostic(entity: EntityName) -> Diagnostic {
    Diagnostic::new(UnknownEntityError(entity).to_string(), None)
}

#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Selectable> {
    source_selectable_definitions(db, client, key)
        .next()
        .map(|source| selectable_of_declaration(key, source))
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarationKeys<K> {
    pub(crate) keys: BTreeSet<K>,
    error: Option<Diagnostic>,
}

impl<K: Ord> DeclarationKeys<K> {
    fn of(results: impl Iterator<Item = DiagnosticResult<K>>) -> Self {
        let mut error = None;
        let keys = results
            .filter_map(|result| match result {
                Ok(key) => key.wrap_some(),
                Err(problem) => {
                    error.get_or_insert(problem);
                    None
                }
            })
            .collect();
        Self { keys, error }
    }

    pub fn checked(&self) -> DiagnosticResult<&BTreeSet<K>> {
        match self.error.as_ref() {
            Some(error) => error.clone().wrap_err(),
            None => self.keys.reference().wrap_ok(),
        }
    }
}

#[memo]
pub fn loadable_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationKeys<LoadableKey> {
    DeclarationKeys::of(loadable_literals(db, client).values().cloned())
}

/// The loadable that each text of a top-level `loadable` literal selects.
#[memo]
pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<LoadableText, DiagnosticResult<LoadableKey>> {
    literals_declaring(db, client, DeclaredName::Loadable)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference()))
        .filter_map(|source| {
            let IsoLiteralItem::Loadable(declaration) = source.item else {
                return None;
            };
            let unresolved = || {
                Diagnostic::new(
                    format!(
                        "The loadable for field `{}` could not be resolved.",
                        declaration.name.item.0
                    ),
                    None,
                )
            };
            let mut problem = None;
            let key = loadable_resolution(
                db,
                client,
                declaration,
                source.parsed.errors.as_slice(),
                &mut |error| {
                    problem.get_or_insert(error.item);
                },
            )
            .filter(|_| problem.is_none())
            .ok_or_else(|| {
                problem.map_or_else(unresolved, |error| Diagnostic::new(error.to_string(), None))
            });
            (
                loadable_text(source.extraction.iso_literal_text.as_str()),
                key,
            )
                .wrap_some()
        })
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
) -> DeclarationKeys<SelectableKey> {
    DeclarationKeys::of(
        field_names(db, client)
            .iter()
            .flat_map(|name| fields_named(db, client, name.dereference()))
            .filter_map(|field| match field.parent.as_ref() {
                Ok(candidate) => candidate
                    .overlaps
                    .is_empty()
                    .to_option()
                    .map(|()| candidate.key.wrap_ok()),
                Err(unresolved) => unresolved.diagnostic.clone().wrap_err().wrap_some(),
            }),
    )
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
                .find(|source| source.extraction.context.is_some())?;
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
                (literal.path, literal.extraction.context.as_ref()?).wrap_some()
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

fn keyword_of(declaration: &EntityDeclaration) -> EntityKeyword {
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
    let parameters = entity_literal(db, client, name)?
        .map(|literal| {
            crate::declaration::resolved_type_parameters(
                db,
                client,
                literal.item,
                literal.parsed.errors.as_slice(),
            )
        })
        .transpose()?;
    EntityHead::resolve(name, || parameters.as_ref().map(IndexSet::as_slice))
        .ok_or(NameProblem::InvalidDeclaration(name))
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Field `{key}` is defined more than once{}.",
    common_record_text(record.as_ref())
)]
pub struct DuplicateSelectableError {
    pub key: SelectableKey,
    pub earlier: DefinitionLocation,
    pub record: Option<iso_types::CommonRecord>,
}

fn common_record_text(record: Option<&iso_types::CommonRecord>) -> impl std::fmt::Display + '_ {
    std::fmt::from_fn(move |f| match record {
        None => ().wrap_ok(),
        Some(iso_types::CommonRecord::Exact(record)) => write!(
            f,
            ", and a record of type `{record}` matches this declaration and the earlier one"
        ),
        Some(iso_types::CommonRecord::Large) => {
            f.write_str(", and the same record can match this declaration and the earlier one")
        }
    })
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
                detail: payload.as_ref().map(ToString::to_string),
                description: None,
            })
            .collect();
    }
    let Some(literal) = source_entity_definitions(db, client, entity).next() else {
        return Vec::new();
    };
    let mut candidates = BTreeMap::new();
    declared_variants(literal.item).for_each(|variant| {
        candidates
            .entry(variant.name.item.0)
            .or_insert_with(|| variant_candidate(variant, literal.parsed.errors.as_slice()));
    });
    candidates.into_values().collect()
}

/// The first definition of each selectable name, in name order.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<CompletionCandidate> {
    let mut candidates = BTreeMap::new();
    declaration_index(db, client)
        .iter()
        .filter(|(name, _)| matches!(name, DeclaredName::Selectable(_)))
        .flat_map(|(_, literals)| literals)
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .filter(|source| source.item.parent_name().item.0 == entity_name)
        .for_each(|source| {
            let declaration = source.item;
            let name = declaration.name.item.0;
            candidates
                .entry(name)
                .or_insert_with(|| CompletionCandidate {
                    name,
                    description: declaration
                        .description
                        .map(|description| description.item.0),
                    detail: target_detail_of_declaration(
                        db,
                        client,
                        declaration,
                        source.parsed.errors.as_slice(),
                    ),
                });
        });
    candidates.into_values().collect()
}

#[memo]
pub fn selectables_for_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: IsoType,
) -> Vec<CompletionCandidate> {
    field_names(db, client)
        .iter()
        .filter_map(|name| {
            let (key, bindings) =
                selected_field(db, client, record.reference(), name.dereference())?;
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

type EntityLiteral<'db, THost> = SourceIsoLiteralItem<'db, THost, EntityDeclaration>;

pub(crate) fn entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<Option<EntityLiteral<'_, TProfile::HostLanguage>>, UnknownEntityError> {
    if built_in(name).is_some() {
        return None.wrap_ok();
    }
    source_entity_definitions(db, client, name)
        .next()
        .map(Some)
        .ok_or(UnknownEntityError(name))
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

pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    let fields = fields_named(db, client, key.selectable);
    let first = fields.iter().find(|field| {
        field
            .parent
            .as_ref()
            .is_ok_and(|candidate| candidate.key == key)
    });
    fields.iter().filter_map(move |field| {
        match first {
            Some(first) if field.definition != first.definition => {
                field
                    .parent
                    .as_ref()
                    .ok()?
                    .overlaps
                    .iter()
                    .find(|overlap| overlap.earlier == first.definition)?;
            }
            None if field.parent.is_ok() => return None,
            _ => {}
        }
        source_iso_literal_items_in_file(db, client, field.definition.path).find_map(|source| {
            let IsoLiteralItem::Selectable(declaration) = source.item else {
                return None;
            };
            if DefinitionLocation::of_name(
                source.path,
                source.extraction.iso_literal_start_index,
                declaration.name.location,
            ) != field.definition
            {
                return None;
            }
            if first.is_none()
                && (declaration.parent_type.item.arguments.is_some()
                    || declaration.parent_type_parameters.is_some()
                    || key != SelectableKey::bare(declaration.parent_name().item.0, key.selectable))
            {
                return None;
            }
            SourceIsoLiteralItem {
                item: declaration,
                path: source.path,
                extraction: source.extraction,
                parsed: source.parsed,
            }
            .wrap_some()
        })
    })
}

pub(crate) struct SourceIsoLiteralItem<'db, THost: HostLanguage, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub extraction: &'db IsoLiteralExtraction<THost>,
    pub parsed: &'db ParsedIsoLiteral,
    pub item: &'db TItem,
}

impl<THost: HostLanguage, TItem> SourceIsoLiteralItem<'_, THost, TItem> {
    pub(crate) fn unparsed_rest(&self) -> Option<&WithSpan<UnparsedChunkItems>> {
        self.parsed.item.as_ref().ok()?.item.extra.as_ref()
    }

    /// Finds an unmatched bracket before `body` or at its opening bracket.
    pub(crate) fn unmatched_bracket_before(&self, body: Option<Span>) -> Option<()> {
        self.parsed
            .errors
            .iter()
            .any(|error| {
                matches!(error.item, ParseError::Bracket(_))
                    && body.is_none_or(|body| error.location.start <= body.start)
            })
            .to_option()
    }

    pub(crate) fn bracket_errors_in(
        &self,
        span: Span,
    ) -> impl Iterator<Item = WithSpan<&BracketError>> {
        self.parsed.errors.iter().filter_map(move |error| {
            let ParseError::Bracket(bracket) = error.item.reference() else {
                return None;
            };
            span.contains(error.location)
                .to_option()
                .map(|()| bracket.with_span(error.location))
        })
    }
}

type SelectableLiteral<'db, THost> = SourceIsoLiteralItem<'db, THost, SelectableDeclaration>;

impl<'db, THost: HostLanguage> SourceIsoLiteralItem<'db, THost> {
    fn entity(self) -> Option<EntityLiteral<'db, THost>> {
        let IsoLiteralItem::Entity(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            path: self.path,
            extraction: self.extraction,
            parsed: self.parsed,
            item,
        }
        .wrap_some()
    }

    pub(crate) fn selectable(self) -> Option<SelectableLiteral<'db, THost>> {
        let IsoLiteralItem::Selectable(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            path: self.path,
            extraction: self.extraction,
            parsed: self.parsed,
            item,
        }
        .wrap_some()
    }
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    let (extraction, parsed) = parsed_iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)?;
    SourceIsoLiteralItem {
        path: literal.path,
        extraction,
        parsed,
        item: extraction.declaration(parsed).ok()??,
    }
    .wrap_some()
}

fn source_iso_literal_items_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    parsed_iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .filter_map(move |(extraction, parsed)| {
            SourceIsoLiteralItem {
                path,
                extraction,
                parsed,
                item: extraction.declaration(parsed).ok()??,
            }
            .wrap_some()
        })
}

fn selectable_of_declaration(
    key: SelectableKey,
    source: SourceIsoLiteralItem<'_, impl HostLanguage, SelectableDeclaration>,
) -> Selectable {
    let declaration = source.item;
    let parent_entity = declaration.parent_name().item.0;
    Selectable {
        key,
        parent_entity,
        description: declaration
            .description
            .map(|description| description.item.0),
        kind: selectable_kind_of_declaration(declaration),
        definition: DefinitionLocation::of_name(
            source.path,
            source.extraction.iso_literal_start_index,
            declaration.name.location,
        ),
    }
}

pub(crate) fn selectable_kind_of_declaration(
    declaration: &SelectableDeclaration,
) -> SelectableKind {
    match declaration.target_type.as_ref() {
        None => SelectableKind::Opaque,
        Some(target) => SelectableKind::To(
            target
                .as_ref()
                .ok()
                .map(|annotation| annotation.item.name.item.0),
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{
        EntityKeyword, SelectableKind, declared_field_keys, embedded_entity_names,
        entity_definitions, loadable_keys, loadable_literals, selectable_definitions,
        selectable_kind,
    };
    use crate::test_profile::{CLIENT, DEMO, DEMO_LOADABLE, db_with, key, loadable};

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
        crate::selectable_for_path::selectable_target(key, literal.item)
            .map(|annotation| annotation.item.name.item.0)
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message.to_owned(), None)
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
                entity_definitions(db.reference(), CLIENT, "Missing".intern().to()).next(),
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
        let mut paths = entity_definitions(db.reference(), CLIENT, name.intern().to())
            .filter_map(|entity| entity.definition.map(|location| location.path.to_string()));
        (paths.next()?, paths.collect()).wrap_some()
    }

    #[test]
    fn an_unclosed_standalone_body_preserves_the_next_definition_location() {
        let text = "enum State {\n  Open \"été\"\nstruct Cursor(String)";
        let db = db_with(&[("types.iso", text)]);
        let definition = entity_definitions(db.reference(), CLIENT, "Cursor".intern().to())
            .next()
            .and_then(|entity| entity.definition)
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
            "types.iso".intern().to(),
        )
        .as_deref()
        .expect("the fixture includes types.iso");
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].message,
            crate::ValidationError::Standalone(crate::StandaloneDeclarationError::Entity)
        );
        assert_eq!(&text[errors[0].location.0.as_usize_range()], "entity");
        assert_eq!(
            entity_definitions(db.reference(), CLIENT, "User".intern().to()).next(),
            None
        );
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity User`) iso(`entity User`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definitions(db.reference(), CLIENT, "User".intern().to());
        assert_eq!(
            definitions
                .filter_map(|entity| entity.definition)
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
                selectable_definitions(db.reference(), CLIENT, key),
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
        let definitions = selectable_definitions(db.reference(), CLIENT, key)
            .expect("the test defines Root.plain");
        assert_eq!(definitions.first.definition.path.to_string(), "src/a.ts");
        assert_eq!(definitions.first.kind, SelectableKind::Opaque);
        assert_eq!(
            definitions
                .later
                .iter()
                .map(|selectable| selectable.kind)
                .collect::<Vec<_>>(),
            SelectableKind::To("Root".intern().to::<EntityName>().wrap_some()).wrap_vec()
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
        let fields = declared_field_keys(db.reference(), CLIENT)
            .checked()
            .expect("the fixture contains only resolved field parents");
        for field in [key("Root", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(field.reference()), "{field}");
        }
        assert_eq!(
            loadable_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved loadables"),
            BTreeSet::from([loadable("HomePage")]).reference()
        );
    }

    #[test]
    fn a_loadable_written_in_two_files_is_one_key() {
        let db = db_with(&[
            ("src/HomePage.tsx", DEMO),
            ("src/App.tsx", DEMO_LOADABLE),
            ("src/Other.tsx", DEMO_LOADABLE),
        ]);
        assert_eq!(
            loadable_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved loadables"),
            BTreeSet::from([loadable("HomePage")]).reference()
        );
    }

    #[test]
    fn the_text_of_a_loadable_has_lf_line_ends() {
        let db = db_with(&[
            ("src/HomePage.tsx", DEMO),
            ("src/lf.ts", "iso(`\nloadable HomePage`)"),
            ("src/crlf.ts", "iso(`\r\nloadable HomePage`)"),
            ("src/cr.ts", "iso(`\rloadable HomePage`)"),
        ]);
        assert_eq!(
            loadable_literals(db.reference(), CLIENT),
            &BTreeMap::from([(
                "\nloadable HomePage".intern().to(),
                loadable("HomePage").wrap_ok()
            )])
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
            declared_field_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved field parents"),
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
            declared_field_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved field parents"),
            &BTreeSet::new()
        );
        assert_eq!(
            loadable_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved loadables"),
            &BTreeSet::new()
        );
    }
}
