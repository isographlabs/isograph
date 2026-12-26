use std::collections::BTreeMap;
use std::fmt::Display;

use common_lang_types::{
    EntityName, PluginName, RelativePathToSourceFile, SelectableName, TypeParameterName,
    VariableName, VariantName,
};
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DeclarationId, DefinitionLocation, FileOffset, FileSpan, IsoType,
    IsographDb, LiteralId, LiteralSpan, RecordStep, SelectableKey,
    annotation_that_can_name_a_type_parameter, editable_calls, entities_ignoring_case,
    entity_definition_locations, entity_name_error, field_parent, fields_ignoring_case,
    iso_literals_in_file, item_context, item_context_with, member_key,
    overlapping_field_definitions, parsed_iso_literal, provided_texts, root_type,
    selectable_for_selectable_name_path, selectable_named, selection_body_context_with,
    selection_key, source_file_paths, type_parameter_for_path, type_parameter_name_error,
    unreadable_source_files, variable_for_path, variable_name_error, variant_definitions,
    variant_name_error, written_field_name,
};
use isograph_parser::{
    IsographResolutionNode as Node, LoadableDeclarationParent, LoadableDeclarationPath,
    ParsedIsoLiteral, SelectionItemParent, SelectionNameWrapperParent, SelectionSlotPath,
    TypeParameterListParent, TypeParameterNameWrapperPath, VariableDeclarationListParent,
    VariableDeclarationPath, VariableNameWrapperParent, VariantNameWrapperParent, identifier,
    items_that_parsed, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan};

use crate::definition::definition_in_literal;
use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::hover::{iso_literal_at_file_offset, resolved_position_at_lsp_position};
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{document_iso_literal, parsed_iso_literal_by_id};
use crate::reference_index::{
    LiteralReferences, Place, entity_of_value_key, entity_uses, literal_references_by_id,
    member_of_value_key, plugin_references, plugin_that_uses, project_references, selectable_uses,
    type_parameter_uses, variable_uses, variant_uses,
};
use crate::references::{RangesByFile, ranges_by_file};

pub fn prepare_rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Range> {
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)?;
    check_literal(db, literal)?;
    let places = places_of_name(db, literal, node.reference())?.ok()?;
    check_cursor(path, position, places.reference())?;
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
) -> LSPRuntimeResult<RangesByFile> {
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)
        .ok_or(LSPRuntimeError::ExpectedError)?;
    check_literal(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    let places = rename_name(db, literal, node.reference(), new_name)
        .ok_or(LSPRuntimeError::ExpectedError)??;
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
    let span = document_iso_literal(db, literal).as_ref()?.span();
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
            Some(parameter) => type_parameter_places(db, literal, LiteralSpan(parameter.location)),
            None => entity_places(db, client, name.inner.0).clone(),
        },
        Node::TypeParameterNameWrapper(name) => {
            let parameter = LiteralSpan(name.parent.inner.item.location);
            type_parameter_places(db, literal, parameter)
        }
        Node::VariableNameWrapper(name) => {
            let variable = LiteralSpan(variable_for_path(name)?.name.location);
            variable_places(db, literal, variable)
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

/// The places that get `new_name`. `None` when the name at `node` cannot be
/// renamed.
fn rename_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    node: &Node<'_>,
    new_name: &str,
) -> Option<LSPRuntimeResult<RangesByFile>> {
    let client = literal.client;
    let references = || literal_references_by_id(db, literal);
    match node {
        Node::EntityNameWrapper(name) => match type_parameter_for_path(name) {
            Some(parameter) => {
                let parameter = LiteralSpan(parameter.location);
                rename_type_parameter(db, literal, parameter, new_name)
            }
            None => rename_entity(db, client, name.inner.0, new_name),
        },
        Node::TypeParameterNameWrapper(name) => {
            let parameter = LiteralSpan(name.parent.inner.item.location);
            rename_type_parameter(db, literal, parameter, new_name)
        }
        Node::VariableNameWrapper(name) => {
            let variable = LiteralSpan(variable_for_path(name)?.name.location);
            rename_variable(db, literal, variable, new_name)
        }
        Node::SelectableNameWrapper(name) => {
            let field = selectable_for_selectable_name_path(db, client, name).ok()?;
            rename_selectable(db, client, field, new_name)
        }
        Node::ValueKeyNameWrapper(name) => {
            let member = member_of_value_key(db, client, name);
            rename_selectable(db, client, member, new_name)
        }
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                let field = references()?.selected_field(selection.inner)?;
                rename_selectable(db, client, field, new_name)
            }
            SelectionNameWrapperParent::AliasedSelection(_) => return None,
        },
        Node::VariantNameWrapper(name) => {
            let (entity, name) = references()?.variant(name)?;
            rename_variant(db, client, entity, name, new_name)
        }
        _ => return None,
    }
    .wrap_some()
}

