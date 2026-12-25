use std::collections::BTreeMap;

use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, EntityMember, IsographDb, LiteralId,
    LiteralSpan, MemberName, entity_definition_locations, member_definitions,
    selectable_definition_locations,
};
use isograph_parser::resolve_offset;
use prelude::Postfix;

use crate::entity_or_selectable::{
    NavigationTarget, ReferenceTarget, entity_or_selectable_of_node,
};
use crate::hover::iso_literal_at_lsp_position;
use crate::line_index::iso_literal_line_index;
use crate::markdown::{document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::{
    Place, entity_uses, parameter_uses, selectable_uses, value_key_uses, variant_uses,
};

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
                ReferenceTarget::Entity(name) => {
                    entity_definition_locations(db, client, name).next()
                }
                ReferenceTarget::Selectable(key) => {
                    selectable_definition_locations(db, client, key)
                        .next()
                        .map(Some)
                }
                ReferenceTarget::Member(member) => member_definitions(db, client, member).next(),
            };
            match definition {
                Some(declaration) => {
                    ReferencesUnderCursor::Target(references_to(db, client, target, declaration)?)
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
    let mut ranges = Vec::new();
    parameter_uses(parsed, parameter, |span| {
        ranges.push(line_index.range(span.in_file(start)));
    });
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

/// `None` when one of the files has no text.
pub(crate) fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
    declaration: Option<DefinitionLocation>,
) -> Option<References> {
    let mut references = BTreeMap::<_, Vec<_>>::new();
    uses_of(db, client, target)
        .iter()
        .try_for_each(|(path, span)| {
            let line_index = iso_literal_line_index(db, client, path.dereference()).as_ref()?;
            references
                .entry(path.dereference())
                .or_default()
                .push(line_index.range(span.dereference()));
            ().wrap_some()
        })?;
    References {
        declaration,
        references,
    }
    .wrap_some()
}

pub(crate) fn uses_of<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
) -> &[Place] {
    match target {
        ReferenceTarget::Entity(name) => entity_uses(db, client, name),
        ReferenceTarget::Selectable(field) => selectable_uses(db, client, field),
        ReferenceTarget::Member(EntityMember { entity, member }) => match member {
            MemberName::Key(name) => value_key_uses(db, client, entity, name),
            MemberName::Variant(name) => variant_uses(db, client, entity, name),
        },
    }
}
