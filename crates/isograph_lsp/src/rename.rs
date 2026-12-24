use std::collections::BTreeMap;

use common_lang_types::{EntityName, RelativePathToSourceFile, TypeParameterName, VariantName};
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, EntityMember, FileOffset, FileSpan,
    HostLanguage, IsoType, IsographDb, LiteralId, LiteralSpan, MemberName, SelectableKey,
    SelectionParent, WithFileSpan, editable_calls, entity_definition_locations,
    entity_for_selection_set_path, entity_name_error, entity_named, field_parent,
    iso_literals_in_file, item_context, member_definitions, overlapping_field_definitions,
    parsed_iso_literal, selectable_named, source_file_paths, variable_name_error,
    variant_name_error,
};
use isograph_parser::{
    ArmPattern, EntityNameWrapperParent, IsographResolutionNode as Node, LoadableDeclarationParent,
    LoadableDeclarationPath, ParsedIsoLiteral, SelectionBodyParent, SelectionItemParent,
    SelectionNameWrapperParent, SelectionSetParent, SelectionSetPath, SelectionSlotPath,
    TypeParameterListParent, TypeParameterNameWrapperPath, VariableDeclarationListParent,
    VariableDeclarationPath, VariableNameWrapperParent, VariableNameWrapperPath,
    VariantNameWrapperParent, identifier, items_that_parsed, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan};

use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::entity_or_selectable::{
    NavigationTarget, entity_or_selectable_of_node, schema_declaration_name,
};
use crate::hover::{iso_literal_at_file_offset, resolved_position_at_lsp_position};
use crate::line_index::iso_literal_line_index;
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::{ReferenceTarget, references_in_file};
use crate::references::{References, references_to, type_parameter_references};

enum RenameTarget {
    Schema((ReferenceTarget, DefinitionLocation)),
    Parameter((LiteralId, LiteralSpan)),
}

pub fn prepare_rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Range> {
    if let RenameTarget::Schema((target, _)) = rename_target(db, client, path, position)?
        && check_sources(db, client, target).is_err()
    {
        return None;
    }
    match token_range_at_lsp_position(db, client, path, position)? {
        TokenUnderCursor::Token(range) => range.wrap_some(),
        TokenUnderCursor::BetweenTokens => None,
    }
}

pub fn rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    new_name: &str,
) -> LSPRuntimeResult<BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>> {
    let target = rename_target(db, client, path, position).ok_or(LSPRuntimeError::ExpectedError)?;
    let name = identifier(new_name).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!("`{new_name}` is not an Isograph identifier."))
    })?;
    let conflict = || {
        LSPRuntimeError::RequestFailed(format!(
            "Renaming to `{new_name}` would conflict with another name in this scope."
        ))
    };
    let mut references = match target {
        RenameTarget::Parameter((literal, parameter)) => {
            let parsed =
                parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
            check_parameter(db, client, parsed, parameter, name).ok_or_else(conflict)?;
            type_parameter_references(db, literal, parameter)
                .ok_or(LSPRuntimeError::ExpectedError)?
        }
        RenameTarget::Schema((target, definition)) => {
            let name_error = match target {
                ReferenceTarget::Entity(_) => entity_name_error(name.to()),
                ReferenceTarget::Member(member) => match member.member {
                    MemberName::Variant(_) => variant_name_error(name.to()),
                    MemberName::Key(_) => None,
                },
                ReferenceTarget::Selectable(_) => None,
            };
            if let Some(error) = name_error {
                return LSPRuntimeError::RequestFailed(error.to_string()).wrap_err();
            }
            check_sources(db, client, target).clone()?;
            check_schema_name(db, client, target, name).ok_or_else(conflict)?;
            let references = references_to(db, client, target, definition.wrap_some());
            if let ReferenceTarget::Selectable(_)
            | ReferenceTarget::Member(EntityMember {
                member: MemberName::Variant(_),
                ..
            }) = target
            {
                check_response_names(db, client, references.reference(), new_name)?;
            }
            references
        }
    };
    let definition = references
        .declaration
        .ok_or(LSPRuntimeError::ExpectedError)?;
    let index = iso_literal_line_index(db, client, definition.path)
        .as_ref()
        .ok_or(LSPRuntimeError::ExpectedError)?;
    references
        .references
        .entry(definition.path)
        .or_default()
        .push(index.range(definition.span));
    references.references.wrap_ok()
}

