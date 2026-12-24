use std::collections::BTreeSet;

use common_lang_types::{RelativePathToSourceFile, SelectableName, SelectionName};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, CompletionCandidate, IsographDb, LiteralId, LiteralSpan,
    SelectionParent, entity_for_match_arms_path, entity_for_selection_set_path,
    selectables_for_entity, selectables_for_record, variants_for_entity,
};
use isograph_parser::{
    AliasedSelection, ArmPattern, IsoLiteralItem, IsographResolutionNode, LoadableDeclaration,
    LoadableDeclarationParent, MatchArmsPath, SelectionBodyParent, SelectionItem,
    SelectionNameWrapperParent, SelectionSetParent, SelectionSetPath, VariantNameWrapperParent,
    items_that_parsed, resolve_offset,
};
use prelude::Postfix;
use span::WithSpan;

use crate::line_index::byte_offset_at_lsp_position;
use crate::markdown::{document_iso_literal, document_iso_literals, parsed_iso_literal_by_id};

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
            let literal = document_iso_literal(db, literal_id).as_ref()?;
            let before = literal
                .iso_literal_text
                .get(..span.0.as_usize_range().end)?;
            completion_items(db, client, resolve_offset(parsed, span.0)?, before)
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
    before: &str,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let trimmed = before.trim_end_matches([' ', '\t']);
    let end = trimmed.len();
    let after_arrow = trimmed.ends_with("=>");
    let after_as = |item: &WithSpan<AliasedSelection>| {
        end < before.len()
            && item.item.item.item.selected_field().is_some_and(|field| {
                field.name.location.as_usize_range().end == end
                    && field.name.item.0.lookup() == "as"
            })
    };
    let (selection_set_path, under_caret) = match node.reference() {
        IsographResolutionNode::SelectionSet(SelectionSetPath {
            parent: SelectionSetParent::Selection(body),
            ..
        })
        | IsographResolutionNode::MatchArms(MatchArmsPath { parent: body, .. })
            if before.ends_with('}') =>
        {
            match body {
                SelectionBodyParent::Field(field) => {
                    let selection = field.parent.enclosing_item().ok()?;
                    (selection.parent.parent.reference(), None)
                }
                SelectionBodyParent::MatchArm(arm) => {
                    return match_items(db, client, arm.parent.parent.reference(), before.len());
                }
            }
        }
        IsographResolutionNode::SelectionSet(SelectionSetPath {
            parent: SelectionSetParent::VariantSelection(variant),
            ..
        }) if before.ends_with('}') => (
            variant
                .parent
                .enclosing_item()
                .ok()?
                .parent
                .parent
                .reference(),
            None,
        ),
        IsographResolutionNode::SelectionSet(SelectionSetPath {
            parent: SelectionSetParent::Item(item),
            ..
        }) if before.ends_with('}') => {
            (item.enclosing_item().ok()?.parent.parent.reference(), None)
        }
        IsographResolutionNode::SelectionSet(SelectionSetPath {
            parent: SelectionSetParent::SelectableDeclaration(_),
            ..
        }) if before.ends_with('}') => return None,
        IsographResolutionNode::SelectionSet(set) => {
            if end < before.len()
                && let Some(item) =
                    items_that_parsed(set.inner.0.reference()).find(|item| after_as(item))
            {
                return variant_items(db, client, set, item);
            }
            (set, None)
        }
        IsographResolutionNode::Selection(field) => {
            let slot = field.parent.enclosing_item().ok()?.parent.reference();
            let item = slot.inner.item.reference();
            if after_as(item) {
                return variant_items(db, client, slot.parent.reference(), item);
            }
            return None;
        }
        IsographResolutionNode::SelectionNameWrapper(name) => {
            let selection = match name.parent.reference() {
                SelectionNameWrapperParent::Selection(field) => match field.parent.enclosing_item()
                {
                    Ok(selection) => selection,
                    Err(_) => return root_items(db, client).wrap_some(),
                },
                SelectionNameWrapperParent::AliasedSelection(selection) => selection,
            };
            let (SelectionItem::Field(_) | SelectionItem::Loadable(_)) =
                selection.inner.item.item.reference()
            else {
                return None;
            };
            (
                selection.parent.parent.reference(),
                selection.inner.wrap_some(),
            )
        }
        IsographResolutionNode::VariantNameWrapper(name) => {
            return match name.parent.reference() {
                VariantNameWrapperParent::MatchArm(arm) => {
                    match_items(db, client, arm.parent.parent.reference(), before.len())
                }
                VariantNameWrapperParent::Selection(variant) => {
                    let slot = variant.parent.enclosing_item().ok()?.parent.reference();
                    variant_items(
                        db,
                        client,
                        slot.parent.reference(),
                        slot.inner.item.reference(),
                    )
                }
                VariantNameWrapperParent::Declaration(_) | VariantNameWrapperParent::Value(_) => {
                    None
                }
            };
        }
        IsographResolutionNode::MatchArms(arms) => {
            return match_items(db, client, arms, before.len());
        }
        IsographResolutionNode::VariantSelection(variant) => {
            if end == before.len()
                || before.len() > variant.inner.name.location.as_usize_range().start
                || !trimmed.ends_with("as")
            {
                return None;
            }
            let slot = variant.parent.enclosing_item().ok()?.parent.reference();
            return variant_items(
                db,
                client,
                slot.parent.reference(),
                slot.inner.item.reference(),
            );
        }
        IsographResolutionNode::LoadableDeclaration(loadable) => {
            (after_arrow || selection_starts(loadable.inner).any(|start| start == end))
                .to_option()?;
            match loadable.parent.reference() {
                LoadableDeclarationParent::Literal(_) => {
                    return root_items(db, client).wrap_some();
                }
                LoadableDeclarationParent::Selection(parent) => {
                    let Ok(selection) = parent.enclosing_item() else {
                        return root_items(db, client).wrap_some();
                    };
                    (
                        selection.parent.parent.reference(),
                        selection.inner.wrap_some(),
                    )
                }
            }
        }
        IsographResolutionNode::IsoLiteralSlot(literal) => {
            let IsoLiteralItem::Loadable(loadable) = literal.inner.item.item.reference() else {
                return None;
            };
            return (after_arrow || selection_starts(loadable).any(|start| start == end))
                .to_option()
                .map(|()| root_items(db, client));
        }
        IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::LoadableKeyword(_)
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
        | IsographResolutionNode::MatchArm(_)
        | IsographResolutionNode::MatchArmSlot(_)
        | IsographResolutionNode::Wildcard(_)
        | IsographResolutionNode::SelectionSlot(_)
        | IsographResolutionNode::AliasedSelection(_)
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
        | IsographResolutionNode::VariantDeclaration(_) => return None,
    };
    let parent = entity_for_selection_set_path(db, client, selection_set_path).ok()?;
    let selected = items_that_parsed(selection_set_path.inner.0.reference())
        .filter_map(|selection| match selection.item.item.item.reference() {
            item @ (SelectionItem::Field(_) | SelectionItem::Loadable(_)) => under_caret
                .is_none_or(|under_caret| selection.item.item.location != under_caret.item.location)
                .to_option()
                .and_then(|()| item.default_name())
                .map(|name| name.item.0.unchecked_conversion()),
            SelectionItem::Variant(_) => under_caret
                .is_none_or(|under_caret| under_caret.reader_alias.is_none())
                .to_option()
                .and_then(|()| selection.item.response_name())
                .map(|name| name.item.0.unchecked_conversion()),
            SelectionItem::SelectionSet(_) => None,
        })
        .collect::<BTreeSet<SelectableName>>();
    field_items(db, client, parent, selected.reference()).wrap_some()
}