fn rename_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let places = entity_places(db, client, name).clone()?;
    check_entity_name(db, client, name, new_identifier(new_name)?.to()).clone()?;
    places.wrap_ok()
}

fn rename_selectable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let places = selectable_places(db, client, field).clone()?;
    check_selectable_name(db, client, field, new_identifier(new_name)?.to()).clone()?;
    places.wrap_ok()
}

fn rename_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let places = variant_places(db, client, entity, name).clone()?;
    check_variant_name(db, client, entity, name, new_identifier(new_name)?.to()).clone()?;
    places.wrap_ok()
}

fn rename_type_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let places = type_parameter_places(db, literal, parameter)?;
    check_type_parameter_name(db, literal, parameter, new_identifier(new_name)?.to())?;
    places.wrap_ok()
}

fn rename_variable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    variable: LiteralSpan,
    new_name: &str,
) -> LSPRuntimeResult<RangesByFile> {
    let places = variable_places(db, literal, variable)?;
    check_variable_name(db, literal, variable, new_identifier(new_name)?.to())?;
    places.wrap_ok()
}

fn new_identifier(new_name: &str) -> LSPRuntimeResult<StringKey> {
    identifier(new_name).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!("`{new_name}` is not an Isograph identifier."))
    })
}

#[memo]
fn entity_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = unique(entity_definition_locations(db, client, name)).flatten();
    check_sources_readable(db, client)?;
    let places = editable_places(db, client, definition, entity_uses(db, client, name))?;
    check_plugins(db, client, name, name, |references| {
        references.entities.reference()
    })?;
    places.wrap_ok()
}

#[memo]
fn selectable_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = unique_field_definition(db, client, field).dereference();
    let definition = editable_definition(db, client, definition)?;
    check_sources_readable(db, client)?;
    let parent = field_parent(db, client, field)
        .as_ref()
        .map_err(|_| LSPRuntimeError::ExpectedError)?;
    check_parent_type(db, client, parent)?;
    check_plugins(db, client, field.selectable, field, |references| {
        references.selectables.reference()
    })?;
    let uses = selectable_uses(db, client, field);
    check_selections(db, client, uses)?;
    uses_and_definition(db, client, uses, definition)
}

#[memo]
fn variant_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> LSPRuntimeResult<RangesByFile> {
    unique(entity_definition_locations(db, client, entity))
        .ok_or(LSPRuntimeError::ExpectedError)?;
    let definition = unique(variant_definitions(db, client, entity, name)).flatten();
    let definition = editable_definition(db, client, definition)?;
    check_sources_readable(db, client)?;
    check_plugins(db, client, name, (entity, name), |references| {
        references.variants.reference()
    })?;
    let uses = variant_uses(db, client, entity, name);
    check_selections(db, client, uses)?;
    uses_and_definition(db, client, uses, definition)
}

fn type_parameter_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
) -> LSPRuntimeResult<RangesByFile> {
    let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    check_one_parameter(type_parameter_scopes(parsed).as_slice(), parameter)?;
    let definition = definition_in_literal(db, literal, parameter);
    let uses = type_parameter_uses(db, literal, parameter).ok_or(LSPRuntimeError::ExpectedError)?;
    let definition = definition.map(|location| (literal.to(), location));
    editable_places(db, literal.client, definition, uses.as_slice())
}

