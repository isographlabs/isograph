use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName, ValueKeyName, VariantName,
};
use iso_types::{Field, FieldProblem, IsoType};
use isograph_parser::{EntityBody, IsoLiteralItem, SelectableDeclaration, items_that_parsed};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::field_declaration::field_declaration_diagnostic;
use crate::iso_types::{
    EntrypointKey, LiteralSource, entrypoint_resolution, field_key, iso_entity_name, iso_field,
    iso_fields, written_name,
};
use crate::validation::{SelectableKey, UnknownEntityError};
use crate::{
    ClientId, CompilationProfile, FileSpan, HostLanguage, IsoLiteralStartIndex, IsographDb,
    LiteralSpan, parsed_iso_literals_in_file, source_file_paths,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: DefinitionLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub name: SelectableName,
    pub parent_entity: EntityName,
    /// `None` when the declaration has an error.
    pub key: Option<SelectableKey>,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    Opaque,
    /// The type after `to`, as `iso_types` resolved it.
    To(IsoType),
    /// The field is declared with `to`, and its declaration has an error.
    UnresolvedTo,
}

impl SelectableKind {
    /// The name that the type after `to` is written with.
    pub fn target_entity(&self) -> Option<EntityName> {
        match self {
            SelectableKind::Opaque | SelectableKind::UnresolvedTo => None,
            SelectableKind::To(target) => written_name(target).wrap_some(),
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
    pub(crate) fn of_name(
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
    entity_name: EntityName,
) -> Option<Definitions<Entity>> {
    Definitions::of(
        source_entity_definitions(db, client, entity_name)
            .iter()
            .copied(),
    )
}

pub fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<Definitions<Selectable>> {
    Definitions::of(
        source_selectable_definitions(db, client, field)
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
        .map(|definitions| definitions.first)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}

fn unknown_entity_diagnostic(entity: EntityName) -> Diagnostic {
    Diagnostic::new(UnknownEntityError(entity).to_string(), None)
}

#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Selectable> {
    selectable_definitions(db, client, field)
        .map(|definitions| definitions.first)
        .ok_or_else(|| field_declaration_diagnostic(field))
}

#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableKind> {
    selectable_named(db, client, field)
        .clone_err()
        .map(|selectable| selectable.kind.clone())
}

/// What a name in a type refers to when it is not a type parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedType {
    /// `String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or
    /// `Never`.
    BuiltIn(EntityName),
    Entity(Entity),
}

impl NamedType {
    pub fn name(self) -> EntityName {
        match self {
            NamedType::BuiltIn(name) => name,
            NamedType::Entity(entity) => entity.name,
        }
    }
}

/// The built-in type or the first declaration that `name` names.
#[memo]
pub fn named_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<NamedType> {
    if iso_types::is_built_in(iso_entity_name(name).reference()) {
        return NamedType::BuiltIn(name).wrap_ok();
    }
    entity_named(db, client, name)
        .clone_err()
        .copied()
        .map(NamedType::Entity)
}

/// The key of each entrypoint that resolves.
#[memo]
pub fn entrypoint_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntrypointKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration) => {
                entrypoint_resolution(db, client, declaration)?.ok()
            }
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

/// The key of each field without an error.
#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    iso_fields(db, client).keys.keys().copied().collect()
}

#[memo]
pub fn declared_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => declaration.name.item.0.wrap_some(),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

/// The keyword of a declaration of an entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum EntityKeyword {
    #[strum(to_string = "entity")]
    Entity,
    #[strum(to_string = "struct")]
    Struct,
    #[strum(to_string = "enum")]
    Enum,
}

/// The keyword of the first declaration of `entity_name`.
#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<EntityKeyword> {
    let keywords = source_iso_literal_items(db, client).filter_map(|source_item| match source_item
        .item
    {
        IsoLiteralItem::Entity(declaration) => (declaration.name.item.0 == entity_name)
            .to_option()
            .map(
                |()| match declaration.body.as_ref().map(|body| body.item.reference()) {
                    None => EntityKeyword::Entity,
                    Some(EntityBody::Wrapper(_) | EntityBody::Record(_)) => EntityKeyword::Struct,
                    Some(EntityBody::Enum(_)) => EntityKeyword::Enum,
                },
            ),
        IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
    });
    Definitions::of(keywords)
        .map(|definitions| definitions.first)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}

#[memo]
pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<LiteralContextOf<TProfile>> {
    let contexts =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => {
                if declaration.name.item.0 == entity_name {
                    source_item.context.clone().wrap_some()
                } else {
                    None
                }
            }
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        });
    Definitions::of(contexts)
        .map(|definitions| definitions.first)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}

/// The first definition of each selectable name, in name order.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Vec<Selectable>> {
    named_type(db, client, entity_name).clone_err()?;
    let source =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.name.item.0
                == entity_name)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        db,
                        client,
                        source_item.path,
                        source_item.literal_start,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    source
        .fold(
            BTreeMap::<SelectableName, Selectable>::new(),
            |mut by_name, selectable| {
                by_name.entry(selectable.name).or_insert(selectable);
                by_name
            },
        )
        .into_values()
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// A variant of an enum, or a key of a struct, that a value names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityMember {
    pub entity: EntityName,
    pub member: MemberName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Variant(VariantName),
    Key(ValueKeyName),
}

