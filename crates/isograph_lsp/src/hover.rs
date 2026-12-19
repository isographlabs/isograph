use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use iso_types::{Declarations, Payload, RecordKey, Shape, VariantName};
use isograph_compiler::{
    ClientId, CompilationProfile, Entity, EntityMember, FileSpan, IsographDb, LiteralSpan,
    MemberName, Selectable, declared_iso_field, iso_declarations, iso_entity_name,
};
use isograph_parser::{IsographResolutionNode, ParsedIsoLiteral, resolve_offset};
use prelude::Postfix;

use crate::entity_or_selectable::{
    EntityOrSelectable, SelectedField, entity_or_selectable_of_node,
};
use crate::line_index::{byte_offset_at_lsp_position, iso_literal_line_index};
use crate::markdown::{
    LiteralId, document_iso_literal, document_iso_literals, parsed_iso_literal_by_id,
};

/// The range of the hover is the char under `position`.
pub fn hover_for_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Hover> {
    let (literal_id, node, cursor) = resolved_position_at_lsp_position(db, client, path, position)?;
    let value = hover_markdown(db, client, literal_id, node)?;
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

/// Returns `None` for a schema name whose lookup fails.
fn hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    node: IsographResolutionNode<'_>,
) -> Option<String> {
    match entity_or_selectable_of_node(db, client, literal_id, node.reference()) {
        Some(lookup) => lookup
            .ok()
            .and_then(|item| entity_or_selectable_hover_markdown(db, client, item.reference())),
        None => node.to_string().wrap_some(),
    }
}

/// `None` for a type parameter, and for a variant or a key that its
/// entity, when the entity has no error, does not declare.
fn entity_or_selectable_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &EntityOrSelectable,
) -> Option<String> {
    match item {
        EntityOrSelectable::Entity(entity) => entity_hover_markdown(entity).wrap_some(),
        EntityOrSelectable::Selectable(selectable) => {
            selectable_hover_markdown(selectable).wrap_some()
        }
        EntityOrSelectable::Selection(selected) => {
            selection_hover_markdown(db, client, selected).wrap_some()
        }
        EntityOrSelectable::BuiltIn(name) => format!("built-in type `{name}`").wrap_some(),
        EntityOrSelectable::TypeParameter(_) => None,
        EntityOrSelectable::Member(member) => member_hover_markdown(
            iso_declarations(db, client)
                .validated
                .declarations
                .reference(),
            member.dereference(),
        ),
    }
}

