use std::collections::BTreeMap;

use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, IsographDb, LiteralSpan, ReferenceTarget,
    references_in_file, source_file_paths,
};
use isograph_parser::resolve_offset;
use prelude::Postfix;

use crate::entity_or_selectable::{Declared, EntityOrSelectable, entity_or_selectable_of_node};
use crate::hover::iso_literal_at_lsp_position;
use crate::line_index::iso_literal_line_index;
use crate::markdown::{LiteralId, parsed_iso_literal_by_id};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferencesUnderCursor {
    Target(References),
    NoTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct References {
    pub declaration: DefinitionLocation,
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
    entity_or_selectable_at(db, client, literal_id, cursor)
        .as_ref()
        .and_then(EntityOrSelectable::declared)
        .map_or(ReferencesUnderCursor::NoTarget, |item| {
            ReferencesUnderCursor::Target(references_to(db, client, item.reference()))
        })
        .wrap_some()
}

fn entity_or_selectable_at<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    cursor: LiteralSpan,
) -> Option<EntityOrSelectable> {
    let parsed = parsed_iso_literal_by_id(db, literal_id)?;
    entity_or_selectable_of_node(
        db,
        client,
        literal_id,
        resolve_offset(parsed, cursor.0)?.reference(),
    )?
    .ok()
}

fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &Declared<'_>,
) -> References {
    let target = item.reference_target();
    References {
        declaration: item.definition(),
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
    let references = references_in_file(db, client, path).as_ref()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    let ranges = references
        .iter()
        .filter(|reference| reference.item == target)
        .map(|reference| line_index.range(reference.location))
        .collect::<Vec<_>>();
    (!ranges.is_empty()).to_option().map(|()| ranges)
}