/// The location of the name of the variant or of the key in each
/// declaration of its entity that declares it, in source order.
#[memo]
pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Vec<DefinitionLocation> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) if declaration.name.item.0 == member.entity => {
                let name = match (declaration.body.as_ref()?.item.reference(), member.member) {
                    (EntityBody::Enum(variants), MemberName::Variant(variant)) => {
                        items_that_parsed(variants.slots.reference())
                            .map(|declared| declared.item.name.reference())
                            .find(|name| name.item.0 == variant)?
                            .location
                    }
                    (EntityBody::Record(record), MemberName::Key(key)) => {
                        items_that_parsed(record.slots.reference())
                            .map(|declared| declared.item.key.reference())
                            .find(|name| name.item.0 == key)?
                            .location
                    }
                    (EntityBody::Enum(_), MemberName::Key(_))
                    | (EntityBody::Record(_), MemberName::Variant(_))
                    | (EntityBody::Wrapper(_), _) => return None,
                };
                DefinitionLocation::of_name(source_item.path, source_item.literal_start, name)
                    .wrap_some()
            }
            IsoLiteralItem::Entity(_)
            | IsoLiteralItem::Entrypoint(_)
            | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

#[memo]
pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<Entity> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => (declaration.name.item.0 == entity_name)
                .to_option()
                .map(|()| Entity {
                    name: entity_name,
                    definition: DefinitionLocation::of_name(
                        source_item.path,
                        source_item.literal_start,
                        declaration.name.location,
                    ),
                }),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

/// The declaration of the field of `field`, then each later declaration
/// whose parent overlaps its parent, in source order.
#[memo]
pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Vec<Selectable> {
    let fields = iso_fields(db, client);
    let Some(index) = fields.keys.get(field.reference()).copied() else {
        return Vec::new();
    };
    let overlapping = fields
        .validated
        .errors
        .iter()
        .filter(|error| matches!(&error.problem, FieldProblem::Overlap(overlap) if overlap.other == index))
        .map(|error| error.field);
    std::iter::once(index)
        .chain(overlapping)
        .filter_map(|index| {
            let source = fields.sources.get(index)?.dereference();
            match source_iso_literal_item(db, client, source)?.item {
                IsoLiteralItem::Selectable(declaration) => selectable_of_declaration(
                    db,
                    client,
                    source.path,
                    source.literal_start,
                    declaration,
                )
                .wrap_some(),
                IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
            }
        })
        .collect()
}

/// The item of the literal of `source`, when it parsed.
pub(crate) fn source_iso_literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<SourceIsoLiteralItem<'_, LiteralContextOf<TProfile>>> {
    parsed_iso_literals_in_file(db, client, source.path)
        .as_ref()?
        .iter()
        .find(|(extraction, _)| extraction.iso_literal_start_index == source.literal_start)
        .and_then(|(extraction, parsed)| {
            SourceIsoLiteralItem {
                path: source.path,
                literal_start: source.literal_start,
                item: parsed.item.as_ref().ok()?.item.item.item.reference(),
                context: extraction.context.reference(),
            }
            .wrap_some()
        })
}

pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db IsoLiteralItem,
    pub context: &'db TLiteralContext,
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn source_iso_literal_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, LiteralContextOf<TProfile>>> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        parsed_iso_literals_in_file(db, client, path.dereference())
            .iter()
            .flatten()
            .filter_map(move |(extraction, parsed)| match parsed.item.reference() {
                Ok(parse) => SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index,
                    item: parse.item.item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
    })
}