fn project_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (RelativePathToSourceFile, &WithFileSpan<ReferenceTarget>)> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        references_in_file(db, client, path.dereference())
            .iter()
            .flatten()
            .map(move |reference| (path.dereference(), reference))
    })
}

#[memo]
fn check_sources<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
) -> LSPRuntimeResult<()> {
    if let ReferenceTarget::Selectable(key) = target {
        let parent = field_parent(db, client, key)
            .as_ref()
            .map_err(|_| LSPRuntimeError::ExpectedError)?;
        check_parent_type(db, client, parent)?;
    }
    project_references(db, client)
        .filter(|(_, reference)| reference.item == target)
        .try_for_each(|(path, reference)| {
            check_edit(db, client, path, reference.location)?;
            if let ReferenceTarget::Selectable(_)
            | ReferenceTarget::Member(EntityMember {
                member: MemberName::Variant(_),
                ..
            }) = target
            {
                check_selection(db, client, path, reference.location)?;
            }
            ().wrap_ok()
        })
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
    let definition = unique(entity_definition_locations(db, client, name)).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename through `{name}` without a unique type definition."
        ))
    })?;
    if let Some(definition) = definition {
        check_edit(db, client, definition.path, definition.span)?;
    }
    ().wrap_ok()
}

// A field target or variant payload can redirect a nested selection.
fn check_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> LSPRuntimeResult<()> {
    let node = reference_node(db, client, path, span).ok_or(LSPRuntimeError::ExpectedError)?;
    if let Node::VariantNameWrapper(name) = node.reference()
        && matches!(name.parent, VariantNameWrapperParent::Value(_))
    {
        return ().wrap_ok();
    }
    if let Node::VariantNameWrapper(name) = node.reference()
        && let VariantNameWrapperParent::MatchArm(arm) = name.parent.reference()
    {
        return checked_body_parent(db, client, arm.parent.parent.parent.reference()).map(drop);
    }
    if let Some(slot) = selection_slot(node.reference()) {
        return checked_selection_parent(db, client, slot.parent.reference()).map(drop);
    }
    let parent =
        reference_parent(db, client, node.reference()).ok_or(LSPRuntimeError::ExpectedError)?;
    check_parent(db, client, parent.reference())
}

fn check_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionParent,
) -> LSPRuntimeResult<()> {
    match parent {
        SelectionParent::Typed(record) => check_parent_type(db, client, record),
        SelectionParent::Written(name) | SelectionParent::Incomplete(name) => {
            check_parent_entity(db, client, name.dereference()).clone()
        }
    }
}

fn checked_selection_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
) -> LSPRuntimeResult<SelectionParent> {
    let parent = match set.parent.reference() {
        SelectionSetParent::SelectableDeclaration(declaration) => {
            SelectionParent::of_declaration(db, client, declaration.inner)
        }
        SelectionSetParent::Selection(body) => return checked_body_parent(db, client, body),
        SelectionSetParent::Item(parent) => return checked_item_parent(db, client, parent),
        SelectionSetParent::VariantSelection(variant) => {
            let parent = checked_item_parent(db, client, variant.parent.reference())?;
            let name = variant.inner.name.item.0;
            check_variant(db, client, parent.reference(), name)?;
            parent
                .variant_payload(db, client, name)
                .ok_or(LSPRuntimeError::ExpectedError)?
        }
    };
    check_parent(db, client, parent.reference())?;
    parent.wrap_ok()
}

fn checked_item_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
) -> LSPRuntimeResult<SelectionParent> {
    match parent.enclosing_item() {
        Ok(selection) => checked_selection_parent(db, client, selection.parent.parent.reference()),
        Err(_) => SelectionParent::root().wrap_ok(),
    }
}