/// The end of what `loadable`, and each `loadable` directly after it, has
/// before its selection.
fn selection_starts(loadable: &LoadableDeclaration) -> impl Iterator<Item = usize> {
    std::iter::successors(loadable.wrap_some(), |loadable| {
        match loadable.selection.as_ref().ok()?.item.as_ref() {
            SelectionItem::Loadable(inner) => inner.wrap_some(),
            SelectionItem::Field(_)
            | SelectionItem::Variant(_)
            | SelectionItem::SelectionSet(_) => None,
        }
    })
    .map(|loadable| {
        let variables = loadable.variable_definitions.as_ref();
        let type_parameters = loadable.type_parameters.iter().flatten().next();
        variables
            .map(|list| list.location)
            .or_else(|| type_parameters.map(|list| list.location))
            .unwrap_or(loadable.keyword.location)
            .as_usize_range()
            .end
    })
}

fn root_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<lsp_types::CompletionItem> {
    field_items(db, client, SelectionParent::root(), &BTreeSet::new())
}

fn field_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: SelectionParent,
    selected: &BTreeSet<SelectableName>,
) -> Vec<lsp_types::CompletionItem> {
    match parent {
        SelectionParent::Typed(record) => selectables_for_record(db, client, record),
        SelectionParent::Written(name) | SelectionParent::Incomplete(name) => {
            selectables_for_entity(db, client, name)
        }
    }
    .iter()
    .filter(|selectable| !selected.contains(&selectable.name))
    .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::FIELD))
    .collect()
}

