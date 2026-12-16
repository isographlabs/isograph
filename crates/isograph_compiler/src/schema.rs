use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName,
};
use isograph_parser::{IsoLiteralItem, SelectableDeclaration};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::Span;

use crate::validation::{
    SelectableKey, SelectionSetOnFieldWithoutTargetError, UnparsedTargetTypeError,
};
use crate::wrapper::wrapper_of_type_annotation;
use crate::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, parsed_iso_literals_in_file,
    source_file_paths,
};

/// A node of the schema graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: DefinitionLocation,
}

/// A named pointer from an entity to a wrapper of an entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub name: SelectableName,
    pub parent_entity: EntityName,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}

/// What a selectable points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    /// `field P.f` with no `to`: its value is what its resolver returns, and a selection of
    /// it takes no selection set.
    Opaque,
    /// `field P.f to T`: its resolver returns a link to a `T`. The entity is the first entity
    /// that the type after `to` names. `Err`: the type after `to` did not parse, so it names no
    /// entity.
    To(Result<EntityName, UnparsedTargetTypeError>),
}

impl SelectableKind {
    /// The entity selections under a selection of a selectable of this kind select on. `None`
    /// for a selectable with no `to`.
    pub fn target_entity(self) -> Option<Result<EntityName, UnparsedTargetTypeError>> {
        match self {
            SelectableKind::Opaque => None,
            SelectableKind::To(target) => target.wrap_some(),
        }
    }
}

impl Selectable {
    /// The entity selections under a selection of this selectable select on. `None` for a
    /// selectable with no `to`.
    pub fn target_entity(&self) -> Option<Result<EntityName, UnparsedTargetTypeError>> {
        self.kind.target_entity()
    }
}

/// The host-language context of a profile's iso literals.
pub type LiteralContextOf<TProfile> =
    <<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::LiteralContext;

/// Where an entity or selectable is defined: a span of a file, in that file's byte offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub path: RelativePathToSourceFile,
    pub span: Span,
}

/// Why the source files do not define exactly one thing under a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionsError {
    Undefined,
    Duplicated,
}

/// The one definition in `definitions`.
pub(crate) fn unique_definition<T>(
    mut definitions: impl Iterator<Item = T>,
) -> Result<T, DefinitionsError> {
    match (definitions.next(), definitions.next()) {
        (None, _) => DefinitionsError::Undefined.wrap_err(),
        (Some(definition), None) => definition.wrap_ok(),
        (Some(_), Some(_)) => DefinitionsError::Duplicated.wrap_err(),
    }
}

/// The one definition of the entity named `entity_name`.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<Entity, DefinitionsError> {
    unique_definition(
        source_entity_definitions(db, client, entity_name)
            .iter()
            .copied(),
    )
}

/// The one definition of the selectable named `selectable_name` on the entity named
/// `entity_name`.
pub(crate) fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Result<Selectable, DefinitionsError> {
    unique_definition(
        source_selectable_definitions(db, client, entity_name, selectable_name)
            .iter()
            .cloned(),
    )
}

/// The entity named `entity_name` in the schema as `client` reads it.
#[memo]
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    entity_definitions(db, client, entity_name).map_err(|error| {
        Diagnostic::new(
            match error {
                DefinitionsError::Undefined => format!("Entity `{entity_name}` is not defined."),
                DefinitionsError::Duplicated => {
                    format!("Entity `{entity_name}` is defined more than once.")
                }
            },
            None,
        )
    })
}

/// The selectable named `selectable_name` on the entity named `entity_name` in the schema as
/// `client` reads it.
#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> DiagnosticResult<Selectable> {
    selectable_definitions(db, client, entity_name, selectable_name).map_err(|error| {
        Diagnostic::new(
            match error {
                DefinitionsError::Undefined => {
                    format!("Field `{entity_name}.{selectable_name}` is not defined.")
                }
                DefinitionsError::Duplicated => {
                    format!("Field `{entity_name}.{selectable_name}` is defined more than once.")
                }
            },
            None,
        )
    })
}

/// What the selectable named `selectable_name` on the entity named `entity_name` points at.
#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> DiagnosticResult<SelectableKind> {
    selectable_named(db, client, entity_name, selectable_name)
        .clone_err()
        .map(|selectable| selectable.kind)
}

/// The entity that a selection set under a selection of `entity_name.selectable_name` selects
/// on.
#[memo]
pub fn selection_set_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> DiagnosticResult<EntityName> {
    selectable_kind(db, client, entity_name, selectable_name)
        .clone_err()?
        .target_entity()
        .ok_or_else(|| {
            Diagnostic::new(
                SelectionSetOnFieldWithoutTargetError(SelectableKey {
                    entity: entity_name,
                    selectable: selectable_name,
                })
                .to_string(),
                None,
            )
        })?
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}