pub(crate) fn selectable_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    literal_start: IsoLiteralStartIndex,
    declaration: &SelectableDeclaration,
) -> Selectable {
    let name = declaration.name.item.0;
    let parent_entity = declaration.parent_type.item.name.item.0;
    let field = iso_field(
        db,
        client,
        LiteralSource {
            path,
            literal_start,
        },
    );
    let kind = match declaration.target_type {
        None => SelectableKind::Opaque,
        Some(_) => match field.and_then(Field::to) {
            Some(to) => SelectableKind::To(to.clone()),
            None => SelectableKind::UnresolvedTo,
        },
    };
    Selectable {
        name,
        parent_entity,
        key: field.map(field_key),
        description: declaration
            .description
            .map(|description| description.item.0),
        kind,
        definition: DefinitionLocation::of_name(path, literal_start, declaration.name.location),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{
        SelectableKind, declared_entity_names, declared_field_keys, entity_definitions,
        entrypoint_keys, selectable_definitions, selectable_kind,
    };
    use crate::test_profile::{CLIENT, DEMO, DEMO_ENTRYPOINT, db_with, entrypoint_key, key};

    const KINDS: &str = "
        iso(`entity Query`) iso(`entity User`)
        iso(`field Query.plain`)
        iso(`field Query.user to User`)
    ";

    /// `None` for `Opaque`, and the printed type after `to` otherwise.
    fn kind_of(selectable: &str) -> DiagnosticResult<Option<String>> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Query", selectable);
        selectable_kind(db.reference(), CLIENT, key)
            .clone()
            .map(|kind| match kind {
                SelectableKind::Opaque => None,
                SelectableKind::To(target) => target.to_string().wrap_some(),
                SelectableKind::UnresolvedTo => "unresolved".to_owned().wrap_some(),
            })
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message.to_owned(), None)
    }

    #[test]
    fn the_kind_of_a_field_is_what_follows_its_name() {
        assert_eq!(kind_of("plain"), None.wrap_ok());
        assert_eq!(kind_of("user"), "User".to_owned().wrap_some().wrap_ok());
        assert_eq!(
            kind_of("missing"),
            error("Field `Query.missing` is not defined.").wrap_err()
        );
    }

    #[test]
    fn an_entity_that_no_source_file_defines_is_undefined() {
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            assert_eq!(
                entity_definitions(db.reference(), CLIENT, "Missing".intern().to()),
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
        entity_definitions(db.reference(), CLIENT, name.intern().to()).map(|definitions| {
            (
                definitions.first.definition.path.to_string(),
                definitions
                    .later
                    .iter()
                    .map(|entity| entity.definition.path.to_string())
                    .collect(),
            )
        })
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity Query`) iso(`entity Query`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definitions(db.reference(), CLIENT, "Query".intern().to())
            .expect("the test defines Query");
        assert_eq!(
            definitions
                .iter()
                .map(|entity| entity.definition.span.0.start as usize)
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
    fn a_declaration_that_does_not_parse_defines_nothing() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.a to`) iso(`entity`) iso(`  `)",
        )]);
        let key = key("Query", "a");
        assert!(entity_definitions(db.reference(), CLIENT, "Query".intern().to()).is_some());
        assert_eq!(selectable_definitions(db.reference(), CLIENT, key), None);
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
                .map(|selectable| selectable.definition.path.to_string())
                .collect::<Vec<_>>(),
            "src/b.ts".to_owned().wrap_vec()
        );
    }

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let entities = declared_entity_names(db.reference(), CLIENT);
        for entity in ["Query", "President", "Int", "Name"] {
            assert!(
                entities.contains(entity.intern().to::<EntityName>().reference()),
                "{entity}"
            );
        }
        let fields = declared_field_keys(db.reference(), CLIENT);
        for field in [key("Query", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(field.reference()), "{field}");
        }
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT),
            &BTreeSet::from([entrypoint_key(db.reference(), "Query", "HomePage")])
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
            entrypoint_keys(db.reference(), CLIENT),
            &BTreeSet::from([entrypoint_key(db.reference(), "Query", "HomePage")])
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
            &BTreeSet::from([
                "Query".intern().to::<EntityName>(),
                "User".intern().to::<EntityName>(),
            ])
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::from([key("Query", "user"), key("User", "name")])
        );
    }

    #[test]
    fn the_key_of_a_field_on_a_specific_parent_holds_its_encoded_type_arguments() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity User`) iso(`struct Cursor(String)`) iso(`field User.name`) iso(`field Option<Cursor>.after`) iso(`field Option<Option<Cursor>>.flat`) iso(`field Array<Number>.sum`)",
        )]);
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![
                "Array.sum$Number",
                "Option.after$Cursor",
                "Option.flat$Option$Cursor",
                "User.name",
            ]
        );
    }

    #[test]
    fn a_parent_type_parameter_is_written_as_its_position_in_the_key() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`struct Page<T> { items: Array<T> }`) iso(`field<T> Result<T, T>.either`) iso(`field<T> Option<Option<T>>.flat`) iso(`field<T> Page<T>.contains(item: T)`) iso(`field<T> T.describe`) iso(`field Page<Number>.sum`)",
        )]);
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![
                "Option.flat$Option$$0",
                "Page.contains",
                "Page.sum$Number",
                "Result.either$$0$$0",
                "$any.describe",
            ]
        );
    }

    #[test]
    fn an_entrypoint_key_holds_its_record_type_and_the_type_arguments_of_its_field() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`struct Page<T> { items: Array<T> }`) iso(`field<T> Page<T>.first<U>(fallback: U)`) iso(`entrypoint Page<Number>.first<String>`) iso(`entrypoint Page.first<String>`)",
        )]);
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT)
                .iter()
                .map(|key| {
                    (
                        key.record.to_string(),
                        key.field.to_string(),
                        key.type_arguments
                            .iter()
                            .map(ToString::to_string)
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>(),
            vec![(
                "Page<Number>".to_owned(),
                "Page.first".to_owned(),
                vec!["Number".to_owned(), "String".to_owned()],
            )]
        );
    }

    #[test]
    fn an_empty_project_has_three_empty_sets() {
        let db = db_with(&[]);
        assert_eq!(
            declared_entity_names(db.reference(), CLIENT),
            &BTreeSet::new()
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::new()
        );
        assert_eq!(entrypoint_keys(db.reference(), CLIENT), &BTreeSet::new());
    }
}
