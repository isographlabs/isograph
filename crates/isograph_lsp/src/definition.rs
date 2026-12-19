use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{ClientId, CompilationProfile, DefinitionLocation, IsographDb};
use prelude::Postfix;

use crate::entity_or_selectable::entity_or_selectable_of_node;
use crate::hover::resolved_position_at_lsp_position;

pub fn definition_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Vec<DefinitionLocation> {
    resolved_position_at_lsp_position(db, client, path, position)
        .and_then(|(literal_id, node, _)| {
            entity_or_selectable_of_node(db, client, literal_id, node.reference())?
                .ok()
                .map(|item| item.definitions(db, client, literal_id))
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        DescriptionValue, Diagnostic, EntityName, RelativePathToSourceFile, SelectableName,
    };
    use intern::string_key::Intern;
    use isograph_compiler::{
        ClientId, DefinitionLocation, FieldOwner, FileMembership, FileSpan, IncludeFile,
        IsographDb, ParentPattern, SelectableKey, entity_named, selectable_named,
        selectable_target,
    };
    use lsp_types::Position;
    use prelude::{ErrClone, Postfix};
    use span::Span;

    use super::definition_at_lsp_position;
    use crate::hover_for_position;
    use crate::test_profile::TestProfile;

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };
    const NEITHER_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Skip,
    };

    const PET: &str = "iso(`entity Pet`)";
    const FULL_NAME: &str = "iso(`field Pet.fullName { id }`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn entity(s: &str) -> EntityName {
        s.intern().to()
    }

    fn key(entity_name: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: FieldOwner::Entity(entity(entity_name)),
            selectable: selectable.intern().to::<SelectableName>(),
            parent: ParentPattern::General,
        }
    }

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (file, contents) in files {
            db.insert_disk_file(path(file), SOURCE_FILE, contents.dereference().to_owned());
        }
        db
    }

    fn position_of(contents: &str, needle: &str) -> Position {
        Position::new(
            0,
            contents
                .find(needle)
                .expect("the fixture contains the needle") as u32,
        )
    }

    fn hover_text(db: &IsographDb<TestProfile>, file: &str, position: Position) -> Option<String> {
        hover_for_position(db, client(), path(file), position).map(|hover| match hover.contents {
            lsp_types::HoverContents::Markup(markup) => markup.value,
            contents => panic!("expected markup contents, got {contents:?}"),
        })
    }

    fn definition(
        db: &IsographDb<TestProfile>,
        file: &str,
        position: Position,
    ) -> Vec<DefinitionLocation> {
        definition_at_lsp_position(db, client(), path(file), position)
    }

    fn located(file: &str, contents: &str, needle: &str) -> DefinitionLocation {
        let start = contents
            .find(needle)
            .expect("the fixture contains the needle");
        DefinitionLocation {
            path: path(file),
            span: FileSpan(Span::from_usize(start, start + needle.len())),
        }
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message.to_owned(), None)
    }

    #[test]
    fn a_selection_resolves_to_a_field_declared_in_another_file() {
        let selecting = "iso(`field Pet.x { fullName }`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/fullName.ts", FULL_NAME),
            ("src/x.ts", selecting),
        ]);
        let at = position_of(selecting, "fullName");
        assert_eq!(
            hover_text(&db, "src/x.ts", at),
            "field **Pet.fullName**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", at),
            located("src/fullName.ts", FULL_NAME, "fullName").wrap_vec()
        );
        let pet = position_of(selecting, "Pet");
        assert_eq!(
            hover_text(&db, "src/x.ts", pet),
            "entity **Pet**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", pet),
            located("src/Pet.ts", PET, "Pet").wrap_vec()
        );
    }

    #[test]
    fn a_selection_leads_to_the_field_whose_parent_its_record_matches() {
        let cursor = "iso(`field Option<Cursor>.after`)";
        let range = "iso(`field Option<Range>.after`)";
        let selecting = "iso(`field Root.Page { range { after } }`)";
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`entity Root`) iso(`struct Cursor(String)`) iso(`struct Range { from: Number }`) iso(`field Root.range to Option<Range>`)",
            ),
            ("src/cursor.ts", cursor),
            ("src/range.ts", range),
            ("src/x.ts", selecting),
        ]);
        assert_eq!(
            definition(&db, "src/x.ts", position_of(selecting, "after")),
            located("src/range.ts", range, "after").wrap_vec()
        );
    }

    #[test]
    fn hover_on_a_selection_shows_its_record_type_and_its_type_arguments() {
        let selecting = "iso(`field Root.Page { page { first<String> } }`)";
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`entity Root`) iso(`struct Page<T> { items: Array<T> }`) iso(`field Root.page to Page<Number>`) iso(`field<T> Page<T>.first<U>(fallback: U) to Option<T>`)",
            ),
            ("src/x.ts", selecting),
        ]);
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "first")),
            "field **Page.first**: **Option<Number>**\n\n`T` is `Number`, `U` is `String`"
                .to_owned()
                .wrap_some()
        );
    }

    #[test]
    fn a_nested_selection_selects_on_the_target_of_its_parent() {
        let selecting = "iso(`field Pet.x { owner { fullName } }`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/fullName.ts", FULL_NAME),
            ("src/owner.ts", OWNER),
            ("src/x.ts", selecting),
        ]);
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "fullName")),
            "field **Pet.fullName**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", position_of(selecting, "fullName")),
            located("src/fullName.ts", FULL_NAME, "fullName").wrap_vec()
        );
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "owner")),
            "field **Pet.owner**: **Pet**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", position_of(selecting, "owner")),
            located("src/owner.ts", OWNER, "owner").wrap_vec()
        );
    }

    fn owner_target(contents: &str) -> Option<EntityName> {
        let db = db_with(&[("src/Pet.ts", PET), ("src/owner.ts", contents)]);
        selectable_named(&db, client(), key("Pet", "owner"))
            .clone_err()
            .expect("the fixture declares Pet.owner once")
            .target_entity()
    }

    #[test]
    fn the_target_is_the_entity_after_to_and_a_field_without_to_has_none() {
        assert_eq!(
            owner_target("iso(`field Pet.owner to Pet { id }`)"),
            entity("Pet").wrap_some()
        );
        assert_eq!(owner_target("iso(`field Pet.owner { id }`)"), None);
    }

    #[test]
    fn the_description_of_a_declaration_is_the_selectables() {
        let db = db_with(&[
            ("src/Pet.ts", PET),
            (
                "src/owner.ts",
                "iso(`field Pet.owner \"The owner\" { id }`)",
            ),
        ]);
        assert_eq!(
            selectable_named(&db, client(), key("Pet", "owner"))
                .clone_err()
                .map(|owner| owner.description),
            "The owner"
                .intern()
                .to::<DescriptionValue>()
                .wrap_some()
                .wrap_ok()
        );
    }

    #[test]
    fn a_selection_set_under_a_field_without_a_target_resolves_nothing() {
        let plain = "iso(`field Pet.plain { id }`)";
        let selecting = "iso(`field Pet.x { plain { id } }`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/plain.ts", plain),
            ("src/x.ts", selecting),
        ]);
        let id = position_of(selecting, "id");
        assert_eq!(hover_text(&db, "src/x.ts", id), None);
        assert_eq!(definition(&db, "src/x.ts", id), vec![]);
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "plain")),
            "field **Pet.plain**".to_owned().wrap_some()
        );
        let plain_selectable = selectable_named(&db, client(), key("Pet", "plain"))
            .clone_err()
            .expect("the fixture declares Pet.plain once");
        assert_eq!(
            selectable_target(plain_selectable),
            error("Field `Pet.plain` has no target to select into.").wrap_err()
        );
    }

    #[test]
    fn a_duplicated_entity_resolves_to_its_first_definition() {
        let selecting = "iso(`field Pet.x { id }`)";
        let twice = "iso(`entity Pet`) iso(`entity Pet`)";
        let second_in_twice = DefinitionLocation {
            path: path("src/Pet.ts"),
            span: FileSpan(Span::from_usize(
                twice.rfind("Pet").expect("the fixture names Pet twice"),
                twice.len() - 2,
            )),
        };
        for (files, definitions) in [
            (
                vec![
                    ("src/Pet2.ts", PET),
                    ("src/x.ts", selecting),
                    ("src/Pet.ts", PET),
                ],
                vec![
                    located("src/Pet.ts", PET, "Pet"),
                    located("src/Pet2.ts", PET, "Pet"),
                ],
            ),
            (
                vec![("src/Pet.ts", twice), ("src/x.ts", selecting)],
                vec![located("src/Pet.ts", twice, "Pet"), second_in_twice],
            ),
        ] {
            let db = db_with(&files);
            let pet = position_of(selecting, "Pet");
            assert_eq!(
                hover_text(&db, "src/x.ts", pet),
                "entity **Pet**".to_owned().wrap_some(),
                "{files:?}"
            );
            assert_eq!(definition(&db, "src/x.ts", pet), definitions, "{files:?}");
            assert_eq!(
                entity_named(&db, client(), entity("Pet"))
                    .clone_err()
                    .map(|entity| entity.definition),
                definitions[0].wrap_ok()
            );
        }
    }

    #[test]
    fn a_duplicated_field_resolves_to_its_first_definition() {
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/b.ts", FULL_NAME),
            ("src/a.ts", FULL_NAME),
        ]);
        assert_eq!(
            selectable_named(&db, client(), key("Pet", "fullName"))
                .clone_err()
                .map(|selectable| selectable.definition),
            located("src/a.ts", FULL_NAME, "fullName").wrap_ok()
        );
    }

    #[test]
    fn missing_declarations_are_not_defined_errors() {
        let db = db_with(&[]);
        assert_eq!(
            entity_named(&db, client(), entity("Pet")).clone_err(),
            error("Entity `Pet` is not defined.").wrap_err()
        );
        assert_eq!(
            selectable_named(&db, client(), key("Pet", "x")).clone_err(),
            error("Field `Pet.x` is not defined.").wrap_err()
        );
    }

    #[test]
    fn a_broken_literal_elsewhere_does_not_change_a_lookup() {
        let selecting = "iso(`field Pet.x { fullName }`)";
        let files = [
            ("src/Pet.ts", PET),
            ("src/fullName.ts", FULL_NAME),
            ("src/x.ts", selecting),
        ];
        let clean = db_with(&files);
        let broken = db_with(
            &[
                files.as_slice(),
                &[("src/broken.ts", "iso(`field Pet.y { ) }`)")],
            ]
            .concat(),
        );
        for needle in ["fullName", "Pet"] {
            let at = position_of(selecting, needle);
            assert!(hover_text(&clean, "src/x.ts", at).is_some());
            assert_eq!(
                hover_text(&broken, "src/x.ts", at),
                hover_text(&clean, "src/x.ts", at)
            );
            assert_eq!(
                definition(&broken, "src/x.ts", at),
                definition(&clean, "src/x.ts", at)
            );
        }
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        let broken = "iso(`field Pet.fullName { ) }`)";
        let db = db_with(&[("src/Pet.ts", PET), ("src/fullName.ts", broken)]);
        assert_eq!(
            selectable_named(&db, client(), key("Pet", "fullName"))
                .clone_err()
                .map(|full_name| full_name.definition),
            located("src/fullName.ts", broken, "fullName").wrap_ok()
        );
    }

    #[test]
    fn a_clients_buffer_counts_for_that_client_only() {
        let mut db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/fullName.ts", "iso(`field Pet.other { id }`)"),
        ]);
        db.set_editor_buffer(
            client(),
            path("src/fullName.ts"),
            SOURCE_FILE,
            FULL_NAME.to_owned(),
        );
        assert_eq!(
            selectable_named(&db, client(), key("Pet", "fullName"))
                .clone_err()
                .map(|full_name| full_name.definition),
            located("src/fullName.ts", FULL_NAME, "fullName").wrap_ok()
        );
        assert_eq!(
            selectable_named(&db, ClientId(2), key("Pet", "fullName")).clone_err(),
            error("Field `Pet.fullName` is not defined.").wrap_err()
        );
    }

    #[test]
    fn a_file_that_is_not_a_source_file_contributes_nothing() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path("other/Pet.ts"), NEITHER_FILE, PET.to_owned());
        db.set_editor_buffer(
            client(),
            path("other/Open.ts"),
            NEITHER_FILE,
            PET.to_owned(),
        );
        assert_eq!(
            entity_named(&db, client(), entity("Pet")).clone_err(),
            error("Entity `Pet` is not defined.").wrap_err()
        );
    }

    #[test]
    fn a_built_in_type_hovers_as_built_in_and_has_no_definition() {
        let contents = "iso(`field String.uppercase to String`)";
        let db = db_with(&[("src/a.ts", contents)]);
        for at in [
            position_of(contents, "String"),
            Position::new(
                0,
                contents.rfind("String").expect("the fixture names String") as u32,
            ),
        ] {
            assert_eq!(
                hover_text(&db, "src/a.ts", at),
                "built-in type `String`".to_owned().wrap_some()
            );
            assert_eq!(definition(&db, "src/a.ts", at), vec![]);
        }
    }

    #[test]
    fn a_type_parameter_has_no_hover_and_its_definition_is_its_declaration() {
        let contents = "iso(`enum Tree<T> { Leaf(T), Node(Array<Tree<T>>) }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let declaration = position_of(contents, "T>");
        for use_ in ["T)", "T>>"] {
            let at = position_of(contents, use_);
            assert_eq!(hover_text(&db, "src/a.ts", at), None, "{use_}");
            assert_eq!(
                definition(&db, "src/a.ts", at),
                DefinitionLocation {
                    path: path("src/a.ts"),
                    span: FileSpan(Span::from_usize(
                        declaration.character as usize,
                        declaration.character as usize + 1
                    )),
                }
                .wrap_vec(),
                "{use_}"
            );
        }
        let tree = Position::new(
            0,
            contents.rfind("Tree").expect("the fixture names Tree") as u32,
        );
        assert_eq!(
            definition(&db, "src/a.ts", tree),
            located("src/a.ts", contents, "Tree").wrap_vec()
        );
    }

    #[test]
    fn a_name_in_the_type_arguments_of_a_field_header_leads_to_its_declaration() {
        let cursor = "iso(`struct Cursor(String)`)";
        let contents =
            "iso(`entity Root`) iso(`field Root.pages(after: Option<Cursor>) to Array<Cursor>`)";
        let db = db_with(&[("src/cursor.ts", cursor), ("src/a.ts", contents)]);
        for at in [
            position_of(contents, "Cursor>)"),
            position_of(contents, "Cursor>`"),
        ] {
            assert_eq!(
                definition(&db, "src/a.ts", at),
                located("src/cursor.ts", cursor, "Cursor").wrap_vec()
            );
            assert_eq!(
                hover_text(&db, "src/a.ts", at),
                "entity **Cursor**".to_owned().wrap_some()
            );
        }
    }

    #[test]
    fn a_variant_a_record_key_and_a_type_name_in_a_value_lead_to_their_declarations() {
        let declarations =
            "iso(`enum Size { Compact, Full(Number) }`) iso(`struct Range { from: Number }`)";
        let contents = "iso(`entity Root`) iso(`field Root.paint(size: Size, range: Range)`) iso(`field Root.A { paint(Size.Full(1), Range { from: 2 }) }`)";
        let db = db_with(&[("src/types.ts", declarations), ("src/a.ts", contents)]);
        for (needle, declared) in [
            ("Full(1)", "Full"),
            ("from: 2", "from"),
            ("Range {", "Range"),
            ("Size.Full", "Size"),
        ] {
            assert_eq!(
                definition(&db, "src/a.ts", position_of(contents, needle)),
                located("src/types.ts", declarations, declared).wrap_vec(),
                "{needle}"
            );
        }
        assert_eq!(
            hover_text(&db, "src/a.ts", position_of(contents, "Full(1)")),
            "variant **Full** of `Size`, with a payload of type `Number`"
                .to_owned()
                .wrap_some()
        );
        assert_eq!(
            hover_text(&db, "src/a.ts", position_of(contents, "from: 2")),
            "key **from** of `Range`, of type `Number`"
                .to_owned()
                .wrap_some()
        );
    }

    #[test]
    fn a_variant_of_a_built_in_enum_hovers_with_its_type_parameters_and_has_no_definition() {
        let contents = "iso(`entity Root`) iso(`field Root.page(after: Option<Number>)`) iso(`field Root.A { page(Option.Some(1)) }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let some = position_of(contents, "Some");
        assert_eq!(
            hover_text(&db, "src/a.ts", some),
            "variant **Some** of `Option<T>`, with a payload of type `T`"
                .to_owned()
                .wrap_some()
        );
        assert_eq!(definition(&db, "src/a.ts", some), vec![]);
    }
}