fn variable_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    variable: LiteralSpan,
) -> LSPRuntimeResult<RangesByFile> {
    let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    check_one_parameter(variable_scopes(parsed).as_slice(), variable)?;
    let definition = definition_in_literal(db, literal, variable);
    let uses = variable_uses(db, literal, variable).ok_or(LSPRuntimeError::ExpectedError)?;
    let definition = definition.map(|location| (literal.to(), location));
    editable_places(db, literal.client, definition, uses.as_slice())
}

fn editable_places<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: Option<(DeclarationId, DefinitionLocation)>,
    uses: &[Place],
) -> LSPRuntimeResult<RangesByFile> {
    let definition = editable_definition(db, client, definition)?;
    uses.iter().try_for_each(|(path, span)| {
        check_edit(db, client, path.dereference(), span.dereference())
    })?;
    uses_and_definition(db, client, uses, definition)
}

fn editable_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: Option<(DeclarationId, DefinitionLocation)>,
) -> LSPRuntimeResult<DefinitionLocation> {
    let Some((DeclarationId::Literal(_), definition)) = definition else {
        return LSPRuntimeError::ExpectedError.wrap_err();
    };
    editable(db, client, definition.path, definition.span)
        .map(|()| definition)
        .ok_or(LSPRuntimeError::ExpectedError)
}

fn uses_and_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    uses: &[Place],
    definition: DefinitionLocation,
) -> LSPRuntimeResult<RangesByFile> {
    let definition = (definition.path, definition.span);
    let places = uses.iter().chain(std::iter::once(definition.reference()));
    ranges_by_file(db, client, places).ok_or(LSPRuntimeError::ExpectedError)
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

/// Returns an error when a plugin refers to `target`, whose name is `name`,
/// because an edit of the project does not change the plugin.
fn check_plugins<TProfile: CompilationProfile, T: PartialEq>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: impl Display,
    target: T,
    list: impl Fn(&LiteralReferences) -> &BTreeMap<LiteralSpan, T>,
) -> LSPRuntimeResult<()> {
    match plugin_that_uses(db, client, target, list) {
        Some(plugin) => LSPRuntimeError::RequestFailed(format!(
            "Cannot rename `{name}`, because the plugin `{}` uses it.",
            plugin.0
        ))
        .wrap_err(),
        None => ().wrap_ok(),
    }
}

/// A rename does not edit a file of a plugin, so nothing is checked there.
fn check_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    (id, location): (DeclarationId, DefinitionLocation),
) -> LSPRuntimeResult<()> {
    match id {
        DeclarationId::Provided(_) => ().wrap_ok(),
        DeclarationId::Literal(_) => check_edit(db, client, location.path, location.span),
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

#[memo]
fn check_entity_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    new_name: EntityName,
) -> LSPRuntimeResult<()> {
    valid_name(entity_name_error(new_name))?;
    free_name(new_name, entity_definition_locations(db, client, new_name))?;
    free_name(
        new_name,
        entities_ignoring_case(db, client, new_name)
            .filter(|(other, _)| other.dereference() != name),
    )?;
    no_undefined_use(new_name, new_name, entity_uses(db, client, new_name))?;
    let plugin = plugin_that_uses(db, client, new_name, |references| {
        references.entities.reference()
    });
    no_undefined_use_in_plugin(new_name, new_name, plugin)?;
    let parameter = new_name.unchecked_conversion::<TypeParameterName>();
    free_name(
        new_name,
        type_parameters_in_project(db, client).filter(|other| other.dereference() == parameter),
    )
}

#[memo]
fn check_selectable_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    new_name: SelectableName,
) -> LSPRuntimeResult<()> {
    free_name(
        new_name,
        overlapping_field_definitions(db, client, field, new_name),
    )?;
    free_name(
        new_name,
        fields_ignoring_case(db, client, field.entity(), new_name)
            .filter(|(other, _)| other.dereference() != field && other.selectable != new_name),
    )?;
    check_undefined_selections(db, client, field, new_name)?;
    check_response_names(
        db,
        client,
        selectable_uses(db, client, field),
        new_name.lookup(),
    )
}

