use std::collections::BTreeSet;

use common_lang_types::{RelativePathToSourceFile, SelectableName};
use isograph_compiler::{
    ClientId, CompilationProfile, DuplicateSelectableError, IsographDb, LiteralId, Selectable,
    entity_for_selection_set_path, extract_iso_literals, parsed_iso_literal_by_id,
    selectables_for_entity,
};
use isograph_parser::{IsographResolutionNode, items_that_parsed, resolve_offset};
use prelude::Postfix;
use span::Span;

use crate::line_index::byte_offset_at_lsp_position;

/// Returns `None` when `position` is outside every iso literal.
pub fn completion_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let (literal_id, before_caret) = iso_literal_before_lsp_position(db, client, path, position)?;
    before_caret
        .and_then(|span| {
            let parsed = parsed_iso_literal_by_id(db, literal_id)?;
            completion_items(db, client, resolve_offset(parsed, span)?)
        })
        .unwrap_or_default()
        .wrap_some()
}

/// Returns the literal whose interior contains the caret at `position`,
/// counting the end of the interior, and the span of the char before the caret
/// relative to that interior. The span is `None` when the caret is at the start
/// of the interior.
fn iso_literal_before_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, Option<Span>)> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    let extractions = extract_iso_literals(db, client, path).as_ref()?;
    extractions
        .iter()
        .enumerate()
        .find_map(|(index, extraction)| {
            let within = offset.checked_sub(extraction.iso_literal_start_index.0 as u32)?;
            let before = extraction.iso_literal_text.get(..within as usize)?;
            (
                LiteralId {
                    client,
                    path,
                    index,
                },
                before
                    .chars()
                    .next_back()
                    .map(|character| Span::new(within - character.len_utf8() as u32, within)),
            )
                .wrap_some()
        })
}

/// `node` is the node that the char before the caret resolves to. Returns
/// `None` when `node` is not in a selection set, or when the entity of the
/// selection set is unknown.
fn completion_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: IsographResolutionNode<'_>,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let (selection_set_path, under_caret) = match node.reference() {
        IsographResolutionNode::SelectionSet(selection_set_path) => (selection_set_path, None),
        IsographResolutionNode::SelectionNameWrapper(selection_name_path) => (
            selection_name_path.parent.parent.parent.reference(),
            selection_name_path.parent.inner.wrap_some(),
        ),
        IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::EntrypointDeclaration(_)
        | IsographResolutionNode::SelectableDeclaration(_)
        | IsographResolutionNode::Description(_)
        | IsographResolutionNode::EntityNameWrapper(_)
        | IsographResolutionNode::SelectableNameWrapper(_)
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
        | IsographResolutionNode::ArgumentNameWrapper(_)
        | IsographResolutionNode::ValueKeyNameWrapper(_)
        | IsographResolutionNode::VariableUse(_)
        | IsographResolutionNode::VariableNameWrapper(_)
        | IsographResolutionNode::VariableDeclarationOrUsage(_)
        | IsographResolutionNode::VariableDeclarationSlot(_)
        | IsographResolutionNode::VariableDeclarationList(_)
        | IsographResolutionNode::VariableDeclaration(_)
        | IsographResolutionNode::StringLiteralValueWrapper(_)
        | IsographResolutionNode::IntegerValue(_)
        | IsographResolutionNode::BooleanValue(_)
        | IsographResolutionNode::NullValue(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::NamedTypeAnnotation(_)
        | IsographResolutionNode::ListTypeAnnotation(_)
        | IsographResolutionNode::UnionTypeAnnotation(_)
        | IsographResolutionNode::IsographFieldDirectiveList(_)
        | IsographResolutionNode::IsographFieldDirective(_)
        | IsographResolutionNode::IsographDirectiveNameWrapper(_)
        | IsographResolutionNode::ListLiteral(_)
        | IsographResolutionNode::ListLiteralValue(_)
        | IsographResolutionNode::ListLiteralValueSlot(_) => return None,
    };
    let entity = entity_for_selection_set_path(db, client, selection_set_path).ok()?;
    let selected = items_that_parsed(selection_set_path.inner.0.reference())
        .filter(|selection| {
            under_caret
                .is_none_or(|under_caret| selection.item.name.location != under_caret.name.location)
        })
        .map(|selection| selection.item.name.item.0.unchecked_conversion())
        .collect::<BTreeSet<SelectableName>>();
    selectables_for_entity(db, client, entity)
        .as_ref()
        .ok()?
        .iter()
        .filter_map(|selectable| match selectable {
            Ok(selectable) => (!selected.contains(&selectable.name))
                .to_option()
                .map(|()| completion_item(selectable)),
            Err(DuplicateSelectableError(key)) => (!selected.contains(&key.selectable))
                .to_option()
                .map(|()| duplicated_completion_item(key.selectable)),
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

fn completion_item(selectable: &Selectable) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: selectable.name.to_string(),
        kind: lsp_types::CompletionItemKind::FIELD.wrap_some(),
        detail: selectable
            .target_entity()
            .and_then(Result::ok)
            .map(|target| target.to_string()),
        documentation: selectable
            .description
            .map(|description| lsp_types::Documentation::String(description.to_string())),
        ..Default::default()
    }
}

