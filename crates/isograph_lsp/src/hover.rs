use std::collections::BTreeSet;

use common_lang_types::{
    DescriptionValue, EntityName, LayerName, RelativePathToSourceFile, SelectableName,
    TypeParameterName, ValueKeyName, VariantName,
};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, BOOLEAN, ClientId, CompilationProfile, Directive, DocumentLanguage,
    EntityKeyword, FieldType, FileOffset, FileSpan, HostLanguage, IsographDb, KeySignature,
    LiteralId, LiteralSpan, NUMBER, ParameterSignature, ParameterSource, ParentKeyKind, STRING,
    TypesWithoutAndWith, WrittenFieldName, alias_at_unwrap, anonymous_field, document_language,
    entity_description, entity_for_match_arms_path, entity_for_selection_set_path, entity_keyword,
    field_description, field_header, field_of_target_type, field_parameter_signature,
    field_parameter_signatures, field_parent, field_type, field_type_parameters, globals_of_steps,
    introducing_unwrap, item_context, key_signature, key_signature_of_declaration,
    keyword_of_declaration, layer_at_entry, literal_context, loadable_has_errors,
    loadable_literals, loadable_text, parameter_for_argument, parameter_signature,
    parameter_signatures, parent_type_parameters, reachable_globals, selectable_kind,
    selection_hover, source_file_paths, target_detail_of_declaration, type_of_variant_value,
    types_without_and_with_entry, types_without_and_with_unwrap, variable_for_path,
    variant_signature, variant_signature_of_declaration, written_description, written_field_name,
    written_name,
};
use isograph_config::ISOGRAPH_FOLDER;
use isograph_parser::{
    DeclarationKeyword, EntityNameWrapperParent, EntityNameWrapperPath, IntroducedNamesPath,
    IsographResolutionNode, LayerEntry, LayerNameWrapperParent, LoadableDeclaration,
    LoadableDeclarationParent, NonConstantValueParent, ParsedIsoLiteral, SelectableNameWrapperPath,
    SelectionItem, SelectionItemParent, SelectionNameWrapperParent, SelectionPath,
    TypeAnnotationParent, UnwrapForm, UnwrapPath, ValueKeyNameWrapperParent,
    VariableNameWrapperParent, VariantNameWrapperParent, canonical_header,
    canonical_type_parameters, every_item, items_that_parsed, resolve_offset, selected_field_path,
};
use prelude::Postfix;

use crate::line_index::{byte_offset_at_lsp_position, iso_literal_line_index};
use crate::markdown::{document_iso_literal, document_iso_literals, parsed_iso_literal_by_id};

/// The range of the hover is the char under `position`. `artifact_uri` returns
/// `None` when the project has no folder for generated files.
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<lsp_types::Hover> {
    let (literal_id, node, cursor) = resolved_position_at_lsp_position(db, client, path, position)?;
    let value = hover_markdown(db, literal_id, node, cursor, artifact_uri)?;
    let span = file_span_of_literal_span(db, literal_id, cursor);
    lsp_types::Hover {
        contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
            kind: lsp_types::MarkupKind::Markdown,
            value,
        }),
        range: iso_literal_line_index(db, client, path)
            .as_ref()?
            .range(span)
            .wrap_some(),
    }
    .wrap_some()
}

