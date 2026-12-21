use std::fmt::Display;

use common_lang_types::{
    DescriptionValue, EntityName, RelativePathToSourceFile, SelectableName, TypeParameterName,
    ValueKeyName, VariantName,
};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, EntityKeyword, EntityMember, FileSpan,
    IsographDb, LiteralSpan, MemberType, ParentKeyKind, Selectable, SelectionDetails,
    document_language, entity_named, entrypoint_hover, field_header, field_target,
    field_type_parameters, member_type, parse_error_in, selectable_for_selectable_name_path,
    selectable_named, selection_hover, target_detail_of_declaration, variable_for_path,
};
use isograph_parser::{
    EntityDeclaration, IsographResolutionNode, ParsedIsoLiteral, SelectableNameWrapperParent,
    SelectableNameWrapperPath, ValueKeyNameWrapperParent, VariantNameWrapperParent,
    canonical_header, items_that_parsed, resolve_offset,
};
use prelude::Postfix;

use crate::entity_or_selectable::{key_member, variant_member};
use crate::line_index::{byte_offset_at_lsp_position, iso_literal_line_index};
use crate::markdown::{
    DocumentIsoLiteral, LiteralId, document_iso_literal, document_iso_literals,
    parsed_iso_literal_by_id,
};

/// The range of the hover is the char under `position`.
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Hover> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    let node = resolve_offset(parsed, cursor.0)?;
    let value = hover_markdown(db, literal_id, parsed, node)?;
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
    parsed: &ParsedIsoLiteral,
    node: IsographResolutionNode<'_>,
) -> Option<String> {
    let LiteralId { client, path, .. } = literal_id;
    let written = |declaration: &EntityDeclaration| {
        if matches!(
            document_language(db, client, path),
            DocumentLanguage::Markdown
        ) {
            return None;
        }
        if let Some(Ok(parameters)) = declaration.type_parameters.as_ref()
            && parse_error_in(parameters.location, parsed.errors.as_slice()).is_some()
        {
            return None;
        }
        let literal = document_iso_literal(db, literal_id).as_ref()?;
        (literal, written_parent(literal, declaration)?).wrap_some()
    };
    if let IsographResolutionNode::ValueKeyNameWrapper(name) = node.reference()
        && let ValueKeyNameWrapperParent::RecordKeyDeclaration(key) = name.parent.reference()
    {
        if let Some(hover) = member_hover(db, client, key_member(name)) {
            return hover.wrap_some();
        }

        if parse_error_in(key.inner.type_.location, parsed.errors.as_slice()).is_some() {
            return None;
        }
        let (literal, parent) = written(key.parent.parent.parent.inner)?;
        let ty = literal
            .iso_literal_text
            .get(key.inner.type_.location.as_usize_range())?;
        return key_hover_markdown(name.inner.0, parent, ty).wrap_some();
    }
    if let IsographResolutionNode::VariantNameWrapper(name) = node.reference()
        && let VariantNameWrapperParent::Declaration(variant) = name.parent.reference()
    {
        if let Some(hover) = member_hover(db, client, variant_member(name)) {
            return hover.wrap_some();
        }
        let (literal, parent) = written(variant.parent.parent.parent.inner)?;
        let payload = match variant.inner.payload.as_ref() {
            Some(wrapped) => {
                if parse_error_in(wrapped.location, parsed.errors.as_slice()).is_some() {
                    return None;
                }
                let [only] = wrapped.item.0.as_slice() else {
                    return None;
                };
                let slot = only.item.as_ref().ok()?;
                if slot.extra.is_some() {
                    return None;
                }
                literal
                    .iso_literal_text
                    .get(slot.item.item.0.location.as_usize_range())?
                    .wrap_some()
            }
            None => None,
        };
        return variant_hover_markdown(name.inner.0, parent, payload).wrap_some();
    }
    match node.reference() {
        IsographResolutionNode::SelectableNameWrapper(name) => {
            selectable_name_hover(db, client, parsed, name)
        }
        IsographResolutionNode::SelectionNameWrapper(name) => {
            let (selectable, details) = selection_hover(db, client, name.parent.reference())?;
            field_hover_markdown(db, client, selectable, details).wrap_some()
        }
        IsographResolutionNode::EntityNameWrapper(name) => {
            if let Some(parameter) = isograph_compiler::type_parameter_for_path(name) {
                return type_parameter_hover_markdown(parameter.item.0).wrap_some();
            }
            let entity = entity_named(db, client, name.inner.0).as_ref().ok()?;
            entity_hover_markdown(entity.name, entity.keyword, entity.description).wrap_some()
        }
        IsographResolutionNode::ValueKeyNameWrapper(name) => {
            member_hover(db, client, key_member(name))
        }
        IsographResolutionNode::VariantNameWrapper(name) => {
            member_hover(db, client, variant_member(name))
        }
        IsographResolutionNode::VariableNameWrapper(name) => {
            let parameter = variable_for_path(name)?;
            let span = parameter.type_.location;
            if parse_error_in(span, parsed.errors.as_slice()).is_some() {
                return None;
            }
            let literal = document_iso_literal(db, literal_id).as_ref()?;
            let ty = literal.iso_literal_text.get(span.as_usize_range())?;
            format!("`{}: {ty}`", name.inner.0).wrap_some()
        }
        IsographResolutionNode::TypeParameterNameWrapper(name) => {
            type_parameter_hover_markdown(name.inner.0).wrap_some()
        }
        IsographResolutionNode::StringLiteralValueWrapper(_) => "`String`".to_owned().wrap_some(),
        IsographResolutionNode::NumberValue(_) => "`Number`".to_owned().wrap_some(),
        IsographResolutionNode::BooleanValue(_) => "`Boolean`".to_owned().wrap_some(),
        IsographResolutionNode::IsographDirectiveNameWrapper(name) => match name.inner.0.lookup() {
            "disposable" => "Only field declarations accept `@disposable`. It takes no arguments. The field returns a value and a cleanup function."
                .to_owned()
                .wrap_some(),
            _ => None,
        },
        IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::EntrypointDeclaration(_)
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
        | IsographResolutionNode::Selection(_)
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

fn type_parameter_hover_markdown(name: TypeParameterName) -> String {
    format!("type parameter **{name}**")
}

fn selectable_name_hover<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    name: &SelectableNameWrapperPath<'_>,
) -> Option<String> {
    let field = match name.parent.reference() {
        SelectableNameWrapperParent::SelectableDeclaration(declaration) => declaration.inner,
        SelectableNameWrapperParent::EntrypointDeclaration(entrypoint) => {
            let (selectable, details) = entrypoint_hover(db, client, entrypoint.inner)?;
            return field_hover_markdown(db, client, selectable, details).wrap_some();
        }
    };
    if let Ok(key) = selectable_for_selectable_name_path(db, client, name)
        && let Ok(selectable) = selectable_named(db, client, key)
    {
        return field_hover_markdown(db, client, selectable, None).wrap_some();
    }
    let target = target_detail_of_declaration(db, client, field, parsed.errors.as_slice());
    let description = field.description.map(|description| description.item.0);
    if field.parent_type.item.arguments.is_some()
        || field.parent_type_parameters.is_some()
        || field.type_parameters.is_some()
    {
        let own = field
            .type_parameters
            .iter()
            .flatten()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .map(|parameter| parameter.item.0);
        return generic_field_hover_markdown(
            canonical_header(field).as_str(),
            own,
            target,
            description,
        )
        .wrap_some();
    }
    selectable_hover_markdown(
        field.parent_name().item.0,
        name.inner.0,
        target,
        description,
    )
    .wrap_some()
}

fn member_hover<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<String> {
    let (parent, ty) = member_type(db, client, member).as_ref()?;
    match ty {
        MemberType::Key((key, ty)) => key_hover_markdown(key.dereference(), parent, ty),
        MemberType::Variant((name, payload)) => {
            variant_hover_markdown(name.dereference(), parent, payload.as_ref())
        }
    }
    .wrap_some()
}

fn written_parent<'a>(
    literal: &'a DocumentIsoLiteral,
    declaration: &EntityDeclaration,
) -> Option<&'a str> {
    let name = declaration.name.location.as_usize_range();
    let end = match declaration.type_parameters.as_ref() {
        Some(parameters) => parameters.as_ref().ok()?.location.as_usize_range().end,
        None => name.end,
    };
    literal.iso_literal_text.get(name.start..end)
}