/// `variant **Some** of `Option<T>`, with a payload of type `T``, or
/// `key **from** of `Range`, of type `Number``.
fn member_hover_markdown(declarations: &Declarations, member: EntityMember) -> Option<String> {
    let entity = declarations.entity(iso_entity_name(member.entity).reference())?;
    let declared = format!(
        "{}{}",
        member.entity,
        match entity.type_parameters() {
            [] => String::new(),
            parameters => format!(
                "<{}>",
                parameters
                    .iter()
                    .map(|parameter| parameter.0.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    );
    match (entity.shape(), member.member) {
        (Shape::Enum(variants), MemberName::Variant(variant)) => {
            let payload = variants
                .get(VariantName(variant.lookup().to_owned()).reference())?
                .as_ref()
                .map(|payload| format!(", with a payload of type `{payload}`"))
                .unwrap_or_default();
            format!("variant **{variant}** of `{declared}`{payload}").wrap_some()
        }
        (Shape::Payload(Payload::Record(keys)), MemberName::Key(key)) => {
            let type_ = keys.get(RecordKey(key.lookup().to_owned()).reference())?;
            format!("key **{key}** of `{declared}`, of type `{type_}`").wrap_some()
        }
        (Shape::Enum(_), MemberName::Key(_))
        | (Shape::Payload(_) | Shape::Opaque, MemberName::Variant(_))
        | (Shape::Payload(Payload::Wrapper(_)) | Shape::Opaque, MemberName::Key(_)) => None,
    }
}

fn entity_hover_markdown(entity: &Entity) -> String {
    format!("entity **{}**", entity.name)
}

fn selectable_hover_markdown(selectable: &Selectable) -> String {
    let description = selectable
        .description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    let target = selectable
        .target_entity()
        .map(|target| format!(": **{target}**"))
        .unwrap_or_default();
    format!(
        "field **{}.{}**{target}{description}",
        selectable.parent_entity, selectable.name
    )
}

/// `field **Page.first**: **Option<Number>**`, the record type under the
/// selection in place of the type after `to`, then the type argument of
/// each type parameter of the field.
fn selection_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: &SelectedField,
) -> String {
    let selectable = selected.selectable.reference();
    let resolved = selected.resolution.resolved.reference();
    let record = resolved
        .record
        .as_ref()
        .map(|record| format!(": **{record}**"))
        .unwrap_or_default();
    let type_arguments = declared_iso_field(db, client, selected.resolution.field)
        .ok()
        .map(|field| {
            field
                .parent_type_parameters()
                .iter()
                .chain(field.type_parameters())
                .zip(resolved.type_arguments.iter())
                .map(|(parameter, argument)| format!("`{parameter}` is `{argument}`"))
                .collect::<Vec<_>>()
        })
        .filter(|type_arguments| !type_arguments.is_empty())
        .map(|type_arguments| format!("\n\n{}", type_arguments.join(", ")))
        .unwrap_or_default();
    let description = selectable
        .description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    format!(
        "field **{}.{}**{record}{type_arguments}{description}",
        selectable.parent_entity, selectable.name
    )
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
    use crate::test_profile::TestProfile;
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{ClientId, FileSpan, IsographDb, LiteralSpan, parsed_iso_literal};
    use lsp_types::Position;
    use prelude::Postfix;
    use span::Span;

    use crate::markdown::LiteralId;

    use super::{
        ast_at_lsp_position, entity_hover_markdown, hover_for_position,
        iso_literal_at_lsp_position, selectable_hover_markdown,
    };

    const SOURCE_FILE: isograph_compiler::FileMembership = isograph_compiler::FileMembership {
        source_file: isograph_compiler::IncludeFile::Include,
    };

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
        let (_, parsed, _) = ast_at_lsp_position(&db, client(), path, at(0, start))
            .expect("the interior is inside the literal");
        assert_eq!(parsed, parsed_iso_literal(&db, interior.to_owned()));
        assert!(parsed.errors.is_empty());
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
    fn the_same_text_in_two_files_is_the_same_parse() {
        let contents = "iso(`entrypoint Query.HomeRoute`)";
        let mut db = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        db.insert_disk_file(a, SOURCE_FILE, contents.to_owned());
        db.insert_disk_file(b, SOURCE_FILE, contents.to_owned());
        let position = at(0, column_of(contents, "entrypoint"));
        let (_, in_a, _) =
            ast_at_lsp_position(&db, client(), a, position).expect("file a has the literal");
        let (_, in_b, _) =
            ast_at_lsp_position(&db, client(), b, position).expect("file b has the literal");
        assert_eq!(in_a, in_b);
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
    fn hover_range_is_the_first_and_the_last_interior_char() {
        let contents = "iso(`field Query.x{id}`)";
        let (db, path) = db_with(contents);
        let start = column_of(contents, "field");
        let last = column_of(contents, "`)") - 1;
        assert_eq!(
            hover_range(&db, path, at(0, start)),
            char_range(0, start, start + 1)
        );
        assert_eq!(
            hover_range(&db, path, at(0, last)),
            char_range(0, last, last + 1)
        );
    }

    #[test]
    fn hover_range_after_a_wide_char_on_the_line_is_in_utf16_columns() {
        for prefix in ["const s = \"😀\"; ", "const s = \"é\"; "] {
            let contents = format!("{prefix}iso(`entrypoint Query.A`)");
            let (db, path) = db_with(&contents);
            let dot = utf16_column_of(&contents, ".", 0);
            assert_eq!(
                hover_range(&db, path, at(0, dot)),
                char_range(0, dot, dot + 1),
                "after {prefix:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_an_argument_comma_is_that_char() {
        let contents = "iso(`field Pet.fullName @foo(123, qux) { id }`)";
        let (db, path) = db_with(contents);
        let character = utf16_column_of(contents, ",", 0);
        assert_eq!(
            hover_range(&db, path, at(0, character)),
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
        let (db, path) = db_with("iso(`\nentrypoint Query.HomeRoute\n`)");
        assert_eq!(hover_range(&db, path, at(1, 16)), char_range(1, 16, 17));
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

    fn definition() -> isograph_compiler::DefinitionLocation {
        isograph_compiler::DefinitionLocation {
            path: intern_path("src/Pet.ts"),
            span: FileSpan(Span::new(0, 3)),
        }
    }

    /// `field Pet.owner`, declared with `to {target}` and the description
    /// when they are `Some`.
    fn pet_owner(target: Option<&str>, description: Option<&str>) -> isograph_compiler::Selectable {
        let to = target
            .map(|target| format!(" to {target}"))
            .unwrap_or_default();
        let description = description
            .map(|description| format!(" \"{description}\""))
            .unwrap_or_default();
        let (db, _) = db_with(
            format!("iso(`entity Pet`) iso(`entity User`) iso(`field Pet.owner{to}{description}`)")
                .as_str(),
        );
        isograph_compiler::selectable_named(
            &db,
            ClientId(1),
            isograph_compiler::SelectableKey {
                entity: isograph_compiler::FieldOwner::Entity("Pet".intern().to()),
                selectable: "owner".intern().to(),
                parent: isograph_compiler::ParentPattern::General,
            },
        )
        .clone()
        .expect("the fixture declares Pet.owner")
    }

    #[test]
    fn entity_hover_names_the_entity() {
        let entity = isograph_compiler::Entity {
            name: "Pet".intern().to(),
            definition: definition(),
        };
        assert_eq!(entity_hover_markdown(entity.reference()), "entity **Pet**");
    }

    #[test]
    fn selectable_hover_names_parent_name_and_target_then_the_description() {
        assert_eq!(
            selectable_hover_markdown(
                pet_owner("User".wrap_some(), "The owner".wrap_some()).reference()
            ),
            "field **Pet.owner**: **User**\n\nThe owner"
        );
        assert_eq!(
            selectable_hover_markdown(pet_owner("User".wrap_some(), None).reference()),
            "field **Pet.owner**: **User**"
        );
    }

    #[test]
    fn selectable_hover_of_a_field_without_a_target_names_no_target() {
        assert_eq!(
            selectable_hover_markdown(pet_owner(None, "The owner".wrap_some()).reference()),
            "field **Pet.owner**\n\nThe owner"
        );
        assert_eq!(
            selectable_hover_markdown(pet_owner(None, None).reference()),
            "field **Pet.owner**"
        );
    }
}
