use std::collections::BTreeSet;

use common_lang_types::{RelativePathToSourceFile, SelectableName};
use isograph_compiler::{
    ClientId, CompilationProfile, CompletionCandidate, IsographDb, LiteralSpan, SelectionParent,
    entity_for_selection_set_path, selectables_for_entity, selectables_for_record,
};
use isograph_parser::{IsographResolutionNode, items_that_parsed, resolve_offset};
use prelude::Postfix;

use crate::line_index::byte_offset_at_lsp_position;
use crate::markdown::{LiteralId, document_iso_literals, parsed_iso_literal_by_id};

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
            completion_items(db, client, resolve_offset(parsed, span.0)?, span)
        })
        .unwrap_or_default()
        .wrap_some()
}

/// Returns the literal whose interior contains the caret at `position`,
/// counting the end of the interior, and the span of the char before the caret.
/// The span is `None` when the caret is at the start of the interior.
fn iso_literal_before_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, Option<LiteralSpan>)> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    let literals = document_iso_literals(db, client, path).as_ref()?;
    literals.iter().enumerate().find_map(|(index, literal)| {
        let character = offset
            .in_literal(literal.iso_literal_start_index)?
            .char_before(literal.iso_literal_text.as_str())?;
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

fn completion_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: IsographResolutionNode<'_>,
    cursor: LiteralSpan,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let (set, current) = match node.reference() {
        IsographResolutionNode::SelectionSet(set) => (set, None),
        IsographResolutionNode::SelectionChain(chain)
            if chain.inner.trailing_dot == cursor.0.wrap_some() =>
        {
            (chain.parent.parent.reference(), chain.inner.wrap_some())
        }
        IsographResolutionNode::Selection(segment)
            if cursor.0.start < segment.inner.name.location.start =>
        {
            (
                segment.parent.parent.parent.reference(),
                segment.parent.inner.wrap_some(),
            )
        }
        IsographResolutionNode::SelectionNameWrapper(name) => {
            let chain = name.parent.chain();
            (chain.parent.parent.reference(), chain.inner.wrap_some())
        }
        IsographResolutionNode::SelectionChain(_)
        | IsographResolutionNode::IsoLiteralSlot(_)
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
        | IsographResolutionNode::ValueKeyNameWrapper(_)
        | IsographResolutionNode::VariableNameWrapper(_)
        | IsographResolutionNode::VariableDeclarationSlot(_)
        | IsographResolutionNode::VariableDeclarationList(_)
        | IsographResolutionNode::VariableDeclaration(_)
        | IsographResolutionNode::StringLiteralValueWrapper(_)
        | IsographResolutionNode::NumberValue(_)
        | IsographResolutionNode::BooleanValue(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::IsographFieldDirectiveList(_)
        | IsographResolutionNode::IsographFieldDirective(_)
        | IsographResolutionNode::IsographDirectiveNameWrapper(_)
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
        | IsographResolutionNode::TypeParameterNameWrapper(_)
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
        | IsographResolutionNode::VariantDeclaration(_)
        | IsographResolutionNode::VariantNameWrapper(_) => return None,
    };
    let preceding = current
        .into_iter()
        .flat_map(|chain| chain.before(cursor.0.start));
    let parent =
        entity_for_selection_set_path(db, client, set.parent.reference(), preceding).ok()?;
    let slots = if current.is_some_and(|chain| chain.segments.head.location.end <= cursor.0.start) {
        &[][..]
    } else {
        set.inner.0.as_slice()
    };
    let selected = items_that_parsed(slots)
        .filter(|selection| {
            current.is_none_or(|chain| {
                chain.segments.head.location != selection.item.segments.head.location
            })
        })
        .flat_map(|selection| {
            let chain = selection.item.reference();
            let direct = chain
                .segments
                .tail()
                .is_empty()
                .to_option()
                .map(|()| chain.segments.first().item.name);
            std::iter::once(chain.response_name().dereference()).chain(direct)
        })
        .map(|name| name.item.0.unchecked_conversion())
        .collect::<BTreeSet<SelectableName>>();
    match parent {
        SelectionParent::Typed(record) => selectables_for_record(db, client, record),
        SelectionParent::Written(name) | SelectionParent::Incomplete(name) => {
            selectables_for_entity(db, client, name)
        }
    }
    .iter()
    .filter(|selectable| !selected.contains(&selectable.name))
    .map(completion_item)
    .collect::<Vec<_>>()
    .wrap_some()
}

fn completion_item(selectable: &CompletionCandidate) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: selectable.name.to_string(),
        kind: lsp_types::CompletionItemKind::FIELD.wrap_some(),
        detail: selectable.detail.clone(),
        documentation: selectable
            .description
            .map(|description| lsp_types::Documentation::String(description.to_string())),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::{ClientId, IsographDb};
    use lsp_types::Position;
    use prelude::Postfix;

    use super::completion_at_lsp_position;
    use crate::test_profile::{SOURCE_FILE, TestProfile};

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
    fn nested_completion_offers_only_fields_matching_the_type_argument() {
        let marked = concat!(
            "iso(`field Option<Number>.negative`) ",
            "iso(`field Option<String>.empty`) ",
            "iso(`field Pet.pick<T> to Option<T>`) ",
            "iso(`field Pet.card { pick<String> { | } }`)",
        );
        assert_eq!(labels_at(marked), labels(&["empty"]));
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
            "iso(`field Pet.card { name(1|) }`)",
            "iso(`|field Pet.card { }`)",
            "iso(`field Pet.card|`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked:?}");
        }
    }

    #[test]
    fn completion_requires_a_parent_name_but_no_entity_declaration() {
        assert_eq!(labels_at("iso(`field Nope.card { | }`)"), labels(&["card"]));
        assert_eq!(
            labels_at("iso(`field Pet.card { plain { | } }`)"),
            labels(&[])
        );
    }

    #[test]
    fn a_field_defined_twice_is_offered_with_its_first_definition() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            path("src/Pet.ts"),
            SOURCE_FILE,
            "iso(`entity Pet`) iso(`field Pet.a to Pet \"Once.\"`) iso(`field Pet.b to Pet \"First.\"`) iso(`field Pet.b \"Second.\"`)".to_owned(),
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
        assert_eq!(b.detail, "Pet".to_owned().wrap_some());
        assert_eq!(
            b.documentation,
            lsp_types::Documentation::String("First.".to_owned()).wrap_some()
        );
    }
}