#[memo]
fn check_variant_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
    new_name: VariantName,
) -> LSPRuntimeResult<()> {
    valid_name(variant_name_error(new_name))?;
    free_name(new_name, variant_definitions(db, client, entity, new_name))?;
    no_undefined_use(
        new_name,
        format_args!("{entity}.{new_name}"),
        variant_uses(db, client, entity, new_name),
    )?;
    let plugin = plugin_that_uses(db, client, (entity, new_name), |references| {
        references.variants.reference()
    });
    no_undefined_use_in_plugin(new_name, format_args!("{entity}.{new_name}"), plugin)?;
    check_response_names(
        db,
        client,
        variant_uses(db, client, entity, name),
        new_name.lookup(),
    )
}

fn check_type_parameter_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
    new_name: TypeParameterName,
) -> LSPRuntimeResult<()> {
    valid_name(type_parameter_name_error(new_name))?;
    let entity = new_name.unchecked_conversion::<EntityName>();
    free_name(
        new_name,
        entity_definition_locations(db, literal.client, entity),
    )?;
    let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    let scopes = type_parameter_scopes(parsed);
    let scope = scope_of(scopes.as_slice(), parameter)?;
    free_name(
        new_name,
        parameters_in_scope(scopes.as_slice(), scope, new_name),
    )?;
    check_no_node(parsed, literal.path, new_name, |node| {
        matches!(node.item, Node::EntityNameWrapper(name)
            if annotation_that_can_name_a_type_parameter(name.reference()).is_some()
                && name.inner.0 == entity
                && scope.contains(node.location))
    })
}

fn check_variable_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    variable: LiteralSpan,
    new_name: VariableName,
) -> LSPRuntimeResult<()> {
    if variable_name_error(new_name).is_some() {
        return name_conflict(new_name).wrap_err();
    }
    let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    let scopes = variable_scopes(parsed);
    let scope = scope_of(scopes.as_slice(), variable)?;
    free_name(
        new_name,
        parameters_in_scope(scopes.as_slice(), scope, new_name),
    )?;
    check_no_node(parsed, literal.path, new_name, |node| {
        matches!(node.item, Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_))
                && name.inner.0 == new_name
                && scope.contains(node.location))
    })
}

/// `error` is the error that a definition with the new name would have.
fn valid_name(error: Option<String>) -> LSPRuntimeResult<()> {
    match error {
        Some(error) => LSPRuntimeError::RequestFailed(error).wrap_err(),
        None => ().wrap_ok(),
    }
}

/// `others` are the other names that `new_name` must differ from.
fn free_name(new_name: impl Display, mut others: impl Iterator) -> LSPRuntimeResult<()> {
    match others.next() {
        Some(_) => name_conflict(new_name).wrap_err(),
        None => ().wrap_ok(),
    }
}

fn name_conflict(new_name: impl Display) -> LSPRuntimeError {
    LSPRuntimeError::RequestFailed(format!(
        "Renaming to `{new_name}` would conflict with another name in this scope."
    ))
}

/// `uses` are the uses of `undefined`, which has no definition.
fn no_undefined_use(
    new_name: impl Display,
    undefined: impl Display,
    uses: &[Place],
) -> LSPRuntimeResult<()> {
    match uses.first() {
        Some((path, _)) => {
            undefined_use(new_name, undefined, written_path(path.dereference())).wrap_err()
        }
        None => ().wrap_ok(),
    }
}

/// `plugin` is the plugin that uses `undefined`, which has no definition.
fn no_undefined_use_in_plugin(
    new_name: impl Display,
    undefined: impl Display,
    plugin: Option<PluginName>,
) -> LSPRuntimeResult<()> {
    match plugin {
        Some(plugin) => undefined_use(new_name, undefined, written_plugin(plugin)).wrap_err(),
        None => ().wrap_ok(),
    }
}

