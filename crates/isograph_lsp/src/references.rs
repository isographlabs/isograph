use std::collections::BTreeMap;

use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, IsographDb, LiteralSpan, entity_named,
    member_definitions, selectable_named, source_file_paths,
};
use isograph_parser::resolve_offset;
use prelude::Postfix;

use crate::entity_or_selectable::{NavigationTarget, entity_or_selectable_of_node};
use crate::hover::iso_literal_at_lsp_position;
use crate::line_index::iso_literal_line_index;
use crate::markdown::{LiteralId, document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::{ReferenceTarget, parameter_uses, references_in_file};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferencesUnderCursor {
    Target(References),
    NoTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct References {
    pub declaration: Option<DefinitionLocation>,
    /// A file with no reference has no entry.
    pub references: BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>,
}

/// Returns `None` when `position` is not inside an iso literal.
pub fn references_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<ReferencesUnderCursor> {
    let (literal_id, cursor) = iso_literal_at_lsp_position(db, client, path, position)?;
    match entity_or_selectable_at(db, client, literal_id, cursor) {
        Some(NavigationTarget::Schema(target)) => {
            let definition = match target {
                ReferenceTarget::Entity(name) => entity_named(db, client, name)
                    .as_ref()
                    .ok()
                    .map(|entity| entity.definition),
                ReferenceTarget::Selectable(key) => selectable_named(db, client, key)
                    .as_ref()
                    .ok()
                    .map(|field| field.definition.wrap_some()),
                ReferenceTarget::Member(member) => member_definitions(db, client, member).next(),
            };
            match definition {
                Some(declaration) => {
                    ReferencesUnderCursor::Target(references_to(db, client, target, declaration))
                }
                None => ReferencesUnderCursor::NoTarget,
            }
        }
        Some(NavigationTarget::Parameter(parameter)) => {
            ReferencesUnderCursor::Target(type_parameter_references(db, literal_id, parameter)?)
        }
        None => ReferencesUnderCursor::NoTarget,
    }
    .wrap_some()
}

fn entity_or_selectable_at<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    cursor: LiteralSpan,
) -> Option<NavigationTarget> {
    let parsed = parsed_iso_literal_by_id(db, literal_id)?;
    entity_or_selectable_of_node(db, client, resolve_offset(parsed, cursor.0)?.reference())
}

pub(crate) fn type_parameter_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    parameter: LiteralSpan,
) -> Option<References> {
    let start = document_iso_literal(db, literal_id)
        .as_ref()?
        .iso_literal_start_index;
    let line_index = iso_literal_line_index(db, literal_id.client, literal_id.path).as_ref()?;
    let parsed = parsed_iso_literal_by_id(db, literal_id)?;
    let item = parsed.item.as_ref().ok()?.item.item.item.reference();
    let ranges = parameter_uses(item, parameter)
        .map(|span| line_index.range(span.in_file(start)))
        .collect::<Vec<_>>();
    References {
        declaration: DefinitionLocation::of_name(literal_id.path, start, parameter.0).wrap_some(),
        references: if ranges.is_empty() {
            BTreeMap::new()
        } else {
            BTreeMap::from([(literal_id.path, ranges)])
        },
    }
    .wrap_some()
}

pub(crate) fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
    declaration: Option<DefinitionLocation>,
) -> References {
    References {
        declaration,
        references: source_file_paths(db, client)
            .iter()
            .filter_map(|path| {
                references_in_file_to(db, client, path.dereference(), target)
                    .map(|ranges| (path.dereference(), ranges))
            })
            .collect(),
    }
}

fn references_in_file_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    target: ReferenceTarget,
) -> Option<Vec<lsp_types::Range>> {
    let mut references = references_in_file(db, client, path)
        .as_ref()?
        .iter()
        .filter(|reference| reference.item == target)
        .peekable();
    references.peek()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    references
        .map(|reference| line_index.range(reference.location))
        .collect::<Vec<_>>()
        .wrap_some()
}