fn match_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    arms: &MatchArmsPath<'_>,
    caret: usize,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let entity = entity_for_match_arms_path(db, client, arms)?;
    let mut taken = BTreeSet::new();
    for arm in items_that_parsed(arms.inner.0.reference()) {
        let pattern = arm.item.pattern.reference();
        let range = pattern.location.as_usize_range();
        match pattern.item.reference() {
            ArmPattern::Wildcard(_) if range.end < caret => return None,
            ArmPattern::Wildcard(_) => {}
            ArmPattern::Variant(name) => {
                if caret <= range.start || caret > range.end {
                    taken.insert(name.0);
                }
            }
        }
    }
    variants_for_entity(db, client, entity)
        .iter()
        .filter(|candidate| !taken.contains(&candidate.name))
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::ENUM_MEMBER))
        .collect::<Vec<_>>()
        .wrap_some()
}

fn variant_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    set: &SelectionSetPath<'_>,
    current: &WithSpan<AliasedSelection>,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let parent = entity_for_selection_set_path(db, client, set)
        .ok()?
        .entity_name()?;
    let taken = match current.item.reader_alias {
        Some(_) => BTreeSet::new(),
        None => items_that_parsed(set.inner.0.reference())
            .filter(|item| item.location != current.location)
            .filter_map(|item| item.item.response_name())
            .map(|name| name.item.0)
            .collect::<BTreeSet<_>>(),
    };
    variants_for_entity(db, client, parent)
        .iter()
        .filter(|candidate| {
            !taken.contains(
                candidate
                    .name
                    .unchecked_conversion::<SelectionName>()
                    .reference(),
            )
        })
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::ENUM_MEMBER))
        .collect::<Vec<_>>()
        .wrap_some()
}