fn checked_body_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    body: &SelectionBodyParent<'_>,
) -> LSPRuntimeResult<SelectionParent> {
    let parent = match body {
        SelectionBodyParent::Field(field) => {
            let parent = checked_item_parent(db, client, field.parent.reference())?;
            let lookup = parent
                .lookup(db, client, field.inner.name.item.0.unchecked_conversion())
                .map_err(|_| LSPRuntimeError::ExpectedError)?;
            let key = lookup.key();
            let definition = unique_field_definition(db, client, key).ok_or_else(|| {
                LSPRuntimeError::RequestFailed(format!(
                    "Cannot rename through `{key}` without a unique field definition."
                ))
            })?;
            check_edit(db, client, definition.path, definition.span)?;
            lookup
                .nested(db, client, field)
                .map_err(|_| LSPRuntimeError::ExpectedError)?
        }
        SelectionBodyParent::MatchArm(arm) => {
            let parent = checked_body_parent(db, client, arm.parent.parent.parent.reference())?;
            if let ArmPattern::Variant(name) = arm.inner.pattern.item.reference() {
                check_variant(db, client, parent.reference(), name.0)?;
            }
            parent
                .arm_payload(db, client, arm)
                .map_err(|_| LSPRuntimeError::ExpectedError)?
        }
    };
    check_parent(db, client, parent.reference())?;
    parent.wrap_ok()
}

fn check_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionParent,
    name: VariantName,
) -> LSPRuntimeResult<()> {
    let entity = parent.entity_name().ok_or(LSPRuntimeError::ExpectedError)?;
    let member = EntityMember {
        entity,
        member: MemberName::Variant(name),
    };
    let definition = unique(member_definitions(db, client, member)).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename through `{entity}.{name}` without a unique variant definition."
        ))
    })?;
    if let Some(definition) = definition {
        check_edit(db, client, definition.path, definition.span)?;
    }

    ().wrap_ok()
}

#[memo]
fn unique_field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<DefinitionLocation> {
    unique(overlapping_field_definitions(
        db,
        client,
        key,
        key.selectable,
    ))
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

fn rename_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<RenameTarget> {
    if !source_file_paths(db, client).contains(path.reference()) {
        return None;
    }
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)?;
    let document = document_iso_literal(db, literal).as_ref()?;
    editable(db, client, path, document.span())?;
    if let Node::SelectionNameWrapper(name) = node.reference()
        && let SelectionNameWrapperParent::AliasedSelection(_) = name.parent.reference()
    {
        return None;
    }
    match entity_or_selectable_of_node(db, client, node.reference())? {
        NavigationTarget::Parameter(parameter) => {
            let parsed = parsed_iso_literal_by_id(db, literal)?;
            let declaration = resolve_offset(parsed, parameter.0)?;
            let count = match declaration.reference() {
                Node::TypeParameterNameWrapper(path) => {
                    let parameter = ParameterScope::of_type_parameter(path);
                    count_paths(parsed, |node| {
                        matches!(node.item.reference(), Node::TypeParameterNameWrapper(candidate)
                            if candidate.inner == path.inner
                                && parameter.overlaps(ParameterScope::of_type_parameter(candidate).reference()))
                    })
                }
                Node::VariableNameWrapper(VariableNameWrapperPath {
                    parent: VariableNameWrapperParent::Declaration(parameter),
                    inner: name,
                }) => {
                    let parameter = ParameterScope::of_variable(parameter);
                    count_paths(parsed, |node| {
                        matches!(node.item.reference(), Node::VariableNameWrapper(VariableNameWrapperPath {
                            parent: VariableNameWrapperParent::Declaration(candidate),
                            inner,
                        }) if inner == name
                            && parameter.overlaps(ParameterScope::of_variable(candidate).reference()))
                    })
                }
                _ => return None,
            };
            (count == 1).to_option()?;
            RenameTarget::Parameter((literal, parameter))
        }
        NavigationTarget::Schema(target) => {
            let definition = match target {
                ReferenceTarget::Entity(name) => {
                    unique(entity_definition_locations(db, client, name))??
                }
                ReferenceTarget::Member(member) => {
                    unique(entity_definition_locations(db, client, member.entity))??;
                    unique(member_definitions(db, client, member))??
                }
                ReferenceTarget::Selectable(key) => {
                    unique_field_definition(db, client, key).dereference()?
                }
            };
            editable(db, client, definition.path, definition.span)?;
            if let Some(span) = schema_declaration_name(node.reference())
                && definition
                    != DefinitionLocation::of_name(path, document.iso_literal_start_index, span)
            {
                return None;
            }
            RenameTarget::Schema((target, definition))
        }
    }
    .wrap_some()
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().to_option().map(|()| first)
}