fn hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    node: IsographResolutionNode<'_>,
    cursor: LiteralSpan,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<String> {
    let client = literal_id.client;
    match node.reference() {
        IsographResolutionNode::SelectableNameWrapper(name) => {
            selectable_name_hover(db, client, name)
        }
        IsographResolutionNode::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                selection_hover_markdown(db, client, selection)
            }
            SelectionNameWrapperParent::AliasedSelection(selection) => {
                match selection.inner.item.item.reference() {
                    SelectionItem::SelectionSet(_) | SelectionItem::UnwrappedSelectionSet(_) => {
                        None
                    }
                    SelectionItem::Field(_) | SelectionItem::Loadable(_) => {
                        let field = selected_field_path(selection)?;
                        selection_hover_markdown(db, client, field.reference())
                    }
                    SelectionItem::Variant(variant) => {
                        let set = selection.parent.parent.reference();
                        let FieldType::Entity(record) =
                            entity_for_selection_set_path(db, client, set).ok()?
                        else {
                            return None;
                        };
                        let name = variant.name.item.0;
                        let signature = variant_signature(db, client, record.reference(), name)?;
                        variant_hover_markdown(name, signature.reference()).wrap_some()
                    }
                }
            }
        },
        IsographResolutionNode::EntityNameWrapper(name) => {
            if let Some(parameter) = isograph_compiler::type_parameter_for_path(name) {
                return type_parameter_hover_markdown(parameter.item.0).wrap_some();
            }
            if let EntityNameWrapperParent::EntityDeclaration(declaration) = name.parent.reference()
            {
                let declaration = declaration.inner;
                let description = written_description(declaration.directive_set.as_ref());
                return entity_hover_markdown(
                    name.inner.0,
                    keyword_of_declaration(declaration),
                    description,
                )
                .wrap_some();
            }
            if let EntityNameWrapperParent::Unwrap(unwrap) = name.parent.reference() {
                return unwrap_hover_markdown(db, client, unwrap);
            }
            let entity = name.inner.0;
            let hover = entity_hover_markdown(
                entity,
                entity_keyword(db, client, entity).dereference()?,
                entity_description(db, client, entity).dereference(),
            );
            match constructed_value_parent(name) {
                Some(parent) => value_hover_markdown(db, client, hover, parent),
                None => hover,
            }
            .wrap_some()
        }
        IsographResolutionNode::Starred(starred) => {
            unwrap_hover_markdown(db, client, starred.parent.reference())
        }
        IsographResolutionNode::OpaqueTypeName(name) => {
            let field = field_of_target_type(name.parent.reference()).inner;
            opaque_type_hover_markdown(field.to::<WrittenFieldName>().reference()).wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(name) => {
            let signature = match name.parent.reference() {
                ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                    key_signature_of_declaration(key.parent.parent.parent.inner, key.inner)
                }
                ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                    let entity = entry.parent.parent.parent.inner.entity.item.name.item.0;
                    key_signature(db, client, entity, name.inner.0).clone()?
                }
            };
            key_hover_markdown(name.inner.0, signature.reference()).wrap_some()
        }
        IsographResolutionNode::Wildcard(_) => {
            "This arm handles every variant without a named arm."
                .to_owned()
                .wrap_some()
        }
        IsographResolutionNode::VariantNameWrapper(name) => {
            let record = match name.parent.reference() {
                VariantNameWrapperParent::Declaration(variant) => {
                    let parent = variant.parent.parent.parent.inner;
                    let signature = variant_signature_of_declaration(parent, variant.inner);
                    return variant_hover_markdown(name.inner.0, signature.reference()).wrap_some();
                }
                VariantNameWrapperParent::Value(value) => {
                    type_of_variant_value(db, client, value)?.to()
                }
                VariantNameWrapperParent::MatchArm(arm) => {
                    entity_for_match_arms_path(db, client, arm.parent.parent.reference()).ok()?
                }
                VariantNameWrapperParent::Selection(selection) => {
                    item_context(db, client, selection.parent.reference()).ok()?
                }
            };
            let FieldType::Entity(record) = record else {
                return None;
            };
            let signature = variant_signature(db, client, record.reference(), name.inner.0)?;
            variant_hover_markdown(name.inner.0, signature.reference()).wrap_some()
        }
        IsographResolutionNode::VariableNameWrapper(name) => {
            let hover =
                parameter_hover_markdown(parameter_signature(variable_for_path(name)?).reference());
            match name.parent.reference() {
                VariableNameWrapperParent::Declaration(_) => hover,
                VariableNameWrapperParent::Usage(parent) => {
                    value_hover_markdown(db, client, hover, parent)
                }
            }
            .wrap_some()
        }
        IsographResolutionNode::TypeParameterNameWrapper(name) => {
            type_parameter_hover_markdown(name.inner.0).wrap_some()
        }
        IsographResolutionNode::LayerNameWrapper(name) => match name.parent.reference() {
            LayerNameWrapperParent::IntroducedNameSlot(slot) => {
                introduced_name_hover_markdown(db, client, name.inner.0, slot.parent.reference())
                    .wrap_some()
            }
            LayerNameWrapperParent::Selection(selection) => {
                entry_hover_markdown(db, literal_id, selection, cursor)
            }
        },
        IsographResolutionNode::Stays(stays) => {
            entry_hover_markdown(db, literal_id, stays.parent.reference(), cursor)
        }
        IsographResolutionNode::StringLiteralValueWrapper(value) => {
            value_hover_markdown(db, client, format!("`{STRING}`"), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::NumberValue(value) => {
            value_hover_markdown(db, client, format!("`{NUMBER}`"), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::BooleanValue(value) => {
            value_hover_markdown(db, client, format!("`{BOOLEAN}`"), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
            Directive::from_name(name.inner.0)?
                .hover_text()
                .to_owned()
                .wrap_some()
        }
        IsographResolutionNode::LoadableKeyword(keyword) => {
            let loadable = keyword.parent.inner;
            match keyword.parent.parent.reference() {
                LoadableDeclarationParent::Literal(_) => {
                    loadable_hover_markdown(db, literal_id, loadable, artifact_uri)
                }
                LoadableDeclarationParent::Selection(_) => loadable_header(loadable).wrap_some(),
            }
        }
        IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::LoadableDeclaration(_)
        | IsographResolutionNode::SelectableDeclaration(_)
        | IsographResolutionNode::UnparsedChunkItems(_)
        | IsographResolutionNode::ChunkedLevel(_)
        | IsographResolutionNode::ChunkedGroup(_)
        | IsographResolutionNode::Chunk(_)
        | IsographResolutionNode::ChunkSeparator(_)
        | IsographResolutionNode::NonBracketToken(_)
        | IsographResolutionNode::OpenBracket(_)
        | IsographResolutionNode::CloseBracket(_)
        | IsographResolutionNode::ArgumentSlot(_)
        | IsographResolutionNode::ObjectEntrySlot(_)
        | IsographResolutionNode::ArgumentList(_)
        | IsographResolutionNode::ObjectLiteral(_)
        | IsographResolutionNode::Argument(_)
        | IsographResolutionNode::ObjectEntry(_)
        | IsographResolutionNode::VariableDeclarationSlot(_)
        | IsographResolutionNode::VariableDeclarationList(_)
        | IsographResolutionNode::VariableDeclaration(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::SelectionSet(_)
        | IsographResolutionNode::AliasedSelection(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::MatchArms(_)
        | IsographResolutionNode::MatchArm(_)
        | IsographResolutionNode::MatchArmSlot(_)
        | IsographResolutionNode::VariantSelection(_)
        | IsographResolutionNode::UnwrappedSelectionSet(_)
        | IsographResolutionNode::Unwrap(_)
        | IsographResolutionNode::IntroducedNames(_)
        | IsographResolutionNode::IntroducedNameSlot(_)
        | IsographResolutionNode::IsographFieldDirectiveList(_)
        | IsographResolutionNode::IsographFieldDirective(_)
        | IsographResolutionNode::EntityValue(_)
        | IsographResolutionNode::VariantValue(_)
        | IsographResolutionNode::WrappedValue(_)
        | IsographResolutionNode::PayloadValue(_)
        | IsographResolutionNode::PayloadValueSlot(_)
        | IsographResolutionNode::ListLiteral(_)
        | IsographResolutionNode::ListLiteralValue(_)
        | IsographResolutionNode::ListLiteralValueSlot(_)
        | IsographResolutionNode::UnclosedAngle(_)
        | IsographResolutionNode::TypeParameterList(_)
        | IsographResolutionNode::TypeParameterSlot(_)
        | IsographResolutionNode::TypeArgumentList(_)
        | IsographResolutionNode::TypeArgumentSlot(_)
        | IsographResolutionNode::TargetTypeArgumentList(_)
        | IsographResolutionNode::TargetTypeArgumentSlot(_)
        | IsographResolutionNode::TargetType(_)
        | IsographResolutionNode::TypeAnnotation(_)
        | IsographResolutionNode::WrappedType(_)
        | IsographResolutionNode::WrappedTypeItemSlot(_)
        | IsographResolutionNode::WrappedTypeItem(_)
        | IsographResolutionNode::RecordDeclaration(_)
        | IsographResolutionNode::RecordKeyDeclarationSlot(_)
        | IsographResolutionNode::RecordKeyDeclaration(_)
        | IsographResolutionNode::VariantList(_)
        | IsographResolutionNode::VariantDeclarationSlot(_)
        | IsographResolutionNode::VariantDeclaration(_) => None,
    }
}

fn loadable_header(loadable: &LoadableDeclaration) -> String {
    let type_parameters = loadable
        .type_parameters
        .iter()
        .flatten()
        .map(|list| canonical_type_parameters(list.item.reference()))
        .collect::<String>();
    let parameters = loadable
        .variable_definitions
        .as_ref()
        .ok()
        .map_or_else(Vec::new, |list| parameter_signatures(list.item.reference()));
    let arguments = parameters_text(parameters.as_slice()).unwrap_or_else(|| "()".to_owned());
    let keyword = DeclarationKeyword::Fn.into_str();
    let mut header = format!("```iso\n{keyword}{type_parameters}{arguments}\n```");
    push_parameter_descriptions(&mut header, parameters.as_slice());
    header
}

fn loadable_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    loadable: &LoadableDeclaration,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<String> {
    let LiteralId { client, path, .. } = literal_id;
    let header = loadable_header(loadable);
    if document_language(db, client, path).dereference() == DocumentLanguage::Markdown
        || !source_file_paths(db, client).contains(path.reference())
    {
        return header.wrap_some();
    }
    let literal = document_iso_literal(db, literal_id)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its document");
    let text = loadable_text(literal.iso_literal_text.as_str());
    if anonymous_field(db, client, text).is_err() {
        return format!(
            "{header}\n\nThis literal or a field that it selects has an error, so it has no generated file."
        )
        .wrap_some();
    }
    let of_steps = if loadable_has_errors(db, client, text).dereference() {
        BTreeSet::new()
    } else {
        globals_of_steps(db, client, text)
            .clone()
            .unwrap_or_default()
    };
    let function_type =
        TProfile::HostLanguage::loadable_function_type(db, client, text, of_steps.reference())
            .ok()
            .map_or_else(String::new, |function_type| {
                let language = TProfile::HostLanguage::MARKDOWN_LANGUAGE;
                format!("\n\n```{language}\n{function_type}\n```")
            });
    let mut globals = String::new();
    for (name, types) in reachable_globals(db, client, text.lookup().to_owned()) {
        for (type_, field) in types {
            if let Some(field) = field {
                let field = written_field_name(db, client, field.dereference());
                globals.push_str(
                    format!("\n\n`{field}` needs the global `{name}: {type_}`.").as_str(),
                );
            }
        }
    }
    for (name, type_, plugin) in of_steps {
        globals.push_str(
            format!("\n\nThe plugin `{plugin}` needs the global `{name}: {type_}`.").as_str(),
        );
    }
    let file = literal_context(db, literal_id)
        .and_then(|_| loadable_literals(db, client).get(text.reference()))
        .and_then(|text| TProfile::HostLanguage::loadable_path(text.dereference()).ok())
        .map_or_else(String::new, |path| {
            let name = format!("{ISOGRAPH_FOLDER}/{}", path.as_str());
            match artifact_uri(path) {
                Some(uri) => {
                    // An unbalanced parenthesis breaks a Markdown link.
                    let uri = uri.as_str().replace('(', "%28").replace(')', "%29");
                    format!(
                        "\n\nGenerated file: [{name}]({uri})\nThe compiler writes it when the project has no errors."
                    )
                }
                None => format!("\n\nGenerated file: {name}"),
            }
        });
    format!(
        "{header}{function_type}{globals}\n\nEach call constructs its own values. The caller runs the cleanup.{file}"
    )
    .wrap_some()
}

fn type_parameter_hover_markdown(name: TypeParameterName) -> String {
    format!("type parameter **{name}**")
}

fn selectable_name_hover<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: &SelectableNameWrapperPath<'_>,
) -> Option<String> {
    let field = name.parent.inner;
    let target = target_detail_of_declaration(db, client, field);
    let description = written_description(field.directive_set.as_ref());
    let parameters = field
        .variable_definitions
        .as_ref()
        .map_or_else(Vec::new, |list| parameter_signatures(list.item.reference()));
    let arguments = parameters_text(parameters.as_slice());
    if field.parent_type.item.arguments.is_some()
        || field.parent_type_parameters.is_some()
        || field.type_parameters.is_some()
        || arguments.is_some()
    {
        let own = field
            .type_parameters
            .iter()
            .flatten()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .map(|parameter| parameter.item.0);
        let mut text = generic_field_hover_markdown(
            canonical_header(field).as_str(),
            own,
            arguments.as_deref(),
            target,
            description,
        );
        push_parameter_descriptions(&mut text, parameters.as_slice());
        return text.wrap_some();
    }
    selectable_hover_markdown(
        field.parent_name().item.0,
        name.inner.0,
        target,
        description,
    )
    .wrap_some()
}

fn key_hover_markdown(key: ValueKeyName, signature: &KeySignature) -> String {
    let KeySignature {
        parent,
        type_,
        description,
    } = signature;
    let header = match type_ {
        Some(type_) => format!("key **{key}** of `{parent}`, of type `{type_}`"),
        None => format!("key **{key}** of `{parent}`"),
    };
    let description = description_paragraph(description.dereference());
    format!("{header}{description}")
}

fn parameter_hover_markdown(parameter: &ParameterSignature) -> String {
    let ParameterSignature {
        name,
        type_,
        source: _,
        description,
    } = parameter;
    let description = description_paragraph(description.dereference());
    format!("`{name}: {type_}`{description}")
}

fn value_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    value: String,
    parent: &NonConstantValueParent<'_>,
) -> String {
    let NonConstantValueParent::Argument(argument) = parent else {
        return value;
    };
    let parameter = parameter_for_argument(db, client, argument).and_then(|(field, _, index)| {
        let parameter = field_parameter_signature(db, client, field, index);
        (field, parameter.as_ref()?).wrap_some()
    });
    match parameter {
        Some((field, parameter)) => format!(
            "{value}\n\nparameter of `{}`: {}",
            written_field_name(db, client, field),
            parameter_hover_markdown(parameter)
        ),
        None => value,
    }
}

/// The parent of the value whose type has this name, as in `Shape { .. }`.
fn constructed_value_parent<'p, 'a>(
    name: &'p EntityNameWrapperPath<'a>,
) -> Option<&'p NonConstantValueParent<'a>> {
    let EntityNameWrapperParent::TypeAnnotation(annotation) = name.parent.reference() else {
        return None;
    };
    match annotation.parent.reference() {
        TypeAnnotationParent::Entity(value) => value.parent.reference().wrap_some(),
        TypeAnnotationParent::Variant(value) => value.parent.reference().wrap_some(),
        TypeAnnotationParent::FieldParent(_)
        | TypeAnnotationParent::VariableDeclaration(_)
        | TypeAnnotationParent::RecordKeyDeclaration(_)
        | TypeAnnotationParent::WrappedTypeItem(_)
        | TypeAnnotationParent::TypeArgumentSlot(_) => None,
    }
}

/// `None` when the declaration has no parameters. The text has no directive but
/// `@global`, and `?` for a parameter that did not parse.
fn parameters_text(parameters: &[Result<ParameterSignature, ()>]) -> Option<String> {
    (!parameters.is_empty()).to_option()?;
    let parameters = parameters
        .iter()
        .map(|parameter| match parameter {
            Ok(ParameterSignature {
                name,
                type_,
                source: Ok(ParameterSource::Global),
                ..
            }) => format!("{name}: {type_} @{}", Directive::Global.into_str()),
            Ok(ParameterSignature { name, type_, .. }) => format!("{name}: {type_}"),
            Err(()) => "?".to_owned(),
        })
        .collect::<Vec<_>>();
    format!("({})", parameters.join(", ")).wrap_some()
}

fn push_parameter_descriptions(text: &mut String, parameters: &[Result<ParameterSignature, ()>]) {
    parameters.iter().flatten().for_each(|parameter| {
        if let Some(description) = parameter.description {
            text.push_str(format!("\n\n`{}`: {description}", parameter.name).as_str());
        }
    });
}

fn variant_hover_markdown(
    name: VariantName,
    (parent, payload, description): &(String, Option<String>, Option<DescriptionValue>),
) -> String {
    let header = match payload {
        Some(ty) => format!("variant **{name}** of `{parent}`, with a payload of type `{ty}`"),
        None => format!("variant **{name}** of `{parent}`"),
    };
    let description = description_paragraph(description.dereference());
    format!("{header}{description}")
}

fn description_paragraph(description: Option<DescriptionValue>) -> String {
    description.map_or_else(String::new, |description| format!("\n\n{description}"))
}

fn selection_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> Option<String> {
    let (key, details) = selection_hover(db, client, selection)?;
    let parent_parameters = parent_type_parameters(db, client, key).as_ref().ok();
    let own_parameters = field_type_parameters(db, client, key).as_ref().ok();
    let description = field_description(db, client, key).as_ref().ok()?;
    let declared = || {
        let kind = selectable_kind(db, client, key).as_ref().ok()?;
        let name = kind.target_entity()?;
        field_type(db, client, key)
            .as_ref()
            .map_or_else(|_| name.to_string(), ToString::to_string)
            .wrap_some()
    };
    let value_parameters = field_parameter_signatures(db, client, key);
    let arguments = parameters_text(value_parameters);
    let mut text = if (arguments.is_some()
        || matches!(key.parent().kind(), ParentKeyKind::Specific(_))
        || (details.is_none()
            && [parent_parameters, own_parameters]
                .into_iter()
                .flatten()
                .any(|names| !names.is_empty())))
        && let Ok(header) = field_header(db, client, key)
    {
        generic_field_hover_markdown(
            header,
            own_parameters
                .into_iter()
                .flat_map(|names| names.iter().copied()),
            arguments.as_deref(),
            declared(),
            description.dereference(),
        )
    } else {
        let target = details
            .as_ref()
            .and_then(|details| details.type_.as_ref())
            .map(ToString::to_string)
            .or_else(declared);
        selectable_hover_markdown(
            written_name(field_parent(db, client, key).as_ref().ok()?),
            key.selectable,
            target,
            description.dereference(),
        )
    };
    push_parameter_descriptions(&mut text, value_parameters);
    if let Some(details) = details {
        [parent_parameters, own_parameters]
            .into_iter()
            .flatten()
            .flat_map(|names| names.iter())
            .zip(details.type_arguments)
            .for_each(|(name, argument)| {
                text.push_str(format!("\n\n`{name}` is `{argument}`").as_str());
            });
    }
    text.wrap_some()
}

fn opaque_type_hover_markdown(field: &WrittenFieldName) -> String {
    format!(
        "opaque type **_**\n\nIsograph does not act on a value of this type. TypeScript takes its type from the function of `{field}`."
    )
}

fn entity_hover_markdown(
    name: EntityName,
    keyword: EntityKeyword,
    description: Option<DescriptionValue>,
) -> String {
    let description = description_paragraph(description);
    format!("{keyword} **{name}**{description}")
}

fn unwrap_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    unwrap: &UnwrapPath<'_>,
) -> Option<String> {
    let entity = unwrap.inner.name.item.0;
    let hover = entity_hover_markdown(
        entity,
        entity_keyword(db, client, entity).dereference()?,
        entity_description(db, client, entity).dereference(),
    );
    let (written, unwraps) = match unwrap.inner.form.item.reference() {
        UnwrapForm::Starred(_) => (
            format!("{entity}*"),
            format!("the `{entity}` of the fields in this selection set"),
        ),
        UnwrapForm::Names(names) => {
            let names = every_item(names.0.reference());
            let Some([name]) = names.as_deref() else {
                return hover.wrap_some();
            };
            let name = name.item.0;
            (
                format!("{entity}(*{name})"),
                format!("the `{entity}` of each field with `*{name}` in front"),
            )
        }
    };
    let types = types_of_unwrap_markdown(db, client, unwrap, written.as_str());
    format!(
        "{hover}\n\n`{written}` unwraps {unwraps}, and puts one `{entity}` around the selection set.{types}"
    )
    .wrap_some()
}

fn types_of_unwrap_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    unwrap: &UnwrapPath<'_>,
    written: &str,
) -> String {
    types_without_and_with_unwrap(db, client, unwrap).map_or_else(String::new, |types| {
        two_types_markdown::<TProfile>(written, "", types.reference())
    })
}

fn two_types_markdown<TProfile: CompilationProfile>(
    written: &str,
    before_type: &str,
    TypesWithoutAndWith { without, with }: &TypesWithoutAndWith,
) -> String {
    let language = TProfile::HostLanguage::MARKDOWN_LANGUAGE;
    format!(
        "\n\n```{language}\n// without {written}\n{before_type}{without}\n// with {written}\n{before_type}{with}\n```"
    )
}

fn introduced_name_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: LayerName,
    names: &IntroducedNamesPath<'_>,
) -> String {
    let type_name = names.parent.inner.name.item.0;
    let hover = format!("name `*{name}` of `{type_name}`");
    if name == "_" || every_item(names.inner.0.reference()).is_none_or(|names| names.len() != 1) {
        return hover;
    }
    let written = format!("{type_name}(*{name})");
    let types = types_of_unwrap_markdown(db, client, names.parent.reference(), written.as_str());
    format!(
        "{hover}\n\nAn entry `*{name}` before a field in this selection set is for one `{type_name}` layer of that field.{types}"
    )
}

