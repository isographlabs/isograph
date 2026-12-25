use std::collections::BTreeMap;

use common_lang_types::{EntityName, RelativePathToSourceFile, TypeParameterName, VariantName};
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, EntityMember, FileOffset, FileSpan, IsoType,
    IsographDb, LiteralId, LiteralSpan, MemberName, RecordStep, SelectableKey, SelectionParent,
    editable_calls, entity_definition_locations, entity_name_error, entity_named, field_parent,
    iso_literals_in_file, item_context, item_context_with, member_definitions,
    overlapping_field_definitions, parsed_iso_literal, selectable_named,
    selection_body_context_with, source_file_paths, type_parameter_name_error,
    unreadable_source_files, variable_name_error, variant_name_error, written_field_name,
};
use isograph_parser::{
    EntityNameWrapperParent, IsographResolutionNode as Node, LoadableDeclarationParent,
    LoadableDeclarationPath, ParsedIsoLiteral, SelectionItemParent, SelectionNameWrapperParent,
    SelectionSlotPath, TypeParameterListParent, TypeParameterNameWrapperPath,
    VariableDeclarationListParent, VariableDeclarationPath, VariableNameWrapperParent,
    VariableNameWrapperPath, VariantNameWrapperParent, identifier, items_that_parsed,
    resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan};

use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::entity_or_selectable::{
    NavigationTarget, ReferenceTarget, entity_or_selectable_of_node, schema_declaration_name,
};
use crate::hover::{iso_literal_at_file_offset, resolved_position_at_lsp_position};
use crate::line_index::iso_literal_line_index;
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::project_references;
use crate::reference_index::{Place, entity_uses, selectable_uses, value_key_uses, variant_uses};
use crate::references::{
    References, entity_references, selectable_references, type_parameter_references,
    value_key_references, variable_references, variant_references,
};

enum RenameTarget {
    Schema(ReferenceTarget),
    TypeParameter((LiteralId, LiteralSpan)),
    Variable((LiteralId, LiteralSpan)),
}