fn key_hover_markdown(key: ValueKeyName, parent: impl Display, ty: impl Display) -> String {
    format!("key **{key}** of `{parent}`, of type `{ty}`")
}

fn variant_hover_markdown(
    name: VariantName,
    parent: impl Display,
    payload: Option<impl Display>,
) -> String {
    match payload {
        Some(ty) => format!("variant **{name}** of `{parent}`, with a payload of type `{ty}`"),
        None => format!("variant **{name}** of `{parent}`"),
    }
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
    let mut text = if let Some(parameters) = parameters
        && (matches!(key.parent().kind(), ParentKeyKind::Specific(_))
            || (details.is_none() && (!parameters.parent.is_empty() || !parameters.own.is_empty())))
        && let Ok(header) = field_header(db, client, key)
    {
        generic_field_hover_markdown(
            header,
            parameters.own.iter().copied(),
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
    if let (Some(parameters), Some(details)) = (parameters, details) {
        parameters
            .parent
            .iter()
            .chain(parameters.own.iter())
            .zip(details.type_arguments)
            .for_each(|(name, argument)| {
                text.push_str(format!("\n\n`{name}` is `{argument}`").as_str())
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
    let description = description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    format!("{keyword} **{name}**{description}")
}

fn generic_field_hover_markdown(
    header: &str,
    own: impl Iterator<Item = TypeParameterName>,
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
    let target = target
        .map(|target| format!(" to {target}"))
        .unwrap_or_default();
    let description = description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    format!("`{header}{own}{target}`{description}")
}

fn selectable_hover_markdown(
    parent: EntityName,
    name: SelectableName,
    target: Option<String>,
    description: Option<DescriptionValue>,
) -> String {
    let description = description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    let target = target
        .map(|target| format!(": **{target}**"))
        .unwrap_or_default();
    format!("field **{parent}.{name}**{target}{description}")
}

pub(crate) fn resolved_position_at_lsp_position<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, IsographResolutionNode<'db>, LiteralSpan)> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    (literal_id, resolve_offset(parsed, cursor.0)?, cursor).wrap_some()
}

fn ast_at_lsp_position<TProfile: CompilationProfile>(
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
    use crate::test_profile::{SOURCE_FILE, TestProfile};
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{ClientId, IsographDb, LiteralSpan};
    use lsp_types::Position;
    use prelude::Postfix;
    use span::Span;

    use crate::markdown::LiteralId;

    use super::{ast_at_lsp_position, hover_for_position, iso_literal_at_lsp_position};

    fn client() -> ClientId {
        ClientId(1)
    }

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn db_with(contents: &str) -> (IsographDb<TestProfile>, RelativePathToSourceFile) {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, contents.to_owned());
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
    ) -> Option<Option<lsp_types::Range>> {
        hover_for_position(db, client(), path, position).map(|hover| hover.range)
    }

    fn char_range(line: u32, start: u32, end: u32) -> Option<Option<lsp_types::Range>> {
        lsp_types::Range {
            start: at(line, start),
            end: at(line, end),
        }
        .wrap_some()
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
    fn one_line_entrypoint_is_index_zero_from_the_first_to_the_last_interior_byte() {
        let contents = "iso(`entrypoint Query.HomeRoute`)";
        let (db, path) = db_with(contents);
        let interior = "entrypoint Query.HomeRoute";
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
        let contents = "iso(`entrypoint Query.HomeRoute`)";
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
    fn incomplete_entrypoint_has_parse_errors() {
        let contents = "iso(`entrypoint`)";
        let (db, path) = db_with(contents);
        let (_, parsed, _) = ast_at_lsp_position(
            &db,
            client(),
            path,
            at(0, column_of(contents, "entrypoint")),
        )
        .expect("the interior is inside the literal");
        assert!(!parsed.errors.is_empty());
    }

    #[test]
    fn multiline_literal_is_found_on_its_interior_line() {
        let (db, path) = db_with("iso(`\nentrypoint Query.HomeRoute\n`)");
        assert_eq!(
            literal_at(&db, path, at(1, 0)),
            (index(path, 0), Span::new(1, 2)).wrap_some()
        );
        assert_eq!(literal_at(&db, path, at(0, 0)), None);
        assert_eq!(literal_at(&db, path, at(2, 0)), None);
    }

    #[test]
    fn two_literals_on_one_line_are_index_zero_and_one() {
        let contents = "iso(`field Pet.fullName { id }`) iso(`entrypoint Query.HomeRoute`)";
        let (db, path) = db_with(contents);
        assert_eq!(
            literal_at(&db, path, at(0, column_of(contents, "field")))
                .map(|(literal_id, _)| literal_id),
            index(path, 0).wrap_some()
        );
        assert_eq!(
            literal_at(&db, path, at(0, column_of(contents, "entrypoint")))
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
        let contents = "iso(`entrypoint Query.HomeRoute`)";
        let (mut db, path) = db_with(contents);
        let character = column_of(contents, "entrypoint");
        let before = literal_at(&db, path, at(0, character));
        db.insert_disk_file(path, SOURCE_FILE, "const x = 1;\n".to_owned() + contents);
        assert_eq!(literal_at(&db, path, at(1, character)), before);
        assert_eq!(literal_at(&db, path, at(0, character)), None);
    }

    #[test]
    fn lengthening_an_earlier_line_keeps_the_literal_at_the_position() {
        let (mut db, path) = db_with("const x = 1;\niso(`entrypoint Query.HomeRoute`)");
        let before = literal_at(&db, path, at(1, 5));
        assert_eq!(before, (index(path, 0), Span::new(0, 1)).wrap_some());
        db.insert_disk_file(
            path,
            SOURCE_FILE,
            "const x = 1; const y = 2;\niso(`entrypoint Query.HomeRoute`)".to_owned(),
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
            isograph_compiler::FileMembership {
                source_file: isograph_compiler::IncludeFile::Skip,
            },
            isograph_compiler::DocumentLanguage::Markdown,
            "Prose iso(`entrypoint Query.B`)\n\n```ts\niso(`entrypoint Query.A`)\n```\n\nMore iso(`entrypoint Query.C`)\n"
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
        let (mut db, path) = db_with("iso(`entrypoint Query.Disk`)");
        db.set_editor_buffer(
            client(),
            path,
            SOURCE_FILE,
            "iso(`entrypoint Query.Buffer`)".to_owned(),
        );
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
        assert_eq!(text_for(client()), "entrypoint Query.Buffer");
        assert_eq!(text_for(ClientId(2)), "entrypoint Query.Disk");
    }

    #[test]
    fn hover_range_on_the_first_and_last_characters_of_a_field_name() {
        let contents = "iso(`field Query.fullName`)";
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
            let contents = format!("{prefix}iso(`field Query.x`)");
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
        let (db, path) = db_with("iso(`\nfield Query.fullName\n`)");
        assert_eq!(
            hover_range(db.reference(), path, at(1, 16)),
            char_range(1, 16, 17)
        );
    }

    #[test]
    fn hover_outside_the_literal_is_none() {
        let contents = "iso(`entrypoint Query.HomeRoute`)";
        let (db, path) = db_with(contents);
        let closing = contents
            .rfind('`')
            .expect("the fixture has a closing backtick") as u32;
        assert_eq!(hover_range(&db, path, at(0, 0)), None);
        assert_eq!(hover_range(&db, path, at(0, closing)), None);
    }
}