fn entry_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    selection: &SelectionPath<'_>,
    cursor: LiteralSpan,
) -> Option<String> {
    let client = literal_id.client;
    let entry = selection
        .inner
        .entries
        .iter()
        .find(|entry| entry.location.contains(cursor.0))?;
    let layer = || {
        let (field, details) = selection_hover(db, client, selection)?;
        let type_ = match details.and_then(|details| details.type_) {
            Some(type_) => type_,
            None => field_type(db, client, field).clone().ok()?,
        };
        let layer = layer_at_entry(db, client, selection, type_.reference(), entry)?;
        let text = format!(
            "is for the layer `{}` of `{}`, whose type is `{type_}`.",
            layer.type_,
            written_field_name(db, client, field)
        );
        (text, layer.removed_by).wrap_some()
    };
    let name = match entry.item.reference() {
        LayerEntry::Stays(_) => {
            let (layer, _) = layer()?;
            return format!("`*_` {layer} This layer stays at the field.").wrap_some();
        }
        LayerEntry::Name(name) => name.0,
    };
    let (layer, removed_by) = layer().unzip();
    let removed_by = removed_by.flatten();
    let types = removed_by
        .as_ref()
        .and_then(|unwrap| {
            let SelectionItemParent::AliasedSelection(selected) = selection.parent.reference()
            else {
                return None;
            };
            let alias = selected.inner.response_name()?.item.0;
            let types = types_without_and_with_entry(db, client, selection, entry, unwrap)?;
            two_types_markdown::<TProfile>(
                format!("*{name}").as_str(),
                format!("{alias}: ").as_str(),
                types.reference(),
            )
            .wrap_some()
        })
        .unwrap_or_default();
    let unwrap = removed_by.or_else(|| introducing_unwrap(selection, name))?;
    let type_name = unwrap.type_name;
    let place = match alias_at_unwrap(selection, unwrap.reference()) {
        Some(alias) => format!("at `{alias}`"),
        None => match parsed_iso_literal_by_id(db, literal_id).loadable() {
            Some(_) => "of this `fn`".to_owned(),
            None => "of this field".to_owned(),
        },
    };
    let layer = layer.map_or_else(String::new, |layer| format!("\n\nHere it {layer}"));
    format!(
        "name `*{name}` of `{type_name}`, introduced in front of the selection set {place}{layer}{types}"
    )
    .wrap_some()
}

