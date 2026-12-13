use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName,
};
use isograph_parser::{IsoLiteralItem, SelectableDeclaration};
use pico_macros::memo;
use prelude::Postfix;
use span::Span;

use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError};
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
    /// that the type after `to` names.
    To(EntityName),
    /// `field P.f to [!]`: the type after `to` has a list whose inner type did not parse.
    Unparsed,
}

impl SelectableKind {
    /// The entity selections under a selection of a selectable of this kind select on.
    pub fn target_entity(self) -> Option<EntityName> {
        match self {
            SelectableKind::Opaque | SelectableKind::Unparsed => None,
            SelectableKind::To(entity) => entity.wrap_some(),
        }
    }
}

impl Selectable {
    /// The entity selections under a selection of this selectable select on.
    pub fn target_entity(&self) -> Option<EntityName> {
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

/// What the source files define under one name.
pub(crate) enum Definitions<T> {
    Undefined,
    Unique(T),
    Duplicated,
}

impl<T> Definitions<T> {
    pub(crate) fn count(mut definitions: impl Iterator<Item = T>) -> Self {
        match (definitions.next(), definitions.next()) {
            (None, _) => Definitions::Undefined,
            (Some(definition), None) => Definitions::Unique(definition),
            (Some(_), Some(_)) => Definitions::Duplicated,
        }
    }
}

/// The definitions of the entity named `entity_name`.
pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Definitions<Entity> {
    Definitions::count(
        source_entity_definitions(db, client, entity_name)
            .iter()
            .copied(),
    )
}

/// The definitions of the selectable named `selectable_name` on the entity named
/// `entity_name`.
pub(crate) fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Definitions<Selectable> {
    Definitions::count(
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
    match entity_definitions(db, client, entity_name) {
        Definitions::Unique(entity) => entity.wrap_ok(),
        Definitions::Undefined => {
            Diagnostic::new(format!("Entity `{entity_name}` is not defined."), None).wrap_err()
        }
        Definitions::Duplicated => Diagnostic::new(
            format!("Entity `{entity_name}` is defined more than once."),
            None,
        )
        .wrap_err(),
    }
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
    match selectable_definitions(db, client, entity_name, selectable_name) {
        Definitions::Unique(selectable) => selectable.wrap_ok(),
        Definitions::Undefined => Diagnostic::new(
            format!("Field `{entity_name}.{selectable_name}` is not defined."),
            None,
        )
        .wrap_err(),
        Definitions::Duplicated => Diagnostic::new(
            format!("Field `{entity_name}.{selectable_name}` is defined more than once."),
            None,
        )
        .wrap_err(),
    }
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
        .as_ref()
        .map(|selectable| selectable.kind)
        .map_err(Clone::clone)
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
        .clone()?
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
        })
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

/// Every selectable on the entity named `entity_name` that exactly one source file
/// declaration defines, by name.
#[memo]
pub fn selectables_for_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Vec<Selectable>> {
    entity_named(db, client, entity_name).clone()?;
    let source =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => {
                (declaration.parent_type.item.0 == entity_name).then(|| {
                    selectable_of_declaration(
                        source_item.path,
                        source_item.literal_start,
                        declaration,
                    )
                })
            }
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
        .into_values()
        .filter_map(|definitions| {
            <[Selectable; 1]>::try_from(definitions)
                .ok()
                .map(|[selectable]| selectable)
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
            IsoLiteralItem::Entity(declaration) => {
                (declaration.name.item.0 == entity_name).then(|| Entity {
                    name: entity_name,
                    definition: DefinitionLocation {
                        path: source_item.path,
                        span: declaration
                            .name
                            .location
                            .with_offset(source_item.literal_start),
                    },
                })
            }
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
                .then(|| {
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
            .filter_map(move |(extraction, parsed)| {
                let item = parsed.item.as_ref()?.item.item.as_ref()?;
                SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index.0 as u32,
                    item: item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some()
            })
    })
}

/// The selectable `declaration`, in the literal at byte `literal_start` of `path`, defines.
pub(crate) fn selectable_of_declaration(
    path: RelativePathToSourceFile,
    literal_start: u32,
    declaration: &SelectableDeclaration,
) -> Selectable {
    Selectable {
        name: declaration.name.item.0,
        parent_entity: declaration.parent_type.item.0,
        description: declaration
            .description
            .map(|description| description.item.0),
        kind: match declaration.target_type.as_ref() {
            None => SelectableKind::Opaque,
            Some(target_type) => wrapper_of_type_annotation(target_type.item.reference())
                .and_then(|wrapper| wrapper.inner_values().next().copied())
                .map_or(SelectableKind::Unparsed, SelectableKind::To),
        },
        definition: DefinitionLocation {
            path,
            span: declaration.name.location.with_offset(literal_start),
        },
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{EntityName, SelectableName};
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::entrypoint_keys;
    use crate::test_profile::{DEMO, DEMO_ENTRYPOINT, TestProfile};
    use crate::validation::SelectableKey;
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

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

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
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
    fn an_empty_project_has_no_keys() {
        let db = db_with(&[]);
        assert_eq!(entrypoint_keys(db.reference(), CLIENT), &Vec::new());
    }
}