fn count_paths(parsed: &ParsedIsoLiteral, matches: impl Fn(WithSpan<Node<'_>>) -> bool) -> usize {
    let mut count = 0;
    parsed.for_each_path(|path| {
        if matches(path) {
            count += 1;
        }
    });
    count
}

/// The name of a parameter and the part of the literal that can use it.
struct ParameterScope {
    name: Span,
    /// `None` for the whole literal.
    scope: Option<Span>,
}

impl ParameterScope {
    fn of_variable(parameter: &VariableDeclarationPath<'_>) -> Self {
        let scope = match parameter.parent.parent.parent.reference() {
            VariableDeclarationListParent::Loadable(loadable) => loadable_scope(loadable),
            VariableDeclarationListParent::SelectableDeclaration(_) => None,
        };
        Self {
            name: parameter.inner.name.location,
            scope,
        }
    }

    fn of_type_parameter(parameter: &TypeParameterNameWrapperPath<'_>) -> Self {
        let scope = match parameter.parent.parent.parent.reference() {
            TypeParameterListParent::Loadable(loadable) => loadable_scope(loadable),
            TypeParameterListParent::EntityDeclaration(_)
            | TypeParameterListParent::SelectableDeclaration(_) => None,
        };
        Self {
            name: parameter.parent.inner.item.location,
            scope,
        }
    }

    fn contains(&self, location: Span) -> bool {
        self.scope.is_none_or(|scope| scope.contains(location))
    }

    /// Whether one of the two parameters is declared in the scope of the other.
    fn overlaps(&self, other: &Self) -> bool {
        self.contains(other.name) || other.contains(self.name)
    }
}

/// `None` for the whole literal.
fn loadable_scope(loadable: &LoadableDeclarationPath<'_>) -> Option<Span> {
    match loadable.parent.reference() {
        LoadableDeclarationParent::Literal(_) => None,
        LoadableDeclarationParent::Selection(SelectionItemParent::AliasedSelection(selection)) => {
            selection.inner.item.location.wrap_some()
        }
        LoadableDeclarationParent::Selection(SelectionItemParent::Loadable(outer)) => {
            let selection = outer.inner.selection.as_ref().ok()?;
            selection.location.wrap_some()
        }
    }
}

fn type_parameter_count(parsed: &ParsedIsoLiteral, name: TypeParameterName) -> usize {
    count_paths(
        parsed,
        |node| matches!(node.item, Node::TypeParameterNameWrapper(parameter) if parameter.inner.0 == name),
    )
}

fn check_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    parameter: LiteralSpan,
    name: StringKey,
) -> Option<()> {
    match resolve_offset(parsed, parameter.0)?.reference() {
        Node::TypeParameterNameWrapper(parameter) => {
            let entity = name.to::<EntityName>();
            entity_named(db, client, entity).is_err().to_option()?;
            let parameter = ParameterScope::of_type_parameter(parameter);
            (count_paths(parsed, |node| match node.item.reference() {
                Node::TypeParameterNameWrapper(candidate) => {
                    candidate.inner.0 == name.to::<TypeParameterName>()
                        && parameter
                            .overlaps(ParameterScope::of_type_parameter(candidate).reference())
                }
                Node::EntityNameWrapper(reference) => {
                    matches!(reference.parent, EntityNameWrapperParent::TypeAnnotation(_))
                        && reference.inner.0 == entity
                        && parameter.contains(node.location)
                }
                _ => false,
            }) == 0)
                .to_option()
        }
        Node::VariableNameWrapper(VariableNameWrapperPath {
            parent: VariableNameWrapperParent::Declaration(parameter),
            ..
        }) => {
            let variable = name.to();
            variable_name_error(variable).is_none().to_option()?;
            let parameter = ParameterScope::of_variable(parameter);
            (count_paths(parsed, |node| {
                let Node::VariableNameWrapper(candidate) = node.item.reference() else {
                    return false;
                };
                candidate.inner.0 == variable
                    && match candidate.parent.reference() {
                        VariableNameWrapperParent::Declaration(candidate) => {
                            parameter.overlaps(ParameterScope::of_variable(candidate).reference())
                        }
                        VariableNameWrapperParent::Usage(_) => parameter.contains(node.location),
                    }
            }) == 0)
                .to_option()
        }
        _ => None,
    }
}