/// The key of every `entrypoint` literal in the source files `client` reads, each once, in
/// key order.
#[memo]
pub fn entrypoint_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<SelectableKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration) => SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Returns the key of every `field` literal in the source files of `client`, without
/// duplicates and sorted by key.
#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<SelectableKey> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Returns the name of every `entity` literal in the source files of `client`, without
/// duplicates and sorted by name.
#[memo]
pub fn declared_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<EntityName> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => declaration.name.item.0.wrap_some(),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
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
    unique_definition(contexts).map_err(|error| {
        Diagnostic::new(
            match error {
                DefinitionsError::Undefined => format!("Entity `{entity_name}` is not defined."),
                DefinitionsError::Duplicated => {
                    format!("Entity `{entity_name}` is defined more than once.")
                }
            },
            None,
        )
    })
}

/// More than one source file declaration defines this selectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Field `{0}` is defined more than once.")]
pub struct DuplicateSelectableError(pub SelectableKey);

/// Every selectable name that a source file declaration defines on the entity named
/// `entity_name`, by name: its selectable when exactly one declaration defines it.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Vec<Result<Selectable, DuplicateSelectableError>>> {
    entity_named(db, client, entity_name).clone_err()?;
    let source =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == entity_name)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.literal_start,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    source
        .fold(
            BTreeMap::<SelectableName, Vec<Selectable>>::new(),
            |mut by_name, selectable| {
                by_name.entry(selectable.name).or_default().push(selectable);
                by_name
            },
        )
        .into_iter()
        .map(|(selectable_name, definitions)| {
            <[Selectable; 1]>::try_from(definitions)
                .map(|[selectable]| selectable)
                .map_err(|_definitions| {
                    DuplicateSelectableError(SelectableKey {
                        entity: entity_name,
                        selectable: selectable_name,
                    })
                })
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The entity each `entity <entity_name>` declaration in the source files `client` reads
/// defines.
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
                    definition: DefinitionLocation {
                        path: source_item.path,
                        span: declaration
                            .name
                            .location
                            .with_offset(source_item.literal_start),
                    },
                }),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

/// The selectable each `field <entity_name>.<selectable_name>` declaration in the source files
/// `client` reads defines.
#[memo]
pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Vec<Selectable> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == entity_name
                && declaration.name.item.0 == selectable_name)
                .to_option()
                .map(|()| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.literal_start,
                        declaration,
                    )
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect()
}

/// An iso literal item parsed in a source file, with the byte offset of its literal in that file
/// and its literal's host-language context.
pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: u32,
    pub item: &'db IsoLiteralItem,
    pub context: &'db TLiteralContext,
}

/// Every iso literal item parsed in a source file `client` reads. A literal with parse errors
/// contributes the item it parsed.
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
                    literal_start: extraction.iso_literal_start_index.0 as u32,
                    item: parse.item.item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
    })
}

/// The selectable `declaration`, in the literal at byte `literal_start` of `path`, defines.
pub(crate) fn selectable_of_declaration(
    path: RelativePathToSourceFile,
    literal_start: u32,
    declaration: &SelectableDeclaration,
) -> Selectable {
    let name = declaration.name.item.0;
    let parent_entity = declaration.parent_type.item.0;
    Selectable {
        name,
        parent_entity,
        description: declaration
            .description
            .map(|description| description.item.0),
        kind: selectable_kind_of_declaration(declaration),
        definition: DefinitionLocation {
            path,
            span: declaration.name.location.with_offset(literal_start),
        },
    }
}