fn generic_field_hover_markdown(
    header: &str,
    own: impl Iterator<Item = TypeParameterName>,
    arguments: Option<&str>,
    target: Option<String>,
    description: Option<DescriptionValue>,
) -> String {
    let names = own
        .map(|name| name.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let own = if names.is_empty() {
        String::new()
    } else {
        format!("<{names}>")
    };
    let target = target.map_or_else(String::new, |target| format!(" to {target}"));
    let description = description_paragraph(description);
    let arguments = arguments.unwrap_or_default();
    format!("`{header}{own}{arguments}{target}`{description}")
}

fn selectable_hover_markdown(
    parent: EntityName,
    name: SelectableName,
    target: Option<String>,
    description: Option<DescriptionValue>,
) -> String {
    let description = description_paragraph(description);
    let target = target.map_or_else(String::new, |target| format!(": **{target}**"));
    format!("field **{parent}.{name}**{target}{description}")
}

pub(crate) fn resolved_position_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, IsographResolutionNode<'_>, LiteralSpan)> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    (literal_id, resolve_offset(parsed, cursor.0)?, cursor).wrap_some()
}

/// Returns the literal whose interior contains `position`, its parse, and the
/// span of the char under `position`.
pub(crate) fn ast_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, &ParsedIsoLiteral, LiteralSpan)> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    let (literal_id, cursor) = iso_literal_at_file_offset(db, client, path, offset)?;
    (literal_id, parsed_iso_literal_by_id(db, literal_id), cursor).wrap_some()
}