fn check_schema_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
    name: StringKey,
) -> Option<()> {
    let mut references = project_references(db, client);
    match target {
        ReferenceTarget::Entity(_) => {
            let entity = name.to::<EntityName>();
            if entity_named(db, client, entity).is_ok()
                || references.any(|(_, other)| other.item == ReferenceTarget::Entity(entity))
            {
                return None;
            }
            source_file_paths(db, client)
                .iter()
                .all(|path| {
                    iso_literals_in_file(db, client, path.dereference())
                        .iter()
                        .flatten()
                        .all(|literal| {
                            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
                            type_parameter_count(parsed, name.to()) == 0
                        })
                })
                .to_option()
        }
        ReferenceTarget::Member(member) => {
            let member = EntityMember {
                entity: member.entity,
                member: match member.member {
                    MemberName::Key(_) => MemberName::Key(name.to()),
                    MemberName::Variant(_) => MemberName::Variant(name.to()),
                },
            };
            (member_definitions(db, client, member).next().is_none()
                && !references.any(|(_, other)| other.item == ReferenceTarget::Member(member)))
            .to_option()
        }
        ReferenceTarget::Selectable(key) => {
            let name = name.to();
            if overlapping_field_definitions(db, client, key, name)
                .next()
                .is_some()
            {
                return None;
            }
            references
                .filter(|(_, reference)| {
                    matches!(reference.item, ReferenceTarget::Selectable(candidate)
                    if candidate.selectable == name && selectable_named(db, client, candidate).is_err())
                })
                .try_for_each(|(path, reference)| {
                    let node = reference_node(db, client, path, reference.location)?;
                    let parent = reference_parent(db, client, node.reference())?;
                    let selected = parent.key(db, client, key.selectable).ok()?;
                    (selected != key).to_option()
                })
        }
    }
}

fn reference_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> Option<Node<'_>> {
    let (literal, cursor) = iso_literal_at_file_offset(db, client, path, FileOffset(span.0.start))?;
    let parsed = parsed_iso_literal_by_id(db, literal)?;
    resolve_offset(parsed, cursor.0)
}

fn selection_slot<'a, 'db>(node: &'a Node<'db>) -> Option<&'a SelectionSlotPath<'db>> {
    let item = match node {
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(field) => field.parent.reference(),
            SelectionNameWrapperParent::AliasedSelection(_) => return None,
        },
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Selection(variant) => variant.parent.reference(),
            VariantNameWrapperParent::Value(_)
            | VariantNameWrapperParent::MatchArm(_)
            | VariantNameWrapperParent::Declaration(_) => return None,
        },
        _ => return None,
    };
    item.enclosing_item().ok()?.parent.reference().wrap_some()
}

fn reference_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &Node<'_>,
) -> Option<SelectionParent> {
    if let Node::SelectionNameWrapper(name) = node
        && let SelectionNameWrapperParent::Selection(selection) = name.parent.reference()
    {
        return item_context(db, client, selection.parent.reference()).ok();
    }
    entity_for_selection_set_path(db, client, selection_slot(node)?.parent.reference()).ok()
}

fn check_response_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    references: &References,
    name: &str,
) -> LSPRuntimeResult<()> {
    references.references.iter().try_for_each(|(path, ranges)| {
        ranges.iter().try_for_each(|range| {
            let (_, node, cursor) =
                resolved_position_at_lsp_position(db, client, path.dereference(), range.start)
                    .ok_or(LSPRuntimeError::ExpectedError)?;
            let Some(slot) = selection_slot(node.reference()) else {
                return ().wrap_ok();
            };
            let response_name = slot.inner.item.item.response_name();
            if !response_name.is_some_and(|name| name.location.contains(cursor.0)) {
                return ().wrap_ok();
            }
            if let Some(error) = TProfile::HostLanguage::selection_name_error(name) {
                return LSPRuntimeError::RequestFailed(error.to_string()).wrap_err();
            }
            let set = slot.parent.inner;
            if items_that_parsed(set.0.reference())
                .filter_map(|selection| selection.item.response_name())
                .any(|selected| selected.item.0.lookup() == name)
            {
                return LSPRuntimeError::RequestFailed(format!(
                    "A selection already returns a field called `{name}`."
                ))
                .wrap_err();
            }
            ().wrap_ok()
        })
    })
}

#[cfg(test)]
mod tests;
