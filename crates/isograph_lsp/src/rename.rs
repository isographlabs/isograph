use std::fmt::Display;

use common_lang_types::{EntityName, RelativePathToSourceFile, VariableName, VariantName};
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, FileOffset, FileSpan, IsoType, IsographDb,
    LiteralId, LiteralSpan, RecordStep, SelectableKey, annotation_that_can_name_a_type_parameter,
    editable_calls, entity_definition_locations, field_parent, item_context_with,
    overlapping_field_definitions, read_only_declaration, root_type,
    selectable_for_selectable_name_path, selection_body_context_with, source_file_paths,
    type_parameter_for_path, unreadable_source_files, variable_for_path, variant_definitions,
    written_field_name,
};
use isograph_parser::{
    IsographResolutionNode as Node, SelectionItemParent, SelectionNameWrapperParent,
    VariantNameWrapperParent, identifier, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::definition::definition_in_literal;
use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::hover::{iso_literal_at_file_offset, resolved_position_at_lsp_position};
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::{
    Place, entity_uses, literal_references_by_id, member_of_value_key, selectable_uses,
    undefined_selectable_use, uses_of_parameter, variant_uses,
};
use crate::references::{RangesByFile, ranges_by_file};

pub fn prepare_rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> LSPRuntimeResult<lsp_types::Range> {
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)
        .ok_or(LSPRuntimeError::ExpectedError)?;
    check_literal(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    let places =
        places_of_name(db, literal, node.reference()).ok_or(LSPRuntimeError::ExpectedError)??;
    check_cursor(path, position, places.reference()).ok_or(LSPRuntimeError::ExpectedError)?;
    match token_range_at_lsp_position(db, client, path, position) {
        Some(TokenUnderCursor::Token(range)) => range.wrap_ok(),
        Some(TokenUnderCursor::BetweenTokens) | None => LSPRuntimeError::ExpectedError.wrap_err(),
    }
}

pub fn rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)
        .ok_or(LSPRuntimeError::ExpectedError)?;
    check_literal(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    let places =
        places_of_name(db, literal, node.reference()).ok_or(LSPRuntimeError::ExpectedError)??;
    let new_identifier = identifier(new_name).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!("`{new_name}` is not an Isograph identifier."))
    })?;
    if let Some(path) = undefined_use(db, literal, node.reference(), new_identifier) {
        return LSPRuntimeError::RequestFailed(format!(
            "Cannot rename to `{new_name}`, because `{}` uses `{new_name}` without a definition.",
            path.lookup()
        ))
        .wrap_err();
    }
    check_cursor(path, position, places.reference()).ok_or(LSPRuntimeError::ExpectedError)?;
    places.wrap_ok()
}

/// `None` when none of `places` contains the character after `position`.
fn check_cursor(
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    places: &RangesByFile,
) -> Option<()> {
    places
        .get(path.reference())?
        .iter()
        .any(|range| range.start <= position && position < range.end)
        .to_option()
}

fn check_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<()> {
    let LiteralId { client, path, .. } = literal;
    source_file_paths(db, client)
        .contains(path.reference())
        .to_option()?;
    let span = document_iso_literal(db, literal)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its document")
        .span();
    editable(db, client, path, span)
}

/// The places of the name at `node`. `None` when it cannot be renamed.
fn places_of_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    node: &Node<'_>,
) -> Option<LSPRuntimeResult<RangesByFile>> {
    let client = literal.client;
    let references = || literal_references_by_id(db, literal);
    match node {
        Node::EntityNameWrapper(name) => match type_parameter_for_path(name) {
            Some(parameter) => {
                let parameter = LiteralSpan(parameter.location);
                parameter_places(db, literal, parameter)
            }
            None => entity_places(db, client, name.inner.0).clone(),
        },
        Node::TypeParameterNameWrapper(name) => {
            let parameter = LiteralSpan(name.parent.inner.item.location);
            parameter_places(db, literal, parameter)
        }
        Node::VariableNameWrapper(name) => {
            let variable = LiteralSpan(variable_for_path(name)?.name.location);
            parameter_places(db, literal, variable)
        }
        Node::SelectableNameWrapper(name) => {
            let field = selectable_for_selectable_name_path(db, client, name).ok()?;
            selectable_places(db, client, field).clone()
        }
        Node::ValueKeyNameWrapper(name) => {
            selectable_places(db, client, member_of_value_key(db, client, name)).clone()
        }
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                let field = references()?.selected_field(selection.inner)?;
                selectable_places(db, client, field).clone()
            }
            SelectionNameWrapperParent::AliasedSelection(_) => return None,
        },
        Node::VariantNameWrapper(name) => {
            let (entity, name) = references()?.variant(name)?;
            variant_places(db, client, entity, name).clone()
        }
        _ => return None,
    }
    .wrap_some()
}

