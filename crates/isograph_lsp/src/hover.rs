use common_lang_types::{
    DescriptionValue, EntityName, RelativePathToSourceFile, SelectableName, TypeParameterName,
    ValueKeyName, VariantName,
};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, DocumentLanguage, EntityKeyword, FieldDirective,
    FileOffset, FileSpan, HostLanguage, IsographDb, KeySignature, LiteralId, LiteralSpan,
    ParentKeyKind, RecordKeyDirective, Selectable, SelectableDefinition, SelectionDetails,
    anonymous_field, deserialize_directive, document_language, entity_named, entity_of_declaration,
    field_header, field_target, field_type_parameters, field_value_parameters, key_signature,
    key_signature_of_declaration, loadable_literals, loadable_text, parameter_for_argument,
    selection_hover, target_detail_of_declaration, variable_for_path, variant_signature,
    variant_signature_of_declaration,
};
use isograph_config::ISOGRAPH_FOLDER;
use isograph_parser::{
    EntityNameWrapperParent, EntityNameWrapperPath, IsographFieldDirectiveListParent,
    IsographFieldDirectivePath, IsographResolutionNode, LoadableDeclaration,
    LoadableDeclarationParent, NonConstantValueParent, ParsedIsoLiteral, ParsedList,
    SelectableNameWrapperPath, SelectionItem, SelectionNameWrapperParent, SelectionPath,
    TypeAnnotationParent, ValueKeyNameWrapperParent, VariableDeclaration, VariableDeclarationList,
    VariableNameWrapperParent, VariantNameWrapperParent, canonical_header, canonical_parameters,
    canonical_type, canonical_type_parameters, resolve_offset, selected_field_path,
};
use prelude::Postfix;

use crate::line_index::{byte_offset_at_lsp_position, iso_literal_line_index};
use crate::markdown::{document_iso_literal, document_iso_literals, parsed_iso_literal_by_id};
use crate::reference_index::literal_references_by_id;