pub fn prepare_rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Range> {
    if let RenameTarget::Schema(target) = rename_target(db, client, path, position)?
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
    if let RenameTarget::Schema(target) = target {
        check_sources(db, client, target).clone()?;
    }
    let name = identifier(new_name).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!("`{new_name}` is not an Isograph identifier."))
    })?;
    let conflict = || {
        LSPRuntimeError::RequestFailed(format!(
            "Renaming to `{new_name}` would conflict with another name in this scope."
        ))
    };
    let check_parameter = |literal, parameter| {
        let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
        check_parameter(db, client, parsed, parameter, name).ok_or_else(conflict)
    };
    let mut references = match target {
        RenameTarget::TypeParameter((literal, parameter)) => {
            if let Some(error) = type_parameter_name_error(name.to()) {
                return LSPRuntimeError::RequestFailed(error).wrap_err();
            }
            check_parameter(literal, parameter)?;
            type_parameter_references(db, literal, parameter)
                .ok_or(LSPRuntimeError::ExpectedError)?
        }
        RenameTarget::Variable((literal, variable)) => {
            check_parameter(literal, variable)?;
            variable_references(db, literal, variable).ok_or(LSPRuntimeError::ExpectedError)?
        }
        RenameTarget::Schema(target) => {
            let name_error = match target {
                ReferenceTarget::Entity(_) => entity_name_error(name.to()),
                ReferenceTarget::Member(member) => match member.member {
                    MemberName::Variant(_) => variant_name_error(name.to()),
                    MemberName::Key(_) => None,
                },
                ReferenceTarget::Selectable(_) => None,
            };
            if let Some(error) = name_error {
                return LSPRuntimeError::RequestFailed(error).wrap_err();
            }
            check_schema_name(db, client, target, name).ok_or_else(conflict)?;
            let references =
                references_to(db, client, target).ok_or(LSPRuntimeError::ExpectedError)?;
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

fn references_to<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
) -> Option<References> {
    match target {
        ReferenceTarget::Entity(name) => entity_references(db, client, name),
        ReferenceTarget::Selectable(field) => selectable_references(db, client, field),
        ReferenceTarget::Member(EntityMember { entity, member }) => match member {
            MemberName::Key(name) => value_key_references(db, client, entity, name),
            MemberName::Variant(name) => variant_references(db, client, entity, name),
        },
    }
}

fn uses_of<TProfile: CompilationProfile>(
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

#[memo]
fn check_sources<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: ReferenceTarget,
) -> LSPRuntimeResult<()> {
    if let Some(path) = unreadable_source_files(db, client).first() {
        return LSPRuntimeError::RequestFailed(format!(
            "Cannot rename while `{}` cannot be read, because it may use the name.",
            path.lookup()
        ))
        .wrap_err();
    }
    if let ReferenceTarget::Selectable(key) = target {
        let parent = field_parent(db, client, key)
            .as_ref()
            .map_err(|_| LSPRuntimeError::ExpectedError)?;
        check_parent_type(db, client, parent)?;
    }
    uses_of(db, client, target)
        .iter()
        .try_for_each(|(path, span)| {
            let (path, span) = (path.dereference(), span.dereference());
            check_edit(db, client, path, span)?;
            if let ReferenceTarget::Selectable(_)
            | ReferenceTarget::Member(EntityMember {
                member: MemberName::Variant(_),
                ..
            }) = target
            {
                check_selection(db, client, path, span)?;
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
    let arm = match node.reference() {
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
                return check_parent(db, client, SelectionParent::root().reference());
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
        RecordStep::Record(record) => check_parent(db, client, record),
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

fn check_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionParent,
) -> LSPRuntimeResult<()> {
    match parent {
        SelectionParent::Typed(record) => check_parent_type(db, client, record),
        SelectionParent::Written(name) => {
            check_parent_entity(db, client, name.dereference()).clone()
        }
    }
}

fn check_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> LSPRuntimeResult<()> {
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
            let (count, target) = match declaration.reference() {
                Node::TypeParameterNameWrapper(path) => {
                    let parameter = ParameterScope::of_type_parameter(path);
                    let count = count_paths(parsed, |node| {
                        matches!(node.item.reference(), Node::TypeParameterNameWrapper(candidate)
                            if candidate.inner == path.inner
                                && parameter.overlaps(ParameterScope::of_type_parameter(candidate).reference()))
                    });
                    let name = LiteralSpan(parameter.name);
                    (count, RenameTarget::TypeParameter((literal, name)))
                }
                Node::VariableNameWrapper(VariableNameWrapperPath {
                    parent: VariableNameWrapperParent::Declaration(parameter),
                    inner: name,
                }) => {
                    let parameter = ParameterScope::of_variable(parameter);
                    let count = count_paths(parsed, |node| {
                        matches!(node.item.reference(), Node::VariableNameWrapper(VariableNameWrapperPath {
                            parent: VariableNameWrapperParent::Declaration(candidate),
                            inner,
                        }) if inner == name
                            && parameter.overlaps(ParameterScope::of_variable(candidate).reference()))
                    });
                    let name = LiteralSpan(parameter.name);
                    (count, RenameTarget::Variable((literal, name)))
                }
                _ => return None,
            };
            (count == 1).to_option()?;
            target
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
            RenameTarget::Schema(target)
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
    match target {
        ReferenceTarget::Entity(_) => {
            let entity = name.to::<EntityName>();
            if entity_named(db, client, entity).is_ok()
                || !uses_of(db, client, ReferenceTarget::Entity(entity)).is_empty()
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
                && uses_of(db, client, ReferenceTarget::Member(member)).is_empty())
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
            project_references(db, client)
                .flat_map(|(path, start, references)| {
                    references.selectables.iter().map(move |(location, field)| {
                        (path, location.in_file(start), field.dereference())
                    })
                })
                .filter(|(_, _, candidate)| {
                    candidate.selectable == name
                        && selectable_named(db, client, candidate.dereference()).is_err()
                })
                .try_for_each(|(path, span, _)| {
                    let node = reference_node(db, client, path, span)?;
                    let parent =
                        item_context(db, client, selection_item(node.reference())?).ok()?;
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

fn selection_slot<'a, 'db>(node: &'a Node<'db>) -> Option<&'a SelectionSlotPath<'db>> {
    selection_item(node)?
        .enclosing_item()
        .ok()?
        .parent
        .reference()
        .wrap_some()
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