pub(crate) fn file_span_of_literal_span<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    span: LiteralSpan,
) -> FileSpan {
    let literal = document_iso_literal(db, literal_id)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its document");
    span.in_file(literal.iso_literal_start_index)
}

pub(crate) fn iso_literal_at_file_offset<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    offset: FileOffset,
) -> Option<(LiteralId, LiteralSpan)> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    literals.iter().enumerate().find_map(|(index, literal)| {
        let character = offset
            .in_literal(literal.iso_literal_start_index)?
            .char_after(literal.iso_literal_text.as_str())?;
        (
            LiteralId {
                client,
                path,
                index,
            },
            character,
        )
            .wrap_some()
    })
}

#[cfg(test)]
mod tests {
    use crate::lsp_test_profile::{
        self, TestProfile, client, db_with_silly_plugin, hover_text, source_path,
    };
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{ClientId, IsographDb, LiteralId, LiteralSpan};
    use lsp_types::Position;
    use prelude::Postfix;
    use span::Span;

    use super::{ast_at_lsp_position, hover_for_position};

    fn db_with(contents: &str) -> (IsographDb<TestProfile>, RelativePathToSourceFile) {
        let mut db = lsp_test_profile::db_with(&[]);
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, contents.to_owned());
        (db, path)
    }

    fn at(line: u32, character: u32) -> Position {
        Position { line, character }
    }

    fn literal_at(
        db: &IsographDb<TestProfile>,
        path: RelativePathToSourceFile,
        position: Position,
    ) -> Option<(LiteralId, Span)> {
        ast_at_lsp_position(db, client(), path, position)
            .map(|(literal_id, _, LiteralSpan(span))| (literal_id, span))
    }

    fn index(path: RelativePathToSourceFile, index: usize) -> LiteralId {
        LiteralId {
            client: client(),
            path,
            index,
        }
    }

    /// Returns the column of `needle` in UTF-16 code units, the unit of an LSP
    /// position.
    fn column_of(contents: &str, needle: &str) -> u32 {
        let byte = contents
            .find(needle)
            .expect("the fixture contains the needle");
        contents[..byte].encode_utf16().count() as u32
    }

    fn hover_range(
        db: &IsographDb<TestProfile>,
        path: RelativePathToSourceFile,
        position: Position,
    ) -> Option<lsp_types::Range> {
        hover_for_position(db, client(), path, position, |_| None).and_then(|hover| hover.range)
    }

    fn char_range(line: u32, start: u32, end: u32) -> Option<lsp_types::Range> {
        lsp_types::Range {
            start: at(line, start),
            end: at(line, end),
        }
        .wrap_some()
    }

    #[test]
    fn no_file_is_none() {
        let db = lsp_test_profile::db_with(&[]);
        let path = source_path("src/a.ts");
        assert_eq!(literal_at(&db, path, at(0, 0)), None);
    }

    #[test]
    fn one_line_loadable_is_index_zero_from_the_first_to_the_last_interior_byte() {
        let contents = "iso(`fn() => HomeRoute`)";
        let (db, path) = db_with(contents);
        let interior = "fn() => HomeRoute";
        let start = column_of(contents, interior);
        let last = interior.len() as u32 - 1;
        assert_eq!(
            literal_at(&db, path, at(0, start)),
            (index(path, 0), Span::new(0, 1)).wrap_some()
        );
        assert_eq!(
            literal_at(&db, path, at(0, start + last)),
            (index(path, 0), Span::new(last, last + 1)).wrap_some()
        );
    }

    #[test]
    fn iso_and_both_backticks_are_outside_the_literal() {
        let contents = "iso(`fn() => HomeRoute`)";
        let (db, path) = db_with(contents);
        let opening = column_of(contents, "`");
        let closing = contents
            .rfind('`')
            .expect("the fixture has a closing backtick") as u32;
        assert_eq!(literal_at(&db, path, at(0, 0)), None);
        assert_eq!(literal_at(&db, path, at(0, opening)), None);
        assert_eq!(literal_at(&db, path, at(0, closing)), None);
    }

    #[test]
    fn incomplete_loadable_has_parse_errors() {
        let contents = "iso(`fn`)";
        let (db, path) = db_with(contents);
        let (_, parsed, _) =
            ast_at_lsp_position(&db, client(), path, at(0, column_of(contents, "fn")))
                .expect("the interior is inside the literal");
        assert!(!parsed.errors.is_empty());
    }

    #[test]
    fn multiline_literal_is_found_on_its_interior_line() {
        let (db, path) = db_with("iso(`\nfn() => HomeRoute\n`)");
        assert_eq!(
            literal_at(&db, path, at(1, 0)),
            (index(path, 0), Span::new(1, 2)).wrap_some()
        );
        assert_eq!(literal_at(&db, path, at(0, 0)), None);
        assert_eq!(literal_at(&db, path, at(2, 0)), None);
    }

    #[test]
    fn two_literals_on_one_line_are_index_zero_and_one() {
        let contents = "iso(`field Pet.fullName => { id }`) iso(`fn() => HomeRoute`)";
        let (db, path) = db_with(contents);
        assert_eq!(
            literal_at(&db, path, at(0, column_of(contents, "field")))
                .map(|(literal_id, _)| literal_id),
            index(path, 0).wrap_some()
        );
        assert_eq!(
            literal_at(&db, path, at(0, column_of(contents, "fn")))
                .map(|(literal_id, _)| literal_id),
            index(path, 1).wrap_some()
        );
        assert_eq!(
            literal_at(&db, path, at(0, column_of(contents, ") iso"))),
            None
        );
    }

    #[test]
    fn a_prepended_line_moves_the_literal_to_the_next_line() {
        let contents = "iso(`fn() => HomeRoute`)";
        let (mut db, path) = db_with(contents);
        let character = column_of(contents, "fn");
        let before = literal_at(&db, path, at(0, character));
        db.insert_disk_file(path, "const x = 1;\n".to_owned() + contents);
        assert_eq!(literal_at(&db, path, at(1, character)), before);
        assert_eq!(literal_at(&db, path, at(0, character)), None);
    }

    #[test]
    fn lengthening_an_earlier_line_keeps_the_literal_at_the_position() {
        let (mut db, path) = db_with("const x = 1;\niso(`fn() => HomeRoute`)");
        let before = literal_at(&db, path, at(1, 5));
        assert_eq!(before, (index(path, 0), Span::new(0, 1)).wrap_some());
        db.insert_disk_file(
            path,
            "const x = 1; const y = 2;\niso(`fn() => HomeRoute`)".to_owned(),
        );
        assert_eq!(literal_at(&db, path, at(1, 5)), before);
    }

    #[test]
    fn in_markdown_a_ts_block_literal_answers_and_an_iso_call_in_prose_does_not() {
        let mut db = lsp_test_profile::db_with(&[]);
        let path = source_path("README.md");
        db.open_editor_buffer(
            client(),
            path,
            isograph_compiler::DocumentLanguage::Markdown,
            "Prose iso(`fn() => B`)\n\n```ts\niso(`fn() => A`)\n```\n\nMore iso(`fn() => C`)\n"
                .to_owned(),
        );
        let id_at = |position| literal_at(&db, path, position).map(|(literal_id, _)| literal_id);
        assert_eq!(
            [id_at(at(3, 13)), id_at(at(0, 13)), id_at(at(6, 13))],
            [index(path, 0).wrap_some(), None, None]
        );
    }

    #[test]
    fn a_buffer_names_its_literal_for_its_client_and_disk_for_another() {
        let (mut db, path) = db_with("iso(`fn() => Disk`)");
        db.set_editor_buffer(client(), path, "iso(`fn() => Buffer`)".to_owned());
        let position = at(0, "iso(`".len() as u32);
        let text_for = |client: ClientId| {
            let (literal_id, _, _) = ast_at_lsp_position(&db, client, path, position)
                .expect("the position is inside that client's literal");
            crate::markdown::document_iso_literal(&db, literal_id)
                .as_ref()
                .expect("the LiteralId indexes that client's text")
                .iso_literal_text
                .clone()
        };
        assert_eq!(text_for(client()), "fn() => Buffer");
        assert_eq!(text_for(ClientId(2)), "fn() => Disk");
    }

    #[test]
    fn hover_range_on_the_first_and_last_characters_of_a_field_name() {
        let contents = "iso(`field Root.fullName`)";
        let (db, path) = db_with(contents);
        let start = column_of(contents, "fullName");
        let last = column_of(contents, "`)") - 1;
        assert_eq!(
            hover_range(db.reference(), path, at(0, start)),
            char_range(0, start, start + 1)
        );
        assert_eq!(
            hover_range(db.reference(), path, at(0, last)),
            char_range(0, last, last + 1)
        );
    }

    #[test]
    fn hover_range_after_a_wide_char_on_the_line_is_in_utf16_columns() {
        for prefix in ["const s = \"😀\"; ", "const s = \"é\"; "] {
            let contents = format!("{prefix}iso(`field Root.x`)");
            let (db, path) = db_with(contents.reference());
            let x = column_of(contents.reference(), "x");
            assert_eq!(
                hover_range(db.reference(), path, at(0, x)),
                char_range(0, x, x + 1),
                "after {prefix:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_a_numeric_argument_is_the_character_under_the_cursor() {
        let contents = "iso(`field Pet.fullName @foo(123, qux) => { id }`)";
        let (db, path) = db_with(contents);
        let character = column_of(contents, "2");
        assert_eq!(
            hover_range(db.reference(), path, at(0, character)),
            char_range(0, character, character + 1)
        );
    }

    #[test]
    fn hover_range_on_a_multi_byte_char_in_a_string_literal_spans_its_utf16_units() {
        let contents = "iso(`field Pet.fullName @foo(\"é😀\") => { id }`)";
        let (db, path) = db_with(contents);
        let e_acute = column_of(contents, "é");
        let emoji = column_of(contents, "😀");
        assert_eq!(
            hover_range(&db, path, at(0, e_acute)),
            char_range(0, e_acute, e_acute + 1)
        );
        assert_eq!(
            hover_range(&db, path, at(0, emoji)),
            char_range(0, emoji, emoji + 2)
        );
    }

    #[test]
    fn hover_range_in_a_multiline_literal_is_on_the_cursor_line() {
        let (db, path) = db_with("iso(`\nfield Root.fullName\n`)");
        assert_eq!(
            hover_range(db.reference(), path, at(1, 16)),
            char_range(1, 16, 17)
        );
    }

    #[test]
    fn a_top_level_fn_shows_the_global_of_a_step_and_its_plugin() {
        let contents = "export const x = iso(`field Root.x`)(f); iso(`fn() => x`);";
        let db = db_with_silly_plugin(&[("src/x.ts", contents)]);
        let hover = hover_text(db.reference(), "src/x.ts", at(0, column_of(contents, "fn")))
            .expect("the keyword has a hover");
        assert!(
            hover.contains(
                "(globals: {\n  readonly cache: string;\n}) => ItemCleanupPair<Root__x__output_type>\n```\n\nThe plugin `silly` needs the global `cache: String`.\n"
            ),
            "{hover}"
        );
    }

    #[test]
    fn a_top_level_fn_that_reaches_an_error_shows_no_global_of_a_step() {
        let selects_itself = "iso(`field Root.x => { x }`); iso(`fn() => x`);";
        let outside = "iso(`fn<T>(value: T @global) => at<T>(value)`);";
        for (path, contents) in [("src/x.ts", selects_itself), ("other/x.ts", outside)] {
            let at_contents = "iso(`field<T> T.at<U>(value: U)`);";
            let mut db = db_with_silly_plugin(&[("src/at.ts", at_contents)]);
            db.set_editor_buffer(client(), source_path(path), contents.to_owned());
            let hover = hover_text(db.reference(), path, at(0, column_of(contents, "fn")))
                .expect("the keyword has a hover");
            assert!(!hover.contains("cache"), "{hover}");
        }
    }

    #[test]
    fn the_link_to_the_generated_file_encodes_parentheses() {
        let contents = "export const a = iso(`field Root.a`)(f); iso(`fn() => a`);";
        let (db, path) = db_with(contents);
        let position = at(0, column_of(contents, "fn"));
        let hover = hover_for_position(db.reference(), client(), path, position, |_| {
            "file:///app%20(old)/loadable.ts"
                .parse::<lsp_types::Uri>()
                .ok()
        })
        .expect("the keyword has a hover");
        let lsp_types::HoverContents::Markup(markup) = hover.contents else {
            panic!("expected markup contents")
        };
        assert!(
            markup
                .value
                .contains("(file:///app%20%28old%29/loadable.ts)"),
            "{}",
            markup.value
        );
    }
}