/// The item for a selectable that more than one declaration defines. The item
/// has the name and no detail from any one declaration.
fn duplicated_completion_item(name: SelectableName) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: name.to_string(),
        kind: lsp_types::CompletionItemKind::FIELD.wrap_some(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
    use intern::string_key::Intern;
    use isograph_compiler::{
        ClientId, DuplicateSelectableError, FileMembership, IncludeFile, IsographDb, SelectableKey,
        selectables_for_entity,
    };
    use lsp_types::Position;
    use prelude::{ErrClone, Postfix};

    use super::completion_at_lsp_position;
    use crate::test_profile::TestProfile;

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    const PET: &str = "iso(`entity Pet`) iso(`field Pet.owner to Pet \"Who owns it.\"`) iso(`field Pet.name`) iso(`field Pet.plain`)";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    /// Returns the completion items at the `|` in the one-line `marked`. The
    /// database holds `PET` in `src/Pet.ts`, and `marked` without its `|` in
    /// `src/x.ts`.
    fn items_at(marked: &str) -> Option<Vec<lsp_types::CompletionItem>> {
        let caret = marked.find('|').expect("the fixture marks the caret");
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(path("src/Pet.ts"), SOURCE_FILE, PET.to_owned());
        db.insert_disk_file(path("src/x.ts"), SOURCE_FILE, marked.replacen('|', "", 1));
        completion_at_lsp_position(
            &db,
            client(),
            path("src/x.ts"),
            Position::new(0, caret as u32),
        )
    }

    /// Returns the labels of the completion items at the `|` in `marked`. The
    /// labels are sorted because completion does not promise an order.
    fn labels_at(marked: &str) -> Option<Vec<String>> {
        items_at(marked).map(|items| sorted(items.into_iter().map(|item| item.label)))
    }

    fn labels(names: &[&str]) -> Option<Vec<String>> {
        sorted(names.iter().map(|name| name.dereference().to_owned())).wrap_some()
    }

    fn sorted(labels: impl Iterator<Item = String>) -> Vec<String> {
        let mut labels = labels.collect::<Vec<_>>();
        labels.sort();
        labels
    }

    #[test]
    fn an_empty_selection_set_offers_every_field_of_its_entity() {
        for marked in ["iso(`field Pet.card { | }`)", "iso(`field Pet.card {|}`)"] {
            assert_eq!(
                labels_at(marked),
                labels(&["card", "name", "owner", "plain"]),
                "{marked:?}"
            );
        }
    }

    #[test]
    fn an_item_names_its_target_and_description() {
        let items = items_at("iso(`field Pet.card { | }`)").expect("the caret is in a literal");
        let owner = items
            .iter()
            .find(|item| item.label == "owner")
            .expect("Pet.owner is offered");
        assert_eq!(owner.kind, lsp_types::CompletionItemKind::FIELD.wrap_some());
        assert_eq!(owner.detail, "Pet".to_owned().wrap_some());
        assert_eq!(
            owner.documentation,
            lsp_types::Documentation::String("Who owns it.".to_owned()).wrap_some()
        );
        assert_eq!(owner.insert_text, None);
        let name = items
            .iter()
            .find(|item| item.label == "name")
            .expect("Pet.name is offered");
        assert_eq!(name.detail, None);
        assert_eq!(name.documentation, None);
    }

    #[test]
    fn an_item_whose_to_type_did_not_parse_names_no_target() {
        let items =
            items_at("iso(`field Pet.card to [!] { | }`)").expect("the caret is in a literal");
        let card = items
            .iter()
            .find(|item| item.label == "card")
            .expect("Pet.card is offered");
        assert_eq!(card.detail, None);
    }

    #[test]
    fn a_partially_typed_name_offers_every_field_including_itself() {
        assert_eq!(
            labels_at("iso(`field Pet.card { na| }`)"),
            labels(&["card", "name", "owner", "plain"])
        );
        assert_eq!(
            labels_at("iso(`field Pet.card { name, na| }`)"),
            labels(&["card", "owner", "plain"])
        );
    }

    #[test]
    fn a_nested_set_offers_the_fields_of_the_target() {
        assert_eq!(
            labels_at("iso(`field Pet.card { owner { | } }`)"),
            labels(&["card", "name", "owner", "plain"])
        );
    }

    #[test]
    fn fields_already_selected_are_excluded_by_field_name() {
        assert_eq!(
            labels_at("iso(`field Pet.card { name, | }`)"),
            labels(&["card", "owner", "plain"])
        );
        assert_eq!(
            labels_at("iso(`field Pet.card { n: name, | }`)"),
            labels(&["card", "owner", "plain"])
        );
        assert_eq!(
            labels_at("iso(`field Pet.card { owner { name }, | }`)"),
            labels(&["card", "name", "plain"])
        );
    }

    #[test]
    fn outside_every_literal_is_none() {
        assert_eq!(labels_at("const a = 1;| iso(`field Pet.card { }`)"), None);
        assert_eq!(labels_at("iso(`field Pet.card { }`) |"), None);
    }

    #[test]
    fn inside_a_literal_but_not_in_a_selection_set_is_empty() {
        for marked in [
            "iso(`fi|eld Pet.card { }`)",
            "iso(`field Pet.card { name(x: 1|) }`)",
            "iso(`|field Pet.card { }`)",
            "iso(`field Pet.card|`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked:?}");
        }
    }

    #[test]
    fn an_unknown_parent_is_empty() {
        assert_eq!(labels_at("iso(`field Nope.card { | }`)"), labels(&[]));
        assert_eq!(
            labels_at("iso(`field Pet.card { plain { | } }`)"),
            labels(&[])
        );
    }

    fn entity(name: &str) -> EntityName {
        name.intern().to()
    }

    #[test]
    fn selectables_for_entity_marks_a_duplicated_field() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path("src/Pet.ts"),
            SOURCE_FILE,
            "iso(`entity Pet`) iso(`field Pet.b`) iso(`field Pet.a`) iso(`field Pet.a`) iso(`field Other.c`)".to_owned(),
        );
        assert_eq!(
            selectables_for_entity(&db, client(), entity("Pet"))
                .clone_err()
                .map(|selectables| selectables
                    .iter()
                    .map(|selectable| selectable
                        .as_ref()
                        .map(|selectable| selectable.name)
                        .map_err(|error| error.dereference()))
                    .collect::<Vec<_>>()),
            vec![
                DuplicateSelectableError(SelectableKey {
                    entity: entity("Pet"),
                    selectable: "a".intern().to(),
                })
                .wrap_err(),
                "b".intern().to::<SelectableName>().wrap_ok(),
            ]
            .wrap_ok()
        );
        assert!(selectables_for_entity(&db, client(), entity("Other")).is_err());
    }

    #[test]
    fn a_field_defined_once_and_a_field_defined_twice_are_each_offered_once() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path("src/Pet.ts"),
            SOURCE_FILE,
            "iso(`entity Pet \"A pet.\"`) iso(`field Pet.a to Pet \"Once.\"`) iso(`field Pet.b to Pet \"First.\"`) iso(`field Pet.b \"Second.\"`)".to_owned(),
        );
        let marked = "iso(`field Pet.card { | }`)";
        db.insert_disk_file(path("src/x.ts"), SOURCE_FILE, marked.replacen('|', "", 1));
        let caret = marked.find('|').expect("the fixture marks the caret") as u32;
        let items =
            completion_at_lsp_position(&db, client(), path("src/x.ts"), Position::new(0, caret))
                .expect("the caret is in a literal");
        assert_eq!(
            sorted(items.iter().map(|item| item.label.clone())).wrap_some(),
            labels(&["a", "b", "card"])
        );
        let item = |label: &str| {
            items
                .iter()
                .find(|item| item.label == label)
                .expect("the label is offered")
        };
        let a = item("a");
        assert_eq!(a.detail, "Pet".to_owned().wrap_some());
        assert_eq!(
            a.documentation,
            lsp_types::Documentation::String("Once.".to_owned()).wrap_some()
        );
        let b = item("b");
        assert_eq!(b.kind, lsp_types::CompletionItemKind::FIELD.wrap_some());
        assert_eq!(b.detail, None);
        assert_eq!(b.documentation, None);
    }
}