fn written_path(path: RelativePathToSourceFile) -> String {
    format!("`{}`", path.lookup())
}

fn written_plugin(plugin: PluginName) -> String {
    format!("The plugin `{}`", plugin.0)
}

/// `undefined` is the name that `user` uses. For a member of a type it includes
/// the type, because another type can define the same name.
fn undefined_use(new_name: impl Display, undefined: impl Display, user: String) -> LSPRuntimeError {
    LSPRuntimeError::RequestFailed(format!(
        "Cannot rename to `{new_name}`. {user} uses `{undefined}`, which has no definition, and \
         that use could then refer to the renamed definition."
    ))
}

fn check_no_node(
    parsed: &ParsedIsoLiteral,
    path: RelativePathToSourceFile,
    new_name: impl Display,
    conflicts: impl Fn(WithSpan<Node<'_>>) -> bool,
) -> LSPRuntimeResult<()> {
    let mut checked = ().wrap_ok();
    parsed.for_each_path(|node| {
        if checked.is_ok() && conflicts(node) {
            checked = undefined_use(
                new_name.reference(),
                new_name.reference(),
                written_path(path),
            )
            .wrap_err();
        }
    });
    checked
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

fn type_parameter_scopes(parsed: &ParsedIsoLiteral) -> Vec<(TypeParameterName, ParameterScope)> {
    let mut scopes = Vec::new();
    parsed.for_each_path(|path| {
        if let Node::TypeParameterNameWrapper(name) = path.item {
            let scope = ParameterScope::of_type_parameter(name.reference());
            scopes.push((name.inner.0, scope));
        }
    });
    scopes
}

fn variable_scopes(parsed: &ParsedIsoLiteral) -> Vec<(VariableName, ParameterScope)> {
    let mut scopes = Vec::new();
    parsed.for_each_path(|path| {
        if let Node::VariableNameWrapper(name) = path.item
            && let VariableNameWrapperParent::Declaration(parameter) = name.parent.reference()
        {
            scopes.push((name.inner.0, ParameterScope::of_variable(parameter)));
        }
    });
    scopes
}

/// The scope of the parameter that the literal defines at `parameter`.
fn scope_of<T>(
    scopes: &[(T, ParameterScope)],
    parameter: LiteralSpan,
) -> LSPRuntimeResult<&ParameterScope> {
    scopes
        .iter()
        .map(|(_, scope)| scope)
        .find(|scope| scope.name == parameter.0)
        .ok_or(LSPRuntimeError::ExpectedError)
}

/// The parameters called `name` that are visible in a part of `scope`.
fn parameters_in_scope<'a, T: PartialEq>(
    scopes: &'a [(T, ParameterScope)],
    scope: &'a ParameterScope,
    name: T,
) -> impl Iterator<Item = &'a ParameterScope> {
    scopes
        .iter()
        .filter(move |(other, _)| name == *other)
        .map(|(_, other)| other)
        .filter(|other| scope.overlaps(other))
}

/// Checks that no other parameter in the scope of `parameter` has its name.
fn check_one_parameter<T: PartialEq + Copy>(
    scopes: &[(T, ParameterScope)],
    parameter: LiteralSpan,
) -> LSPRuntimeResult<()> {
    let (name, scope) = scopes
        .iter()
        .find(|(_, scope)| scope.name == parameter.0)
        .ok_or(LSPRuntimeError::ExpectedError)?;
    unique(parameters_in_scope(scopes, scope, name.dereference()))
        .map(|_| ())
        .ok_or(LSPRuntimeError::ExpectedError)
}

