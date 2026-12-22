use std::collections::BTreeMap;
use std::path::Path;

use common_lang_types::{EntityName, RelativePathToSourceFile};
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, DocumentLanguage, EntityMember, FileOffset,
    FileSpan, HostLanguage, IsoSourceKind, IsoType, IsographDb, LiteralSpan, MemberName,
    SelectableKey, SelectionParent, SelectionTarget, WithFileSpan, document_language,
    entity_definitions, entity_name_error, extract_iso_literals, field_parent, file_contents,
    member_definitions, overlapping_field_definitions, parsed_iso_literals_in_file,
    selectable_named, selection_context, source_file_paths, variable_name_error,
    variant_name_error,
};
use isograph_parser::{
    DeclarationOrReference, EntityNameWrapperParent, IsographResolutionNode as Node,
    IsographSemanticToken as Token, ParsedIsoLiteral, SelectableNameWrapperParent,
    SelectionNameWrapperParent, SelectionSlotPath, ValueKeyNameWrapperParent,
    VariantNameWrapperParent, identifier, items_that_parsed, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::entity_or_selectable::{NavigationTarget, entity_or_selectable_of_node};
use crate::hover::{iso_literal_at_file_offset, resolved_position_at_lsp_position};
use crate::line_index::iso_literal_line_index;
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{LiteralId, document_iso_literal, parsed_iso_literal_by_id};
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

#[memo]
fn editable_calls<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileSpan>> {
    if matches!(
        document_language(db, client, path),
        DocumentLanguage::Markdown
    ) {
        return Vec::new().wrap_some();
    }
    let file = Path::new(path.lookup());
    match IsoSourceKind::of_path(file) {
        IsoSourceKind::Standalone => extract_iso_literals(db, client, path)
            .as_ref()?
            .iter()
            .map(|literal| literal.span())
            .collect::<Vec<_>>()
            .wrap_some(),
        IsoSourceKind::Embedded => TProfile::HostLanguage::extract_iso_literals_for_formatting(
            file,
            file_contents(db, client, path).as_deref()?,
        )
        .ok(),
    }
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
    let entity = unique(entity_definitions(db, client, name)).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename through `{name}` without a unique type definition."
        ))
    })?;
    if let Some(definition) = entity.definition {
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
    let check_parent = |parent: &SelectionParent| match parent {
        SelectionParent::Typed(record) => check_parent_type(db, client, record),
        SelectionParent::Written(name) | SelectionParent::Incomplete(name) => {
            check_parent_entity(db, client, name.dereference()).clone()
        }
    };
    let node = reference_node(db, client, path, span).ok_or(LSPRuntimeError::ExpectedError)?;
    if let Node::VariantNameWrapper(name) = node.reference()
        && matches!(name.parent, VariantNameWrapperParent::Value(_))
    {
        return ().wrap_ok();
    }
    let check_ancestor = |parent: &SelectionParent, target| {
        check_parent(parent)?;
        match target {
            SelectionTarget::Field(key) => {
                let definition = unique_field_definition(db, client, key).ok_or_else(|| {
                    LSPRuntimeError::RequestFailed(format!(
                        "Cannot rename through `{key}` without a unique field definition."
                    ))
                })?;
                check_edit(db, client, definition.path, definition.span)
            }
            SelectionTarget::Variant(name) => {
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
        }
    };
    let mut failure = None;
    let parent = reference_parent(db, client, node.reference(), &mut |parent, key| {
        if let Err(error) = check_ancestor(parent, key) {
            failure.get_or_insert(error);
        }
    });
    if let Some(error) = failure {
        return error.wrap_err();
    }
    check_parent(parent.as_ref().ok_or(LSPRuntimeError::ExpectedError)?)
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
    let (literal, node, cursor) = resolved_position_at_lsp_position(db, client, path, position)?;
    let document = document_iso_literal(db, literal).as_ref()?;
    editable(db, client, path, document.span())?;
    if let Node::SelectionNameWrapper(name) = node.reference() {
        let SelectionNameWrapperParent::Selection(selection) = name.parent.reference() else {
            return None;
        };
        selection
            .inner
            .name
            .location
            .contains(cursor.0)
            .to_option()?;
    }
    match entity_or_selectable_of_node(db, client, node.reference())? {
        NavigationTarget::Parameter(parameter) => {
            let parsed = parsed_iso_literal_by_id(db, literal)?;
            let declaration = resolve_offset(parsed, parameter.0)?;
            let (role, name) = match declaration {
                Node::TypeParameterNameWrapper(path) => (
                    Token::TypeParameter,
                    path.inner.0.unchecked_conversion::<StringKey>(),
                ),
                Node::VariableNameWrapper(path) => (
                    Token::Variable(DeclarationOrReference::Declaration),
                    path.inner.0.unchecked_conversion::<StringKey>(),
                ),
                _ => return None,
            };
            unique(names(parsed, role).filter(|candidate| candidate.dereference() == name))?;
            RenameTarget::Parameter((literal, parameter))
        }
        NavigationTarget::Schema(target) => {
            let definition = match target {
                ReferenceTarget::Entity(name) => {
                    unique(entity_definitions(db, client, name))?.definition?
                }
                ReferenceTarget::Member(member) => {
                    unique(entity_definitions(db, client, member.entity))?.definition?;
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

fn schema_declaration_name(node: &Node<'_>) -> Option<span::Span> {
    match node {
        Node::EntityNameWrapper(name) => match name.parent.reference() {
            EntityNameWrapperParent::EntityDeclaration(entity) => {
                entity.inner.name.location.wrap_some()
            }
            EntityNameWrapperParent::TypeAnnotation(_) => None,
        },
        Node::SelectableNameWrapper(name) => match name.parent.reference() {
            SelectableNameWrapperParent::SelectableDeclaration(field) => {
                field.inner.name.location.wrap_some()
            }
            SelectableNameWrapperParent::EntrypointDeclaration(_) => None,
        },
        Node::ValueKeyNameWrapper(name) => match name.parent.reference() {
            ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                key.inner.key.location.wrap_some()
            }
            ValueKeyNameWrapperParent::ObjectEntry(_) => None,
        },
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Declaration(variant) => {
                variant.inner.name.location.wrap_some()
            }
            VariantNameWrapperParent::Value(_) | VariantNameWrapperParent::Selection(_) => None,
        },
        _ => None,
    }
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().to_option().map(|()| first)
}

fn names(parsed: &ParsedIsoLiteral, role: Token) -> impl Iterator<Item = StringKey> {
    parsed
        .tokens
        .iter()
        .filter(move |token| token.item == role)
        .filter_map(|token| match resolve_offset(parsed, token.location?)? {
            Node::TypeParameterNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            Node::VariableNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            Node::EntityNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            _ => None,
        })
}

fn check_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    parameter: LiteralSpan,
    name: StringKey,
) -> Option<()> {
    let used = |role| names(parsed, role).any(|candidate| candidate == name);
    match resolve_offset(parsed, parameter.0)? {
        Node::TypeParameterNameWrapper(_) => {
            (entity_definitions(db, client, name.to()).next().is_none()
                && !used(Token::TypeParameter)
                && !used(Token::Type(DeclarationOrReference::Reference)))
            .to_option()
        }
        Node::VariableNameWrapper(_) => (variable_name_error(name.to()).is_none()
            && !used(Token::Variable(DeclarationOrReference::Declaration))
            && !used(Token::Variable(DeclarationOrReference::Reference)))
        .to_option(),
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
            if entity_definitions(db, client, entity).next().is_some()
                || references.any(|(_, other)| other.item == ReferenceTarget::Entity(entity))
            {
                return None;
            }
            source_file_paths(db, client)
                .iter()
                .all(|path| {
                    parsed_iso_literals_in_file(db, client, path.dereference())
                        .iter()
                        .flatten()
                        .all(|(_, parsed)| {
                            !names(parsed, Token::TypeParameter).any(|parameter| parameter == name)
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
                    let parent = reference_parent(db, client, node.reference(), &mut |_, _| {})?;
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
    match node {
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(field) => field.parent.reference().wrap_some(),
            SelectionNameWrapperParent::VariantSelection(_) => None,
        },
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Selection(variant) => variant.parent.reference().wrap_some(),
            VariantNameWrapperParent::Value(_) | VariantNameWrapperParent::Declaration(_) => None,
        },
        _ => None,
    }
}

fn reference_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &Node<'_>,
    visit: &mut impl FnMut(&SelectionParent, SelectionTarget),
) -> Option<SelectionParent> {
    if let Node::SelectableNameWrapper(field) = node
        && let SelectableNameWrapperParent::EntrypointDeclaration(entry) = field.parent.reference()
    {
        return SelectionParent::of_entrypoint(db, client, entry.inner).wrap_some();
    }
    selection_context(db, client, selection_slot(node)?.parent.reference(), visit)
        .ok()
        .map(|(_, parent)| parent)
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
            if !response_name.location.contains(cursor.0) {
                return ().wrap_ok();
            }
            if let Some(error) = TProfile::HostLanguage::selection_name_error(name) {
                return LSPRuntimeError::RequestFailed(error.to_string()).wrap_err();
            }
            let set = slot.parent.inner;
            if items_that_parsed(set.0.reference())
                .any(|s| s.item.response_name().item.0.lookup() == name)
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