/// The range of the hover is the char under `position`. `artifact_uri` returns
/// `None` when the project has no folder for generated files.
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<lsp_types::Hover> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    let node = resolve_offset(parsed, cursor.0)?;
    let value = hover_markdown(db, literal_id, node, artifact_uri)?;
    let span = file_span_of_literal_span(db, literal_id, cursor)?;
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
    artifact_uri: impl Fn(ArtifactPath) -> Option<lsp_types::Uri>,
) -> Option<String> {
    let client = literal_id.client;
    let references = || literal_references_by_id(db, literal_id);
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
                    SelectionItem::SelectionSet(_) => None,
                    SelectionItem::Field(_) | SelectionItem::Loadable(_) => {
                        let field = selected_field_path(selection)?;
                        selection_hover_markdown(db, client, field.reference())
                    }
                    SelectionItem::Variant(variant) => {
                        let (entity, name) = references()?.selected_variant(variant)?;
                        variant_hover_markdown(
                            name,
                            variant_signature(db, client, entity, name).as_ref()?,
                        )
                        .wrap_some()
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
                let entity = entity_of_declaration(declaration.inner);
                return entity_hover_markdown(entity.name, entity.keyword, entity.description)
                    .wrap_some();
            }
            let entity = entity_named(db, client, name.inner.0).as_ref().ok()?;
            let hover = entity_hover_markdown(entity.name, entity.keyword, entity.description);
            match constructed_value_parent(name) {
                Some(parent) => value_hover_markdown(db, client, hover, parent),
                None => hover,
            }
            .wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(name) => {
            let signature = match name.parent.reference() {
                ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
                    key_signature_of_declaration(key.parent.parent.parent.inner, key.inner)
                }
                ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                    let entity = entry.parent.parent.parent.inner.entity.item.name.item.0;
                    key_signature(db, client, entity, name.inner.0)?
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
            let signature = match name.parent.reference() {
                VariantNameWrapperParent::Declaration(variant) => {
                    &variant_signature_of_declaration(
                        variant.parent.parent.parent.inner,
                        variant.inner,
                    )
                }
                VariantNameWrapperParent::Value(_)
                | VariantNameWrapperParent::MatchArm(_)
                | VariantNameWrapperParent::Selection(_) => {
                    let (entity, variant) = references()?.variant(name)?;
                    variant_signature(db, client, entity, variant).as_ref()?
                }
            };
            variant_hover_markdown(name.inner.0, signature).wrap_some()
        }
        IsographResolutionNode::VariableNameWrapper(name) => {
            let hover = parameter_hover_markdown(variable_for_path(name)?);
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
        IsographResolutionNode::StringLiteralValueWrapper(value) => {
            value_hover_markdown(db, client, "`String`".to_owned(), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::NumberValue(value) => {
            value_hover_markdown(db, client, "`Number`".to_owned(), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::BooleanValue(value) => {
            value_hover_markdown(db, client, "`Boolean`".to_owned(), value.parent.reference())
                .wrap_some()
        }
        IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
            directive_hover_text(name.parent.reference()).map(str::to_owned)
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
        | IsographResolutionNode::Description(_)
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

/// `None` when the directive is not a value of the enum for its place.
fn directive_hover_text(directive: &IsographFieldDirectivePath<'_>) -> Option<&'static str> {
    let written = directive.inner;
    match directive.parent.parent.reference() {
        IsographFieldDirectiveListParent::SelectableDeclaration(_) => {
            match deserialize_directive(written).ok()? {
                (FieldDirective::Disposable(_), _) => "The function of this field returns a pair of a value and a cleanup function. Isograph calls the cleanup function when the value is no longer used.",
            }
        }
        IsographFieldDirectiveListParent::RecordKeyDeclaration(_) => {
            match deserialize_directive(written).ok()? {
                (RecordKeyDirective::Id(_), _) => "This key identifies the record. A struct can have only one key with `@id`.",
            }
        }
        IsographFieldDirectiveListParent::EntityDeclaration(_)
        | IsographFieldDirectiveListParent::Selection(_)
        | IsographFieldDirectiveListParent::VariantSelection(_) => return None,
    }
    .wrap_some()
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
        .map(|list| list.item.reference());
    let arguments = parameters
        .and_then(canonical_parameters)
        .unwrap_or_else(|| "()".to_owned());
    let mut header = format!("```iso\nfn{type_parameters}{arguments}\n```");
    push_parameter_descriptions(&mut header, parameters);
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
    if let DocumentLanguage::Markdown = document_language(db, client, path) {
        return header.wrap_some();
    }
    let literal = document_iso_literal(db, literal_id).as_ref()?;
    let text = loadable_text(literal.iso_literal_text.as_str());
    let Ok(field) = anonymous_field(db, client, text) else {
        return format!(
            "{header}\n\nThis literal or a field that it selects has an error, so it has no generated file."
        )
        .wrap_some();
    };
    let function_type = TProfile::HostLanguage::loadable_function_type(db, client, field)
        .ok()
        .map_or_else(String::new, |function_type| {
            let language = TProfile::HostLanguage::MARKDOWN_LANGUAGE;
            format!("\n\n```{language}\n{function_type}\n```")
        });
    let file = loadable_literals(db, client)
        .get(text.reference())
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
        "{header}{function_type}\n\nThe store of the environment decides what a call constructs. The caller runs the cleanup.{file}"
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
    let target = target_detail_of_declaration(db, client, SelectableDefinition::Field(field));
    let description = field.description.map(|description| description.item.0);
    let parameters = field
        .variable_definitions
        .as_ref()
        .map(|list| list.item.reference());
    let arguments = parameters.and_then(canonical_parameters);
    if field.parent_type.item.arguments.is_some()
        || field.parent_type_parameters.is_some()
        || field.type_parameters.is_some()
        || arguments.is_some()
    {
        let own = field
            .type_parameters
            .iter()
            .flatten()
            .flat_map(|list| list.item.items())
            .map(|parameter| parameter.item.0);
        let mut text = generic_field_hover_markdown(
            canonical_header(field).as_str(),
            own,
            arguments.as_deref(),
            target,
            description,
        );
        push_parameter_descriptions(&mut text, parameters);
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
    let description = description_paragraph(description.dereference());
    format!("key **{key}** of `{parent}`, of type `{type_}`{description}")
}

fn parameter_hover_markdown(parameter: &VariableDeclaration) -> String {
    let name = parameter.name.item.0;
    let ty = canonical_type(parameter.type_.item.reference());
    let description =
        description_paragraph(parameter.description.map(|description| description.item.0));
    format!("`{name}: {ty}`{description}")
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
    match parameter_for_argument(db, client, argument) {
        Some((_, field, parameter)) => format!(
            "{value}\n\nparameter of `{}.{}`: {}",
            field.parent_text(),
            field.name().item,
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
        | TypeAnnotationParent::SelectableDeclaration(_)
        | TypeAnnotationParent::VariableDeclaration(_)
        | TypeAnnotationParent::RecordKeyDeclaration(_)
        | TypeAnnotationParent::WrappedTypeItem(_)
        | TypeAnnotationParent::TypeArgumentSlot(_) => None,
    }
}

fn push_parameter_descriptions(text: &mut String, parameters: Option<&VariableDeclarationList>) {
    parameters
        .into_iter()
        .flat_map(ParsedList::items)
        .for_each(|parameter| {
            if let Some(description) = parameter.item.description {
                let name = parameter.item.name.item.0;
                text.push_str(format!("\n\n`{name}`: {}", description.item.0).as_str());
            }
        });
}

fn selection_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
) -> Option<String> {
    let (selectable, details) = selection_hover(db, client, selection)?;
    field_hover_markdown(db, client, selectable, details).wrap_some()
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

fn field_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable: &Selectable,
    details: Option<SelectionDetails>,
) -> String {
    let key = selectable.key;
    let parameters = field_type_parameters(db, client, key).as_ref().ok();
    let target = details
        .as_ref()
        .and_then(|details| details.target.as_ref())
        .map(ToString::to_string)
        .or_else(|| target_detail(db, client, selectable));
    let value_parameters = field_value_parameters(db, client, key);
    let arguments = value_parameters.and_then(canonical_parameters);
    let mut text = if (arguments.is_some()
        || matches!(key.parent().kind(), ParentKeyKind::Specific(_))
        || (details.is_none()
            && parameters.is_some_and(|p| !p.parent.is_empty() || !p.own.items().is_empty())))
        && let Ok(header) = field_header(db, client, key)
    {
        generic_field_hover_markdown(
            header,
            parameters.into_iter().flat_map(|p| p.own.items()).copied(),
            arguments.as_deref(),
            target,
            selectable.description,
        )
    } else {
        selectable_hover_markdown(
            selectable.parent_entity,
            key.selectable,
            target,
            selectable.description,
        )
    };
    push_parameter_descriptions(&mut text, value_parameters);
    if let (Some(parameters), Some(details)) = (parameters, details) {
        parameters
            .parent
            .iter()
            .chain(parameters.own.positioned())
            .zip(details.type_arguments)
            .for_each(|(name, argument)| {
                text.push_str(format!("\n\n`{name}` is `{argument}`").as_str());
            });
    }
    text
}

fn target_detail<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable: &Selectable,
) -> Option<String> {
    let name = selectable.target_entity()?;
    field_target(db, client, selectable.key)
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .map_or_else(|| name.to_string(), ToString::to_string)
        .wrap_some()
}

fn entity_hover_markdown(
    name: EntityName,
    keyword: EntityKeyword,
    description: Option<DescriptionValue>,
) -> String {
    let description = description_paragraph(description);
    format!("{keyword} **{name}**{description}")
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

pub(crate) fn ast_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, &ParsedIsoLiteral, LiteralSpan)> {
    let (literal_id, cursor) = iso_literal_at_lsp_position(db, client, path, position)?;
    (
        literal_id,
        parsed_iso_literal_by_id(db, literal_id)?,
        cursor,
    )
        .wrap_some()
}

pub(crate) fn file_span_of_literal_span<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    span: LiteralSpan,
) -> Option<FileSpan> {
    let literal = document_iso_literal(db, literal_id).as_ref()?;
    span.in_file(literal.iso_literal_start_index).wrap_some()
}

/// Returns the literal whose interior contains `position`, and the span of the
/// char under `position`.
pub(crate) fn iso_literal_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, LiteralSpan)> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    iso_literal_at_file_offset(db, client, path, offset)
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
    use crate::test_profile::{TestProfile, source_path};
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{ClientId, IsographDb, LiteralId, LiteralSpan};
    use lsp_types::Position;
    use prelude::Postfix;
    use span::Span;

    use super::{ast_at_lsp_position, hover_for_position, iso_literal_at_lsp_position};

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn db_with(contents: &str) -> (IsographDb<TestProfile>, RelativePathToSourceFile) {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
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
        iso_literal_at_lsp_position(db, client(), path, position)
            .map(|(literal_id, LiteralSpan(span))| (literal_id, span))
    }

    fn index(path: RelativePathToSourceFile, index: usize) -> LiteralId {
        LiteralId {
            client: client(),
            path,
            index,
        }
    }

    fn column_of(contents: &str, needle: &str) -> u32 {
        contents
            .find(needle)
            .expect("the fixture contains the needle") as u32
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

    fn utf16_column_of(contents: &str, needle: &str, nth: usize) -> u32 {
        let (byte, _) = contents
            .match_indices(needle)
            .nth(nth)
            .expect("the fixture contains the needle");
        contents[..byte].encode_utf16().count() as u32
    }

    #[test]
    fn no_file_is_none() {
        let db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert_eq!(literal_at(&db, path, at(0, 0)), None);
        assert_eq!(ast_at_lsp_position(&db, client(), path, at(0, 0)), None);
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
        assert_eq!(
            ast_at_lsp_position(&db, client(), path, at(0, closing)),
            None
        );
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
        let contents = "iso(`field Pet.fullName { id }`) iso(`fn() => HomeRoute`)";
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
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("README.md");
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
            let (literal_id, _) = iso_literal_at_lsp_position(&db, client, path, position)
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
            let x = utf16_column_of(contents.reference(), "x", 0);
            assert_eq!(
                hover_range(db.reference(), path, at(0, x)),
                char_range(0, x, x + 1),
                "after {prefix:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_a_numeric_argument_is_the_character_under_the_cursor() {
        let contents = "iso(`field Pet.fullName @foo(123, qux) { id }`)";
        let (db, path) = db_with(contents);
        let character = utf16_column_of(contents, "2", 0);
        assert_eq!(
            hover_range(db.reference(), path, at(0, character)),
            char_range(0, character, character + 1)
        );
    }

    #[test]
    fn hover_range_on_a_multi_byte_char_in_a_string_literal_spans_its_utf16_units() {
        let contents = "iso(`field Pet.fullName @foo(\"é😀\") { id }`)";
        let (db, path) = db_with(contents);
        let e_acute = utf16_column_of(contents, "é", 0);
        let emoji = utf16_column_of(contents, "😀", 0);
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
    fn hover_outside_the_literal_is_none() {
        let contents = "iso(`fn() => HomeRoute`)";
        let (db, path) = db_with(contents);
        let closing = contents
            .rfind('`')
            .expect("the fixture has a closing backtick") as u32;
        assert_eq!(
            hover_for_position(db.reference(), client(), path, at(0, 0), |_| None),
            None
        );
        assert_eq!(
            hover_for_position(db.reference(), client(), path, at(0, closing), |_| None),
            None
        );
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