fn type_parameters_in_project<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = TypeParameterName> {
    source_file_paths(db, client)
        .iter()
        .flat_map(move |path| iso_literals_in_file(db, client, path.dereference()))
        .flatten()
        .map(|literal| literal.iso_literal_text.as_str())
        .chain(provided_texts(db, client).map(|(_, text)| text))
        .flat_map(move |text| type_parameter_scopes(parsed_iso_literal(db, text.to_owned())))
        .map(|(name, _)| name)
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
        check_definition(db, client, definition)?;
    }
    ().wrap_ok()
}

fn check_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    uses: &[Place],
) -> LSPRuntimeResult<()> {
    uses.iter().try_for_each(|(path, span)| {
        check_edit(db, client, path.dereference(), span.dereference())?;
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
            check_definition(db, client, definition)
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
    let definition = unique(variant_definitions(db, client, entity, name)).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!(
            "Cannot rename through `{entity}.{name}` without a unique variant definition."
        ))
    })?;
    if let Some(definition) = definition {
        check_definition(db, client, definition)?;
    }

    ().wrap_ok()
}

#[memo]
fn unique_field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<(DeclarationId, DefinitionLocation)> {
    unique(overlapping_field_definitions(
        db,
        client,
        key,
        key.selectable,
    ))
}

/// Returns an error when a selection or a value uses `new_name` without a
/// definition and would refer to `field` after the rename.
fn check_undefined_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    new_name: SelectableName,
) -> LSPRuntimeResult<()> {
    let in_project = project_references(db, client).find_map(|(path, start, references)| {
        let node_at = |name: LiteralSpan| reference_node(db, client, path, name.in_file(start));
        let undefined = undefined_selection(db, client, field, new_name, references, node_at)?;
        (undefined, written_path(path)).wrap_some()
    });
    let undefined = in_project.or_else(|| {
        plugin_references(db, client).find_map(|(plugin, text, references)| {
            let parsed = parsed_iso_literal(db, text.to_owned());
            let node_at = |name: LiteralSpan| resolve_offset(parsed, name.0);
            let undefined = undefined_selection(db, client, field, new_name, references, node_at)?;
            (undefined, written_plugin(plugin)).wrap_some()
        })
    });
    match undefined {
        Some((undefined, user)) => {
            undefined_use(new_name, written_field_name(db, client, undefined), user).wrap_err()
        }
        None => ().wrap_ok(),
    }
}

/// The field `new_name` that a selection or a value of a literal uses without a
/// definition, if that name would refer to `field` after the rename. `node_at`
/// returns the node of a name in the literal.
fn undefined_selection<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    new_name: SelectableName,
    references: &LiteralReferences,
    node_at: impl Fn(LiteralSpan) -> Option<Node<'a>>,
) -> Option<SelectableKey> {
    let mut names = references.selectables.iter();
    let (_, undefined) = names.find(|&(location, candidate)| {
        candidate.selectable == new_name
            && selectable_named(db, client, candidate.dereference()).is_err()
            && node_at(location.dereference())
                .and_then(|node| selected_key(db, client, node.reference(), field.selectable))
                == field.wrap_some()
    })?;
    undefined.dereference().wrap_some()
}

/// The field that the name at `node`, of a selection or of the key of a value,
/// would refer to if it were `name`.
fn selected_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &Node<'_>,
    name: SelectableName,
) -> Option<SelectableKey> {
    match node {
        Node::ValueKeyNameWrapper(key) => {
            member_key(db, client, entity_of_value_key(key), name).wrap_some()
        }
        node => {
            let record = item_context(db, client, selection_item(node)?).ok()?;
            selection_key(db, client, record.reference(), name).ok()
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
    uses: &[Place],
    name: &str,
) -> LSPRuntimeResult<()> {
    uses.iter().try_for_each(|(path, span)| {
        let (literal, cursor) =
            iso_literal_at_file_offset(db, client, path.dereference(), FileOffset(span.0.start))
                .ok_or(LSPRuntimeError::ExpectedError)?;
        let node = parsed_iso_literal_by_id(db, literal)
            .and_then(|parsed| resolve_offset(parsed, cursor.0))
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
}

#[cfg(test)]
mod tests;