/// The first file that uses `new_name` without a definition, if that use would
/// refer to the name at `node` after the rename.
fn undefined_use<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    node: &Node<'_>,
    new_name: StringKey,
) -> Option<RelativePathToSourceFile> {
    let LiteralId { client, path, .. } = literal;
    let references = || literal_references_by_id(db, literal);
    let literal_uses = |is_use: &dyn Fn(&Node<'_>) -> bool| {
        let mut used = false;
        parsed_iso_literal_by_id(db, literal)
            .for_each_path(|node| used |= is_use(node.item.reference()));
        used.to_option().map(|()| path)
    };
    let field = match node {
        Node::EntityNameWrapper(_) | Node::TypeParameterNameWrapper(_) => {
            let entity = new_name.to::<EntityName>();
            if entity_definition_locations(db, client, entity)
                .next()
                .is_some()
            {
                return None;
            }
            if let Node::EntityNameWrapper(name) = node
                && type_parameter_for_path(name).is_none()
            {
                let (path, _) = entity_uses(db, client, entity).first()?;
                return path.dereference().wrap_some();
            }
            return literal_uses(&|node| {
                matches!(node, Node::EntityNameWrapper(name)
                    if name.inner.0 == entity
                        && annotation_that_can_name_a_type_parameter(name).is_some()
                        && type_parameter_for_path(name).is_none())
            });
        }
        Node::VariableNameWrapper(_) => {
            return literal_uses(&|node| {
                matches!(node, Node::VariableNameWrapper(name)
                    if name.inner.0 == new_name.to::<VariableName>()
                        && variable_for_path(name).is_none())
            });
        }
        Node::VariantNameWrapper(name) => {
            let (entity, _) = references()?.variant(name)?;
            let name = new_name.to();
            if variant_definitions(db, client, entity, name)
                .next()
                .is_some()
            {
                return None;
            }
            let (path, _) = variant_uses(db, client, entity, name).first()?;
            return path.dereference().wrap_some();
        }
        Node::SelectableNameWrapper(name) => {
            selectable_for_selectable_name_path(db, client, name).ok()?
        }
        Node::ValueKeyNameWrapper(name) => member_of_value_key(db, client, name),
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                references()?.selected_field(selection.inner)?
            }
            SelectionNameWrapperParent::AliasedSelection(_) => return None,
        },
        _ => return None,
    };
    undefined_selectable_use(db, client, field.entity(), new_name.to()).dereference()
}

#[memo]
fn entity_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = one_definition(name, entity_definition_locations(db, client, name))?;
    places_in_project(db, client, definition, entity_uses(db, client, name))
}

#[memo]
fn selectable_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> LSPRuntimeResult<RangesByFile> {
    let parent = field_parent(db, client, field)
        .as_ref()
        .map_err(|_| LSPRuntimeError::ExpectedError)?;
    check_parent_type(db, client, parent)?;
    let definition = one_definition(
        written_field_name(db, client, field),
        overlapping_field_definitions(db, client, field),
    )?
    .ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename `{}`, because a plugin defines it.",
            written_field_name(db, client, field)
        ))
    })?;
    let uses = selectable_uses(db, client, field);
    let places = places_in_project(db, client, definition, uses)?;
    check_selections(db, client, uses)?;
    places.wrap_ok()
}

