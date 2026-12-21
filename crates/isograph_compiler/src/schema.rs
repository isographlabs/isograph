use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName, ValueKeyName, VariantName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{
    BUILT_INS, EntityHead, EntityType, IsoType, Payload, Shape, TypeParameterName, built_in,
};
use isograph_parser::{
    BracketError, EntityBody, EntityDeclaration, IsoLiteralItem, MissingBody, ParseError,
    ParsedIsoLiteral, RecordKeyDeclaration, SelectableDeclaration, TypeAnnotation,
    VariantDeclaration, items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::declaration::{
    annotation_is_unparsed, parse_error_in, resolve_type_with, resolve_wrapper,
    resolved_type_parameters,
};
use crate::field_declaration::{
    field_declaration_diagnostic, field_parent, field_target, target_detail_of_declaration,
};
use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError, UnknownEntityError};
use crate::{
    ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteralExtraction,
    IsoLiteralStartIndex, IsographDb, LiteralSpan, NameProblem, parsed_iso_literals_in_file,
    source_file_paths,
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
    pub name: SelectableName,
    pub parent_entity: EntityName,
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
                description: None,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Key(ValueKeyName),
    Variant(VariantName),
}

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
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Enum(variants) => variants.wrap_some(),
            EntityBody::Record(_) | EntityBody::Wrapper(_) => None,
        })
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .filter(move |variant| variant.item.name.item.0 == name)
        .map(|variant| variant.item.reference())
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
        resolve_type_with(
            db,
            client,
            parameters.as_slice(),
            annotation,
            &mut |_| ().wrap_ok(),
            &mut |_| {},
        )
        .ok()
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
            .iter()
            .cloned(),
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
    selectable_definitions(db, client, key)
        .map(|definitions| definitions.first)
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

#[memo]
pub fn selection_set_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<EntityName> {
    field_target(db, client, key)
        .clone_err()?
        .as_ref()
        .map(|target| target.name())
        .ok_or_else(|| {
            Diagnostic::new(SelectionSetOnFieldWithoutTargetError(key).to_string(), None)
        })
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntrypointKey {
    pub record: EntityType,
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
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
pub fn entrypoint_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationKeys<EntrypointKey> {
    DeclarationKeys::of(source_iso_literal_items(db, client).filter_map(|source| {
        let IsoLiteralItem::Entrypoint(declaration) = source.item else {
            return None;
        };
        if declaration.parent_type.item.arguments.is_some() || declaration.type_arguments.is_some()
        {
            return None;
        }
        if declaration.directive_set.as_ref().is_some_and(|list| {
            list.item.0.iter().any(Result::is_err)
                || source.bracket_errors_in(list.location).next().is_some()
        }) {
            return None;
        }
        let field = SelectableKey::bare(
            declaration.parent_type.item.name.item.0,
            declaration.name.item.0,
        );
        field_parent(db, client, field)
            .clone_err()
            .map(|record| EntrypointKey {
                record: record.clone(),
                field,
                type_arguments: Vec::new(),
            })
            .wrap_some()
    }))
}

#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => SelectableKey {
                entity: declaration.parent_name().item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect()
}

#[memo]
pub fn declared_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    let mut names = BTreeMap::new();
    source_iso_literal_items(db, client).for_each(|source| {
        if let IsoLiteralItem::Entity(declaration) = source.item {
            names
                .entry(declaration.name.item.0)
                .or_insert_with(|| keyword_of(declaration));
        }
    });
    names
}

#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .chain(declared_entity_names(db, client).keys().copied())
        .collect()
}

pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)>> {
    entity_literal(db, client, name)
        .map(|source| source.map(|literal| (literal.path, literal.extraction.context.reference())))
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{0}` is defined more than once.")]
pub struct DuplicateSelectableError(pub SelectableKey);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCandidate {
    pub name: SelectableName,
    pub description: Option<DescriptionValue>,
    pub detail: Option<String>,
}

/// The first definition of each selectable name, in name order.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<CompletionCandidate> {
    let mut candidates = BTreeMap::new();
    source_iso_literal_items(db, client).for_each(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return;
        };
        if declaration.parent_name().item.0 != entity_name {
            return;
        }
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
    source_iso_literal_items(db, client).filter_map(move |source| {
        let IsoLiteralItem::Entity(declaration) = source.item else {
            return None;
        };
        (declaration.name.item.0 == name)
            .to_option()
            .map(|()| EntityLiteral {
                item: declaration,
                path: source.path,
                extraction: source.extraction,
                parsed: source.parsed,
            })
    })
}

#[memo]
pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Vec<Selectable> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_name().item.0
                == key.entity
                && declaration.name.item.0 == key.selectable)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.extraction.iso_literal_start_index,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect()
}

pub(crate) struct SourceIsoLiteralItem<'db, THost: HostLanguage, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub extraction: &'db IsoLiteralExtraction<THost>,
    pub parsed: &'db ParsedIsoLiteral,
    pub item: &'db TItem,
}

impl<THost: HostLanguage, TItem> SourceIsoLiteralItem<'_, THost, TItem> {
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

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn source_iso_literal_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        parsed_iso_literals_in_file(db, client, path.dereference())
            .iter()
            .flatten()
            .filter_map(move |(extraction, parsed)| match parsed.item.reference() {
                Ok(parse) => SourceIsoLiteralItem {
                    path: path.dereference(),
                    extraction,
                    parsed,
                    item: parse.item.item.item.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
    })
}

pub(crate) fn selectable_of_declaration(
    path: RelativePathToSourceFile,
    literal_start: IsoLiteralStartIndex,
    declaration: &SelectableDeclaration,
) -> Selectable {
    let name = declaration.name.item.0;
    let parent_entity = declaration.parent_name().item.0;
    Selectable {
        name,
        parent_entity,
        description: declaration
            .description
            .map(|description| description.item.0),
        kind: selectable_kind_of_declaration(declaration),
        definition: DefinitionLocation::of_name(path, literal_start, declaration.name.location),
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
        EntityKeyword, SelectableKind, declared_entity_names, declared_field_keys,
        entity_definitions, entrypoint_keys, selectable_definitions, selectable_kind,
        selection_set_target,
    };
    use crate::test_profile::{CLIENT, DEMO, DEMO_ENTRYPOINT, db_with, entrypoint, key};

    const KINDS: &str = "
        iso(`entity Query`) iso(`entity User`)
        iso(`field Query.plain`)
        iso(`field Query.user to User`)
    ";

    fn kind_of(selectable: &str) -> DiagnosticResult<SelectableKind> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Query", selectable);
        selectable_kind(db.reference(), CLIENT, key).clone()
    }

    fn selection_set_target_of(selectable: &str) -> DiagnosticResult<EntityName> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Query", selectable);
        selection_set_target(db.reference(), CLIENT, key).clone()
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
            error("Field `Query.missing` is not defined.").wrap_err()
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
            error("Field `Query.plain` has no target to select into.").wrap_err()
        );
        assert_eq!(
            selection_set_target_of("missing"),
            error("Field `Query.missing` is not defined.").wrap_err()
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
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity Query`) iso(`entity Query`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definitions(db.reference(), CLIENT, "Query".intern().to());
        assert_eq!(
            definitions
                .filter_map(|entity| entity.definition)
                .map(|location| location.span.0.start as usize)
                .collect::<Vec<_>>(),
            vec![
                text.find("Query").expect("the test writes Query"),
                text.rfind("Query").expect("the test writes Query"),
            ]
        );
    }

    #[test]
    fn the_definitions_of_an_entity_in_several_files_are_in_path_order() {
        assert_eq!(
            entity_definition_paths(
                &[
                    ("src/c.ts", KINDS),
                    ("src/b.ts", "iso(`entity Query`)"),
                    ("src/a.ts", KINDS),
                ],
                "Query"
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
            let key = key("Query", "missing");
            assert_eq!(
                selectable_definitions(db.reference(), CLIENT, key),
                None,
                "{files:?}"
            );
        }
    }

    #[test]
    fn a_field_with_an_unparsed_target_keeps_its_name() {
        let db = db_with(&[("src/a.ts", "iso(`field Query.a to`)")]);
        let key = key("Query", "a");
        assert_eq!(
            selectable_kind(db.reference(), CLIENT, key),
            SelectableKind::To(None).wrap_ok().reference()
        );
    }

    #[test]
    fn the_first_definition_of_a_selectable_is_the_first_in_path_order() {
        let db = db_with(&[
            ("src/b.ts", "iso(`field Query.plain to Query`)"),
            ("src/a.ts", KINDS),
        ]);
        let key = key("Query", "plain");
        let definitions = selectable_definitions(db.reference(), CLIENT, key)
            .expect("the test defines Query.plain");
        assert_eq!(definitions.first.definition.path.to_string(), "src/a.ts");
        assert_eq!(definitions.first.kind, SelectableKind::Opaque);
        assert_eq!(
            definitions
                .later
                .iter()
                .map(|selectable| selectable.kind)
                .collect::<Vec<_>>(),
            SelectableKind::To("Query".intern().to::<EntityName>().wrap_some()).wrap_vec()
        );
    }

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let entities = declared_entity_names(db.reference(), CLIENT);
        for entity in ["Query", "President", "Int", "Name"] {
            assert!(
                entities.contains_key(entity.intern().to::<EntityName>().reference()),
                "{entity}"
            );
        }
        let fields = declared_field_keys(db.reference(), CLIENT);
        for field in [key("Query", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(field.reference()), "{field}");
        }
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved entrypoints"),
            BTreeSet::from([entrypoint("Query", "HomePage")]).reference()
        );
    }

    #[test]
    fn an_entrypoint_written_in_two_files_is_one_key() {
        let db = db_with(&[
            ("src/HomePage.tsx", DEMO),
            ("src/App.tsx", DEMO_ENTRYPOINT),
            ("src/Other.tsx", DEMO_ENTRYPOINT),
        ]);
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved entrypoints"),
            BTreeSet::from([entrypoint("Query", "HomePage")]).reference()
        );
    }

    #[test]
    fn a_literal_written_in_two_files_is_one_name_or_key() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity User`) iso(`entity Query`) iso(`field User.name`) iso(`field Query.user to User`)",
            ),
            (
                "src/b.ts",
                "iso(`entity Query`) iso(`field Query.user to User`)",
            ),
        ]);
        assert_eq!(
            declared_entity_names(db.reference(), CLIENT),
            &BTreeMap::from([
                ("Query".intern().to::<EntityName>(), EntityKeyword::Entity),
                ("User".intern().to::<EntityName>(), EntityKeyword::Entity),
            ])
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::from([key("Query", "user"), key("User", "name")])
        );
    }

    #[test]
    fn an_empty_project_has_three_empty_sets() {
        let db = db_with(&[]);
        assert_eq!(
            declared_entity_names(db.reference(), CLIENT),
            &BTreeMap::new()
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::new()
        );
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT)
                .checked()
                .expect("the fixture contains only resolved entrypoints"),
            &BTreeSet::new()
        );
    }
}