pub(crate) fn selectable_kind_of_declaration(
    declaration: &SelectableDeclaration,
) -> SelectableKind {
    match declaration.target_type.as_ref() {
        None => SelectableKind::Opaque,
        Some(target_type) => SelectableKind::To(
            wrapper_of_type_annotation(target_type.item.reference())
                .and_then(|wrapper| wrapper.inner_values().next().copied())
                .ok_or(UnparsedTargetTypeError(SelectableKey {
                    entity: declaration.parent_type.item.0,
                    selectable: declaration.name.item.0,
                })),
        ),
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectableName};
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{
        DefinitionsError, SelectableKind, declared_entity_names, declared_field_keys,
        entity_definitions, entrypoint_keys, selectable_definitions, selectable_kind,
        selection_set_target,
    };
    use crate::test_profile::{DEMO, DEMO_ENTRYPOINT, TestProfile};
    use crate::validation::{SelectableKey, UnparsedTargetTypeError};
    use crate::{
        ClientId, FileMembership, IncludeFile, IsographDb, iso_literal_parse_errors_in_file,
    };

    const CLIENT: ClientId = ClientId(1);

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    /// `Query.plain` has no `to`, `Query.user` has a `to` that parses, and the `to` of
    /// `Query.a` does not parse.
    const KINDS: &str = "
        iso(`entity Query`) iso(`entity User`)
        iso(`field Query.plain`)
        iso(`field Query.user to [User!]`)
        iso(`field Query.a to [!]`)
    ";

    fn kind_of(selectable: &str) -> DiagnosticResult<SelectableKind> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Query", selectable);
        selectable_kind(db.reference(), CLIENT, key.entity, key.selectable).clone()
    }

    fn selection_set_target_of(selectable: &str) -> DiagnosticResult<EntityName> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Query", selectable);
        selection_set_target(db.reference(), CLIENT, key.entity, key.selectable).clone()
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message.to_owned(), None)
    }

    #[test]
    fn a_to_type_that_does_not_parse_is_a_parse_error() {
        let db = db_with(&[("src/a.ts", "iso(`field Query.a to [!]`)")]);
        let parse_errors =
            iso_literal_parse_errors_in_file(db.reference(), CLIENT, "src/a.ts".intern().to())
                .as_ref()
                .expect("the test inserted the file");
        assert!(!parse_errors.is_empty());
    }

    #[test]
    fn the_kind_of_a_field_is_what_follows_its_name() {
        assert_eq!(kind_of("plain"), SelectableKind::Opaque.wrap_ok());
        assert_eq!(
            kind_of("user"),
            SelectableKind::To("User".intern().to::<EntityName>().wrap_ok()).wrap_ok()
        );
        assert_eq!(
            kind_of("a"),
            SelectableKind::To(UnparsedTargetTypeError(key("Query", "a")).wrap_err()).wrap_ok()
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
            selection_set_target_of("a"),
            error("The `to` type of `Query.a` did not parse.").wrap_err()
        );
        assert_eq!(
            selection_set_target_of("missing"),
            error("Field `Query.missing` is not defined.").wrap_err()
        );
    }

    #[test]
    fn an_entity_that_no_source_file_defines_is_undefined() {
        for files in [vec![], vec![("src/a.ts", KINDS)]] {
            let db = db_with(&files);
            assert_eq!(
                entity_definitions(db.reference(), CLIENT, "Missing".intern().to()),
                DefinitionsError::Undefined.wrap_err(),
                "{files:?}"
            );
        }
    }

    #[test]
    fn an_entity_that_more_than_one_declaration_defines_is_duplicated() {
        for files in [
            vec![("src/a.ts", "iso(`entity Query`) iso(`entity Query`)")],
            vec![("src/a.ts", KINDS), ("src/b.ts", "iso(`entity Query`)")],
            vec![
                ("src/a.ts", KINDS),
                ("src/b.ts", KINDS),
                ("src/c.ts", KINDS),
            ],
        ] {
            let db = db_with(&files);
            assert_eq!(
                entity_definitions(db.reference(), CLIENT, "Query".intern().to()),
                DefinitionsError::Duplicated.wrap_err(),
                "{files:?}"
            );
        }
    }

    #[test]
    fn a_selectable_that_no_source_file_defines_is_undefined() {
        for files in [vec![], vec![("src/a.ts", KINDS)]] {
            let db = db_with(&files);
            let key = key("Query", "missing");
            assert_eq!(
                selectable_definitions(db.reference(), CLIENT, key.entity, key.selectable),
                DefinitionsError::Undefined.wrap_err(),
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
        assert!(entity_definitions(db.reference(), CLIENT, key.entity).is_ok());
        assert_eq!(
            selectable_definitions(db.reference(), CLIENT, key.entity, key.selectable),
            DefinitionsError::Undefined.wrap_err()
        );
    }

    #[test]
    fn a_selectable_that_more_than_one_declaration_defines_is_duplicated() {
        for files in [
            vec![(
                "src/a.ts",
                "iso(`field Query.plain`) iso(`field Query.plain`)",
            )],
            vec![
                ("src/a.ts", KINDS),
                ("src/b.ts", "iso(`field Query.plain`)"),
            ],
            vec![
                ("src/a.ts", KINDS),
                ("src/b.ts", KINDS),
                ("src/c.ts", KINDS),
            ],
        ] {
            let db = db_with(&files);
            let key = key("Query", "plain");
            assert_eq!(
                selectable_definitions(db.reference(), CLIENT, key.entity, key.selectable),
                DefinitionsError::Duplicated.wrap_err(),
                "{files:?}"
            );
        }
    }

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let entities = declared_entity_names(db.reference(), CLIENT);
        for entity in ["Query", "User", "String", "Name"] {
            assert!(entities.contains(&entity.intern().to()), "{entity}");
        }
        let fields = declared_field_keys(db.reference(), CLIENT);
        for field in [key("Query", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(&field), "{field}");
        }
        assert_eq!(
            entrypoint_keys(db.reference(), CLIENT),
            &vec![key("Query", "HomePage")]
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
            &vec![key("Query", "HomePage")]
        );
    }

    #[test]
    fn a_literal_written_in_two_files_is_one_name_or_key_and_the_lists_are_in_order() {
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
            &vec![
                "Query".intern().to::<EntityName>(),
                "User".intern().to::<EntityName>(),
            ]
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &vec![key("Query", "user"), key("User", "name")]
        );
    }

    #[test]
    fn an_empty_project_has_three_empty_lists() {
        let db = db_with(&[]);
        assert_eq!(
            declared_entity_names(db.reference(), CLIENT),
            &Vec::<EntityName>::new()
        );
        assert_eq!(declared_field_keys(db.reference(), CLIENT), &Vec::new());
        assert_eq!(entrypoint_keys(db.reference(), CLIENT), &Vec::new());
    }
}
