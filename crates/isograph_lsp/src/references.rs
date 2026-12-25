use std::collections::BTreeMap;

use common_lang_types::{EntityName, RelativePathToSourceFile, ValueKeyName, VariantName};
use isograph_compiler::{
    ClientId, CompilationProfile, Definition, DefinitionLocation, IsographDb, LiteralId,
    LiteralSpan, SelectableKey, entity_definition_locations, selectable_definition_locations,
    selectable_for_selectable_name_path, type_parameter_for_path, value_key_definitions,
    variable_for_path, variant_definitions,
};
use isograph_parser::{
    IsographResolutionNode as Node, SelectionItem, SelectionNameWrapperParent, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::definition::{
    add_declaration, declared_value_key, declared_variant, definition_in_literal,
};
use crate::hover::ast_at_lsp_position;
use crate::line_index::iso_literal_line_index;
use crate::reference_index::{
    Place, entity_of_value_key, entity_uses, literal_references_by_id, selectable_uses,
    type_parameter_uses, value_key_uses, variable_uses, variant_uses,
};

pub(crate) type RangesByFile = BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferencesUnderCursor {
    Target(References),
    NoTarget,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct References {
    /// A built-in definition is not listed.
    pub declarations: Vec<DefinitionLocation>,
    /// A file with no reference has no entry.
    pub references: RangesByFile,
}

/// Returns `None` when `position` is not inside an iso literal.
pub fn references_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<ReferencesUnderCursor> {
    let (literal, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    resolve_offset(parsed, cursor.0)
        .and_then(|node| references_of_name(db, literal, node.reference()))
        .map_or(
            ReferencesUnderCursor::NoTarget,
            ReferencesUnderCursor::Target,
        )
        .wrap_some()
}

/// `None` when the name has no definition.
fn references_of_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    node: &Node<'_>,
) -> Option<References> {
    let client = literal.client;
    let references = || literal_references_by_id(db, literal);
    match node {
        Node::EntityNameWrapper(name) => match type_parameter_for_path(name) {
            Some(parameter) => {
                type_parameter_references(db, literal, LiteralSpan(parameter.location))
            }
            None => entity_references(db, client, name.inner.0).clone(),
        },
        Node::TypeParameterNameWrapper(name) => {
            let parameter = LiteralSpan(name.parent.inner.item.location);
            type_parameter_references(db, literal, parameter)
        }
        Node::VariableNameWrapper(name) => {
            let variable = LiteralSpan(variable_for_path(name)?.name.location);
            variable_references(db, literal, variable)
        }
        Node::SelectableNameWrapper(name) => {
            let field = selectable_for_selectable_name_path(db, client, name).ok()?;
            selectable_references(db, client, field).clone()
        }
        Node::ValueKeyNameWrapper(name) => {
            let references =
                value_key_references(db, client, entity_of_value_key(name), name.inner.0);
            with_declaration(references.clone(), declared_value_key(db, literal, name))
        }
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                let field = references()?.selected_field(selection.inner)?;
                selectable_references(db, client, field).clone()
            }
            SelectionNameWrapperParent::AliasedSelection(selection) => {
                match selection.inner.item.item.reference() {
                    SelectionItem::SelectionSet(_) => None,
                    item @ (SelectionItem::Field(_) | SelectionItem::Loadable(_)) => {
                        let field = references()?.selected_field(item.selected_field()?)?;
                        selectable_references(db, client, field).clone()
                    }
                    SelectionItem::Variant(variant) => {
                        let (entity, name) = references()?.selected_variant(variant)?;
                        variant_references(db, client, entity, name).clone()
                    }
                }
            }
        },
        Node::VariantNameWrapper(name) => {
            let (entity, variant) = references()?.variant(name)?;
            let references = variant_references(db, client, entity, variant);
            with_declaration(references.clone(), declared_variant(db, literal, name))
        }
        _ => None,
    }
}

/// Adds the declaration of a member. `references` is `None` when the type does
/// not have the member, and then nothing refers to the declaration.
fn with_declaration(
    references: Option<References>,
    declaration: Option<DefinitionLocation>,
) -> Option<References> {
    if declaration.is_none() {
        return references;
    }
    let mut references = references.unwrap_or_default();
    add_declaration(&mut references.declarations, declaration);
    references.wrap_some()
}

#[memo]
fn entity_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<References> {
    let definitions = entity_definition_locations(db, client, name);
    references_to(db, client, definitions, entity_uses(db, client, name))
}

#[memo]
fn selectable_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<References> {
    let definitions = selectable_definition_locations(db, client, field).map(Definition::Source);
    let uses = selectable_uses(db, client, field);
    references_to(db, client, definitions, uses)
}

#[memo]
fn value_key_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: ValueKeyName,
) -> Option<References> {
    let definitions = value_key_definitions(db, client, entity, name);
    let uses = value_key_uses(db, client, entity, name);
    references_to(db, client, definitions, uses)
}

#[memo]
fn variant_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> Option<References> {
    let definitions = variant_definitions(db, client, entity, name);
    let uses = variant_uses(db, client, entity, name);
    references_to(db, client, definitions, uses)
}

fn type_parameter_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
) -> Option<References> {
    let definition = definition_in_literal(db, literal, parameter).map(Definition::Source);
    let uses = type_parameter_uses(db, literal, parameter)?;
    references_to(db, literal.client, definition.into_iter(), uses.as_slice())
}

fn variable_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    variable: LiteralSpan,
) -> Option<References> {
    let definition = definition_in_literal(db, literal, variable).map(Definition::Source);
    let uses = variable_uses(db, literal, variable)?;
    references_to(db, literal.client, definition.into_iter(), uses.as_slice())
}

/// `None` when there is no definition.
fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definitions: impl Iterator<Item = Definition>,
    uses: &[Place],
) -> Option<References> {
    let mut definitions = definitions.peekable();
    definitions.peek()?;
    References {
        declarations: definitions
            .filter_map(Definition::source)
            .collect::<Vec<_>>(),
        references: ranges_by_file(db, client, uses.iter())?,
    }
    .wrap_some()
}

/// `None` when one of the files has no text.
pub(crate) fn ranges_by_file<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    mut places: impl Iterator<Item = &'a Place>,
) -> Option<RangesByFile> {
    let mut ranges = BTreeMap::<_, Vec<_>>::new();
    places.try_for_each(|(path, span)| {
        let index = iso_literal_line_index(db, client, path.dereference()).as_ref()?;
        ranges
            .entry(path.dereference())
            .or_default()
            .push(index.range(span.dereference()));
        ().wrap_some()
    })?;
    ranges.wrap_some()
}