#[memo]
fn variant_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> LSPRuntimeResult<RangesByFile> {
    check_parent_entity(db, client, entity).clone()?;
    let definition = one_definition(
        format_args!("{entity}.{name}"),
        variant_definitions(db, client, entity, name),
    )?;
    let uses = variant_uses(db, client, entity, name);
    let places = places_in_project(db, client, definition, uses)?;
    check_selections(db, client, uses)?;
    places.wrap_ok()
}

/// The places of the parameter or the type parameter that `literal` defines at
/// `parameter`.
fn parameter_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = definition_in_literal(db, literal, parameter);
    let uses = uses_of_parameter(db, literal, parameter);
    uses_and_definition(db, literal.client, uses.as_slice(), definition)
}

/// The only one of `definitions`, which are the definitions of `name`. A name
/// without a definition has no reason to show, because it has its own error.
fn one_definition<T>(
    name: impl Display,
    mut definitions: impl Iterator<Item = T>,
) -> LSPRuntimeResult<T> {
    let definition = definitions.next().ok_or(LSPRuntimeError::ExpectedError)?;
    match definitions.next() {
        Some(_) => LSPRuntimeError::RequestFailed(format!(
            "Cannot rename `{name}` without a unique definition."
        ))
        .wrap_err(),
        None => definition.wrap_ok(),
    }
}

/// The ranges of a name that every file of the project can use.
fn places_in_project<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: DefinitionLocation,
    uses: &[Place],
) -> LSPRuntimeResult<RangesByFile> {
    check_edit(db, client, definition.path, definition.span)?;
    let places = uses_and_definition(db, client, uses, definition)?;
    check_sources_readable(db, client)?;
    uses.iter().try_for_each(|(path, span)| {
        check_edit(db, client, path.dereference(), span.dereference())
    })?;
    places.wrap_ok()
}

/// The ranges of all edits of a rename, or an error if a declaration with
/// `@readonly` contains one of them.
fn uses_and_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    uses: &[Place],
    definition: DefinitionLocation,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = (definition.path, definition.span);
    check_not_read_only(db, client, definition)?;
    uses.iter()
        .try_for_each(|place| check_not_read_only(db, client, place.dereference()))?;
    let places = uses.iter().chain(std::iter::once(definition.reference()));
    ranges_by_file(db, client, places).ok_or(LSPRuntimeError::ExpectedError)
}

fn check_not_read_only<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    (path, span): Place,
) -> LSPRuntimeResult<()> {
    let (literal, _) = iso_literal_at_file_offset(db, client, path, FileOffset(span.0.start))
        .ok_or(LSPRuntimeError::ExpectedError)?;
    match read_only_declaration(parsed_iso_literal_by_id(db, literal)) {
        Some(declaration) => LSPRuntimeError::RequestFailed(format!(
            "Cannot rename, because that would change the declaration of `{}`, which has \
             `@readonly`.",
            declaration.name.item.0
        ))
        .wrap_err(),
        None => ().wrap_ok(),
    }
}

fn check_sources_readable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> LSPRuntimeResult<()> {
    match unreadable_source_files(db, client).first() {
        Some(path) => LSPRuntimeError::RequestFailed(format!(
            "Cannot rename while `{}` cannot be read, because it may use the name.",
            path.lookup()
        ))
        .wrap_err(),
        None => ().wrap_ok(),
    }
}

fn check_edit<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> LSPRuntimeResult<()> {
    editable(db, client, path, span).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename across files. Check the iso import and syntax in `{}` before renaming.",
            path.lookup()
        ))
    })
}

fn editable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> Option<()> {
    let calls = editable_calls(db, client, path).as_ref()?;
    let next = calls.partition_point(|call| call.0.end <= span.0.start);
    calls.get(next)?.0.contains(span.0).to_option()
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().to_option().map(|()| first)
}