fn completion_item(
    candidate: &CompletionCandidate<impl ToString>,
    kind: lsp_types::CompletionItemKind,
) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: candidate.name.to_string(),
        kind: kind.wrap_some(),
        detail: candidate.detail.clone(),
        documentation: candidate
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
    use crate::test_profile::TestProfile;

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
        db.insert_disk_file(path("src/Pet.ts"), PET.to_owned());
        db.insert_disk_file(path("src/x.ts"), marked.replacen('|', "", 1));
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
    fn a_malformed_arm_leaves_completion_on_another_arms_payload_available() {
        assert_eq!(
            labels_at(
                "iso(`field String.result to Option<Result<Pet, Number>>`) iso(`field String.card { match result { Some => match { Err, Ok => { | } } } }`)"
            ),
            labels(&["name", "owner", "plain"]),
        );
    }

    #[test]
    fn match_completion_excludes_other_named_arms() {
        for arm in ["|", ", |", ", So|me => {}"] {
            let source = format!(
                "iso(`field Pet.result to Option<Pet>`) iso(`field Pet.card {{ match result {{ None => {{}}{arm} }} }}`)"
            );
            assert_eq!(labels_at(source.as_str()), labels(&["Some"]));
        }
    }

    #[test]
    fn match_completion_stops_after_a_wildcard() {
        assert_eq!(
            labels_at(
                "iso(`field Pet.result to Option<Pet>`) iso(`field Pet.card { match result { _ => {}, | } }`)"
            ),
            labels(&[]),
        );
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
    fn a_variant_needs_a_free_response_name_unless_aliased() {
        assert_eq!(
            labels_at("iso(`field Option<Pet>.card { as Some {}, as | }`)"),
            labels(&["None"])
        );
        assert_eq!(
            labels_at("iso(`field Option<Pet>.card { as Some {}, other: as | }`)"),
            labels(&["None", "Some"])
        );
    }

    #[test]
    fn a_variant_after_loadable_is_offered_as_without_loadable() {
        for selection in [
            "loadable as |",
            "loadable as | {}",
            "loadable as | Some {}",
            "loadable as So|me {}",
            "loadable(n: Number) as |",
            "fn() => as |",
            "fn() => as So|me {}",
        ] {
            let marked = format!("iso(`field Option<Pet>.card {{ as None {{}}, {selection} }}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&["Some"]), "{marked}");
        }
    }

    #[test]
    fn editing_a_variant_name_offers_its_payload_and_description() {
        let items = items_at(
            r#"iso(`enum Mode { Off, On(String) "Lit." }`) iso(`field Mode.card { as O| }`)"#,
        )
        .expect("the caret is in a literal");
        let on = items
            .iter()
            .find(|item| item.label == "On")
            .expect("Mode declares On");
        assert_eq!(
            on.kind,
            lsp_types::CompletionItemKind::ENUM_MEMBER.wrap_some()
        );
        assert_eq!(on.detail, "String".to_owned().wrap_some());
        assert_eq!(
            on.documentation,
            lsp_types::Documentation::String("Lit.".to_owned()).wrap_some()
        );
    }

    #[test]
    fn a_variant_selection_offers_fields_of_its_substituted_payload() {
        assert_eq!(
            labels_at("iso(`field Option<Pet>.card { as Missing {}, as Some { | } }`)"),
            labels(&["name", "owner", "plain"])
        );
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
        for marked in [
            "iso(`field Pet.card { owner { name }, | }`)",
            "iso(`field Pet.card { owner { name }| }`)",
            "iso(`field Pet.card { owner { name }|`)",
        ] {
            assert_eq!(labels_at(marked), labels(&["card", "name", "plain"]));
        }
    }

    #[test]
    fn outside_every_literal_is_none() {
        assert_eq!(labels_at("const a = 1;| iso(`field Pet.card { }`)"), None);
        assert_eq!(labels_at("iso(`field Pet.card { }`) |"), None);
    }

    #[test]
    fn a_loadable_offers_the_fields_of_root() {
        for loadable in [
            "loadable |",
            "loadable na|",
            "loadable(id: String) |",
            "loadable(id: String) na|",
            "loadable(id: String) loadable(name: String) |",
            "loadable<T> |",
        ] {
            let marked = format!("iso(`field Root.page`) iso(`{loadable}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&["page"]), "{marked}");
        }
    }

    #[test]
    fn a_function_offers_fields_after_its_arrow() {
        for function in [
            "fn() => |",
            "fn() =>|",
            "fn() => na|",
            "fn(id: String) => |",
            "fn(id: String) => fn(name: String) => |",
            "fn<T>() => |",
            "fn => |",
        ] {
            let marked = format!("iso(`field Root.page`) iso(`{function}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&["page"]), "{marked}");
            let marked = format!("iso(`field Pet.card {{ later: {function} }}`)");
            assert_eq!(
                labels_at(marked.as_str()),
                labels(&["card", "name", "owner", "plain"]),
                "{marked}"
            );
        }
    }

    #[test]
    fn inside_a_literal_but_not_in_a_selection_set_is_empty() {
        for marked in [
            "iso(`field Root.page`) iso(`f|n() =>`)",
            "iso(`field Root.page`) iso(`fn(|) =>`)",
            "iso(`field Root.page`) iso(`load|able`)",
            "iso(`field Root.page`) iso(`loadable|`)",
            "iso(`field Root.page`) iso(`loadable(|)`)",
            "iso(`fi|eld Pet.card { }`)",
            "iso(`field Pet.card { name(1|) }`)",
            "iso(`|field Pet.card { }`)",
            "iso(`field Pet.card|`)",
            "iso(`field Pet.card { name }|`)",
            "iso(`field Root.pet to Pet`) iso(`loadable pet { name }|`)",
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
            "iso(`entity Pet`) iso(`field Pet.a to Pet \"Once.\"`) iso(`field Pet.b to Pet \"First.\"`) iso(`field Pet.b \"Second.\"`)".to_owned(),
        );
        let marked = "iso(`field Pet.card { | }`)";
        db.insert_disk_file(path("src/x.ts"), marked.replacen('|', "", 1));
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