fn check_parent_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
) -> LSPRuntimeResult<()> {
    let IsoType::Entity(entity) = record else {
        return ().wrap_ok();
    };
    check_parent_entity(db, client, entity.name()).clone()?;
    entity
        .arguments()
        .iter()
        .try_for_each(|argument| check_parent_type(db, client, argument))
}

#[memo]
fn check_parent_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> LSPRuntimeResult<()> {
    let mut definitions = entity_definition_locations(db, client, name);
    let definition = definitions.next().ok_or(LSPRuntimeError::ExpectedError)?;
    if definitions.next().is_some() {
        return LSPRuntimeError::RequestFailed(format!(
            "Cannot rename through `{name}` without a unique type definition."
        ))
        .wrap_err();
    }
    check_edit(db, client, definition.path, definition.span)
}

fn check_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    uses: &[Place],
) -> LSPRuntimeResult<()> {
    uses.iter().try_for_each(|(path, span)| {
        check_selection(db, client, path.dereference(), span.dereference())
    })
}

// A field target or variant payload can redirect a nested selection.
fn check_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> LSPRuntimeResult<()> {
    let node = reference_node(db, client, path, span).ok_or(LSPRuntimeError::ExpectedError)?;
    let arm = match node.reference() {
        Node::ValueKeyNameWrapper(_) => return ().wrap_ok(),
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Value(_) => return ().wrap_ok(),
            VariantNameWrapperParent::MatchArm(arm) => arm.wrap_some(),
            VariantNameWrapperParent::Selection(_) | VariantNameWrapperParent::Declaration(_) => {
                None
            }
        },
        _ => None,
    };
    let mut checked = ().wrap_ok();
    let mut check = |step: RecordStep<'_>| {
        if checked.is_ok() {
            checked = check_step(db, client, step);
        }
    };
    let record = match arm {
        Some(arm) => {
            let matched = arm.parent.parent.parent.reference();
            selection_body_context_with(db, client, matched, &mut check)
        }
        None => {
            let item = selection_item(node.reference()).ok_or(LSPRuntimeError::ExpectedError)?;
            if item.enclosing_item().is_err() {
                return check_parent_type(db, client, root_type().reference());
            }
            item_context_with(db, client, item, &mut check)
        }
    };
    checked?;
    record.map(drop).map_err(|_| LSPRuntimeError::ExpectedError)
}

fn check_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step: RecordStep<'_>,
) -> LSPRuntimeResult<()> {
    match step {
        RecordStep::Record(record) => check_parent_type(db, client, record),
        RecordStep::Field(key) => {
            let definition = unique_field_definition(db, client, key).ok_or_else(|| {
                LSPRuntimeError::RequestFailed(format!(
                    "Cannot rename through `{}` without a unique field definition.",
                    written_field_name(db, client, key)
                ))
            })?;
            check_edit(db, client, definition.path, definition.span)
        }
        RecordStep::Variant((entity, name)) => check_variant(db, client, entity, name),
    }
}

fn check_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> LSPRuntimeResult<()> {
    unique(variant_definitions(db, client, entity, name))
        .map(drop)
        .ok_or_else(|| {
            LSPRuntimeError::RequestFailed(format!(
                "Cannot rename through `{entity}.{name}` without a unique variant definition."
            ))
        })
}

#[memo]
fn unique_field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<DefinitionLocation> {
    unique(overlapping_field_definitions(db, client, key)).flatten()
}

fn reference_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> Option<Node<'_>> {
    let (literal, cursor) = iso_literal_at_file_offset(db, client, path, FileOffset(span.0.start))?;
    resolve_offset(parsed_iso_literal_by_id(db, literal), cursor.0)
}

fn selection_item<'a, 'db>(node: &'a Node<'db>) -> Option<&'a SelectionItemParent<'db>> {
    match node {
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(field) => field.parent.reference().wrap_some(),
            SelectionNameWrapperParent::AliasedSelection(_) => None,
        },
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Selection(variant) => variant.parent.reference().wrap_some(),
            VariantNameWrapperParent::Value(_)
            | VariantNameWrapperParent::MatchArm(_)
            | VariantNameWrapperParent::Declaration(_) => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests;
