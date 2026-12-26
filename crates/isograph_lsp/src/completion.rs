use std::collections::BTreeSet;

use common_lang_types::{
    EntityName, RelativePathToSourceFile, SelectionName, TypeParameterName, ValueKeyName,
};
use intern::string_key::{Intern, Lookup};
use isograph_compiler::{
    ARRAY, BOOLEAN, ClientId, CompilationProfile, CompletionCandidate, ConstructorShape,
    EntityKeyword, IsoType, IsographDb, VariantCandidate,
    annotation_that_can_name_a_type_parameter, directives_to_add, entities_for_value,
    entity_definition, entity_description, entity_for_match_arms_path, entity_names, expected_type,
    item_context, keys_for_entity, selectables_for_record, type_parameters_for_annotation,
    variables_for_value, variants_for_entity, variants_for_record, written_description,
};
use isograph_parser::{
    ArmPattern, Boolean, IsographResolutionNode, MatchArmsPath, NonConstantValueParent,
    ObjectLiteralPath, SelectionItemParent, SelectionNameWrapperParent, TypeAnnotationPath,
    ValueKeyNameWrapperParent, VariableDeclaration, VariableNameWrapperParent,
    VariantNameWrapperParent, canonical_type, items_that_parsed, parse_iso_literal, resolve_offset,
};
use prelude::Postfix;
use span::Span;

use crate::line_index::byte_offset_at_lsp_position;
use crate::markdown::document_iso_literals;

/// Stands at the caret for the name that completion inserts.
const MARKER: &str = "isographCompletionMarker";

/// Returns `None` when `position` is outside every iso literal. An editor
/// without support for snippets inserts the label of an item.
pub fn completion_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    capabilities: Option<&lsp_types::CompletionClientCapabilities>,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let offset = byte_offset_at_lsp_position(db, client, path, position)?;
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let (before, after) = literals.iter().find_map(|literal| {
        let caret = offset.in_literal(literal.iso_literal_start_index)?;
        literal.iso_literal_text.split_at_checked(caret.0 as usize)
    })?;
    let mut items = completion_items(db, client, before, after).unwrap_or_default();
    let snippets =
        capabilities.and_then(|completion| completion.completion_item.as_ref()?.snippet_support);
    if !matches!(snippets, Some(true)) {
        for item in &mut items {
            item.insert_text = None;
            item.insert_text_format = None;
        }
    }
    items.wrap_some()
}

/// The parser decides what a name at the caret is.
fn completion_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    before: &str,
    after: &str,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let parsed = parse_iso_literal(format!("{before}{MARKER}{after}").as_str());
    let marker = Span::from_usize(before.len(), before.len() + MARKER.len());
    match resolve_offset(parsed.reference(), marker)? {
        IsographResolutionNode::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(field) => {
                field_items(db, client, field.parent.reference())
            }
            SelectionNameWrapperParent::AliasedSelection(_) => None,
        },
        IsographResolutionNode::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::MatchArm(arm) => {
                match_items(db, client, arm.parent.parent.reference(), before.len())
            }
            VariantNameWrapperParent::Selection(variant) => {
                variant_items(db, client, variant.parent.reference())
            }
            VariantNameWrapperParent::Value(value) => {
                let entity = value.inner.entity.item.name.item.0;
                variants_for_entity(db, client, entity)
                    .iter()
                    .map(|variant| {
                        let candidate = variant.candidate.reference();
                        match value.inner.payload.as_ref() {
                            None => variant_value_item(candidate, variant.payload),
                            Some(_) => completion_item(
                                candidate,
                                lsp_types::CompletionItemKind::ENUM_MEMBER,
                            ),
                        }
                    })
                    .collect::<Vec<_>>()
                    .wrap_some()
            }
            VariantNameWrapperParent::Declaration(_) => None,
        },
        IsographResolutionNode::VariableNameWrapper(name) => match name.parent.reference() {
            VariableNameWrapperParent::Usage(value) => value_items(db, client, value).wrap_some(),
            VariableNameWrapperParent::Declaration(_) => None,
        },
        IsographResolutionNode::EntityNameWrapper(name) => {
            annotation_that_can_name_a_type_parameter(name.reference())
                .map(|annotation| type_items(db, client, annotation))
        }
        IsographResolutionNode::ValueKeyNameWrapper(name) => match name.parent.reference() {
            ValueKeyNameWrapperParent::ObjectEntry(entry) => {
                key_items(db, client, entry.parent.parent.reference()).wrap_some()
            }
            ValueKeyNameWrapperParent::RecordKeyDeclaration(_) => None,
        },
        IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
            directives_to_add(name.parent.parent.reference())
                .map(|name| {
                    completion_item(
                        &CompletionCandidate {
                            name,
                            description: None,
                            detail: None,
                        },
                        lsp_types::CompletionItemKind::KEYWORD,
                    )
                })
                .collect::<Vec<_>>()
                .wrap_some()
        }
        IsographResolutionNode::ChunkedRoot(_)
        | IsographResolutionNode::IsoLiteralSlot(_)
        | IsographResolutionNode::LoadableDeclaration(_)
        | IsographResolutionNode::EntityDeclaration(_)
        | IsographResolutionNode::LoadableKeyword(_)
        | IsographResolutionNode::SelectableDeclaration(_)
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
        | IsographResolutionNode::SelectionSet(_)
        | IsographResolutionNode::Selection(_)
        | IsographResolutionNode::VariantSelection(_)
        | IsographResolutionNode::MatchArms(_) => None,
    }
}

/// The names that the selection cannot have, because other selections of its
/// set have them. The name after an alias can be any name.
fn taken_names(parent: &SelectionItemParent<'_>) -> BTreeSet<SelectionName> {
    parent
        .enclosing_item()
        .into_iter()
        .filter(|selection| selection.inner.reader_alias.is_none())
        .flat_map(|selection| items_that_parsed(selection.parent.parent.inner.0.reference()))
        .filter_map(|selection| selection.item.response_name())
        .map(|name| name.item.0)
        .collect::<BTreeSet<_>>()
}

fn field_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let record = item_context(db, client, parent).ok()?;
    let taken = taken_names(parent);
    selectables_for_record(db, client, record)
        .iter()
        .filter(|candidate| !taken.contains(&candidate.name.unchecked_conversion()))
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::FIELD))
        .collect::<Vec<_>>()
        .wrap_some()
}

fn match_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    arms: &MatchArmsPath<'_>,
    caret: usize,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let IsoType::Entity(record) = entity_for_match_arms_path(db, client, arms).ok()? else {
        return None;
    };
    let mut taken = BTreeSet::new();
    for arm in items_that_parsed(arms.inner.0.reference()) {
        let pattern = arm.item.pattern.reference();
        match pattern.item.reference() {
            ArmPattern::Wildcard(_) if pattern.location.as_usize_range().end < caret => {
                return None;
            }
            ArmPattern::Wildcard(_) => {}
            ArmPattern::Variant(name) => {
                taken.insert(name.0);
            }
        }
    }
    variants_for_record(db, client, record.reference())
        .iter()
        .filter(|candidate| !taken.contains(&candidate.name))
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::ENUM_MEMBER))
        .collect::<Vec<_>>()
        .wrap_some()
}

fn variant_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
) -> Option<Vec<lsp_types::CompletionItem>> {
    let IsoType::Entity(record) = item_context(db, client, parent).ok()? else {
        return None;
    };
    let taken = taken_names(parent);
    variants_for_record(db, client, record.reference())
        .iter()
        .filter(|candidate| !taken.contains(&candidate.name.unchecked_conversion()))
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::ENUM_MEMBER))
        .collect::<Vec<_>>()
        .wrap_some()
}

/// The values that fit at `parent`, or every value when the type that is needed
/// there is not known.
fn value_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &NonConstantValueParent<'_>,
) -> Vec<lsp_types::CompletionItem> {
    let expected = expected_type(db, client, parent);
    variables_for_value(db, client, parent, expected.as_ref())
        .map(variable_item)
        .chain(constant_items(db, client, expected.as_ref()))
        .collect()
}

fn variable_item(variable: &VariableDeclaration) -> lsp_types::CompletionItem {
    let name = variable.name.item.0;
    lsp_types::CompletionItem {
        // An editor sorts by the label otherwise. No name starts with a digit.
        sort_text: format!("0{name}").wrap_some(),
        ..completion_item(
            &CompletionCandidate {
                name,
                description: written_description(variable.directive_set.as_ref()),
                detail: canonical_type(variable.type_.item.reference()).wrap_some(),
            },
            lsp_types::CompletionItemKind::VARIABLE,
        )
    }
}

/// `true`, `false`, and each variant behind the name of its enum. When the type
/// that is needed is known, also its constructor.
fn constant_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    expected: Option<&IsoType>,
) -> impl Iterator<Item = lsp_types::CompletionItem> {
    let boolean = BOOLEAN.intern().to::<EntityName>();
    entities_for_value(db, client, expected).flat_map(move |entity| {
        let booleans = if entity == boolean {
            [Boolean::False, Boolean::True].as_slice()
        } else {
            &[]
        };
        let booleans = booleans.iter().map(move |boolean| {
            completion_item(
                &CompletionCandidate {
                    name: boolean.into_str(),
                    description: None,
                    detail: entity.to_string().wrap_some(),
                },
                lsp_types::CompletionItemKind::KEYWORD,
            )
        });
        let variants = variants_for_entity(db, client, entity)
            .iter()
            .map(move |variant| {
                let VariantCandidate { candidate, payload } = variant;
                let candidate = CompletionCandidate {
                    name: format!("{entity}.{}", candidate.name),
                    description: candidate.description,
                    detail: candidate.detail.clone(),
                };
                variant_value_item(candidate.reference(), payload.dereference())
            });
        let constructor =
            expected.and_then(|expected| constructor_item(db, client, entity, expected));
        booleans.chain(variants).chain(constructor)
    })
}

/// The start of a struct or a list of type `expected`. Its entity is `entity`.
fn constructor_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    expected: &IsoType,
) -> Option<lsp_types::CompletionItem> {
    let definition = entity_definition(db, client, entity).as_ref()?;
    let (name, snippet, kind) = match definition.body.as_ref().ok()? {
        ConstructorShape::Wrapper(_) => (
            entity.lookup(),
            format!("{entity}($1)"),
            lsp_types::CompletionItemKind::STRUCT,
        ),
        ConstructorShape::Record(_) => (
            entity.lookup(),
            record_snippet(entity, keys_for_entity(db, client, entity)),
            lsp_types::CompletionItemKind::STRUCT,
        ),
        ConstructorShape::Opaque if entity == *ARRAY => (
            "[]",
            "[$1]".to_owned(),
            lsp_types::CompletionItemKind::VALUE,
        ),
        ConstructorShape::Opaque | ConstructorShape::Enum(_) => return None,
    };
    let candidate = CompletionCandidate {
        name,
        description: entity_description(db, client, entity),
        detail: expected.to_string().wrap_some(),
    };
    with_snippet(completion_item(candidate.reference(), kind), snippet).wrap_some()
}

/// `Range { from: $1, until: $2 }`
fn record_snippet(entity: EntityName, keys: &[CompletionCandidate<ValueKeyName>]) -> String {
    if keys.is_empty() {
        return format!("{entity} {{}}");
    }
    let entries = keys
        .iter()
        .zip(1..)
        .map(|(key, place)| format!("{}: ${place}", key.name))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{entity} {{ {entries} }}")
}

/// A variant without its payload, which the author fills in. `payload` is
/// `None` when the variant declares none.
fn variant_value_item(
    variant: &CompletionCandidate<impl ToString>,
    payload: Option<()>,
) -> lsp_types::CompletionItem {
    let item = completion_item(variant, lsp_types::CompletionItemKind::ENUM_MEMBER);
    match payload {
        None => item,
        Some(()) => {
            let snippet = format!("{}($1)", item.label);
            with_snippet(item, snippet)
        }
    }
}

/// `$1`, `$2` and so on in `snippet` are the places that the author fills in.
fn with_snippet(item: lsp_types::CompletionItem, snippet: String) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        insert_text: snippet.wrap_some(),
        insert_text_format: lsp_types::InsertTextFormat::SNIPPET.wrap_some(),
        ..item
    }
}

fn key_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &ObjectLiteralPath<'_>,
) -> Vec<lsp_types::CompletionItem> {
    let written = items_that_parsed(record.inner.0.reference())
        .map(|entry| entry.item.name.item.0)
        .collect::<BTreeSet<_>>();
    keys_for_entity(db, client, record.parent.inner.entity.item.name.item.0)
        .iter()
        .filter(|candidate| !written.contains(&candidate.name))
        .map(|candidate| completion_item(candidate, lsp_types::CompletionItemKind::PROPERTY))
        .collect()
}

/// A type parameter hides an entity with the same name.
fn type_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &TypeAnnotationPath<'_>,
) -> Vec<lsp_types::CompletionItem> {
    let parameters = type_parameters_for_annotation(annotation);
    let entities = entity_names(db, client)
        .iter()
        .filter(|name| {
            !parameters.contains(name.unchecked_conversion::<TypeParameterName>().reference())
        })
        .map(|name| {
            let name = name.dereference();
            let keyword = entity_definition(db, client, name)
                .as_ref()
                .expect("each name in `entity_names` is built in or has a declaration")
                .keyword();
            completion_item(
                &CompletionCandidate {
                    name,
                    description: entity_description(db, client, name),
                    detail: keyword.to_string().wrap_some(),
                },
                match keyword {
                    EntityKeyword::Entity => lsp_types::CompletionItemKind::CLASS,
                    EntityKeyword::Struct => lsp_types::CompletionItemKind::STRUCT,
                    EntityKeyword::Enum => lsp_types::CompletionItemKind::ENUM,
                },
            )
        });
    parameters
        .iter()
        .map(|name| {
            completion_item(
                &CompletionCandidate {
                    name: name.dereference(),
                    description: None,
                    detail: None,
                },
                lsp_types::CompletionItemKind::TYPE_PARAMETER,
            )
        })
        .chain(entities)
        .collect()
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
    use isograph_compiler::ClientId;
    use lsp_types::Position;
    use prelude::Postfix;

    use super::completion_at_lsp_position;
    use crate::test_profile::{db_with, source_path};

    const PET: &str = "iso(`entity Pet`) iso(`field Pet.owner to Pet @description(\"Who owns it.\")`) iso(`field Pet.name`) iso(`field Pet.plain`)";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    /// Returns the completion items at the `|` in the one-line `marked`. The
    /// database holds `PET` in `src/Pet.ts`, and `marked` without its `|` in
    /// `src/x.ts`.
    fn items_at(marked: &str) -> Option<Vec<lsp_types::CompletionItem>> {
        items_with(marked, lsp_types::CompletionClientCapabilities::default())
    }

    fn items_with(
        marked: &str,
        capabilities: lsp_types::CompletionClientCapabilities,
    ) -> Option<Vec<lsp_types::CompletionItem>> {
        let caret = marked.find('|').expect("the fixture marks the caret");
        let mut db = db_with(&[]);
        db.insert_disk_file(path("src/Pet.ts"), PET.to_owned());
        db.insert_disk_file(path("src/x.ts"), marked.replacen('|', "", 1));
        completion_at_lsp_position(
            &db,
            client(),
            path("src/x.ts"),
            Position::new(0, caret as u32),
            capabilities.reference().wrap_some(),
        )
    }

    fn snippet_support(support: bool) -> lsp_types::CompletionClientCapabilities {
        lsp_types::CompletionClientCapabilities {
            completion_item: lsp_types::CompletionItemCapability {
                snippet_support: support.wrap_some(),
                ..Default::default()
            }
            .wrap_some(),
            ..Default::default()
        }
    }

    /// The label of each item at the `|`, and the text that an editor inserts
    /// with places to fill in.
    fn snippets_at(marked: &str, support: bool) -> Vec<(String, Option<String>)> {
        items_with(marked, snippet_support(support))
            .expect("the caret is in a literal")
            .into_iter()
            .map(|item| {
                assert_eq!(
                    item.insert_text_format,
                    item.insert_text
                        .as_ref()
                        .map(|_| lsp_types::InsertTextFormat::SNIPPET)
                );
                (item.label, item.insert_text)
            })
            .collect()
    }

    #[test]
    fn a_value_is_inserted_with_the_places_that_the_author_fills_in() {
        for (type_, value, expected) in [
            (
                "Range",
                "|",
                ("Range", "Range { from: $1, until: $2 }").wrap_vec(),
            ),
            ("Empty", "|", ("Empty", "Empty {}").wrap_vec()),
            ("Meters", "|", ("Meters", "Meters($1)").wrap_vec()),
            ("Array<Pet>", "|", ("[]", "[$1]").wrap_vec()),
            (
                "Option<Pet>",
                "|",
                vec![("Option.None", ""), ("Option.Some", "Option.Some($1)")],
            ),
            (
                "Option<Pet>",
                "Option.|",
                vec![("None", ""), ("Some", "Some($1)")],
            ),
            (
                "Option<Pet>",
                "Option.|(1)",
                vec![("None", ""), ("Some", "")],
            ),
            ("Broken", "Broken.|", vec![("Off", ""), ("On", "On($1)")]),
        ] {
            let marked = format!(
                "iso(`struct Range {{ until: Number, from: Number }}`) iso(`struct Meters(Number)`) iso(`struct Empty {{}}`) iso(`enum Broken {{ Off, On(5) }}`) iso(`field Pet.set(value: {type_})`) iso(`field Pet.card {{ set({value}) }}`)"
            );
            let items = |snippet: fn(&str) -> Option<String>| {
                expected
                    .iter()
                    .map(|(label, text)| (label.dereference().to_owned(), snippet(text)))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                snippets_at(marked.as_str(), true),
                items(|text| (!text.is_empty()).to_option().map(|()| text.to_owned())),
                "{type_} {value}"
            );
            assert_eq!(
                snippets_at(marked.as_str(), false),
                items(|_| None),
                "{type_} {value}"
            );
        }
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
        for arm in [", |", ", So|me => {}"] {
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
    fn a_broken_enum_leaves_completion_in_a_wildcard_available() {
        assert_eq!(
            labels_at(
                "iso(`enum Bad { A, 5 }`) iso(`field<T> T.describe`) iso(`field Pet.bad to Bad`) iso(`field Pet.card { match bad { _ => { | } } }`)"
            ),
            labels(&["describe"]),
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
            labels_at("iso(`field Option<Pet>.card { when Some {}, when | }`)"),
            labels(&["None"])
        );
        assert_eq!(
            labels_at("iso(`field Option<Pet>.card { when Some {}, other: when | }`)"),
            labels(&["None", "Some"])
        );
    }

    #[test]
    fn a_variant_after_an_arrow_is_offered_as_without_a_function() {
        for selection in [
            "fn() => when |",
            "fn() => when | {}",
            "fn() => when | Some {}",
            "fn() => when So|me {}",
            "fn(n: Number) => when |",
        ] {
            let marked = format!("iso(`field Option<Pet>.card {{ when None {{}}, {selection} }}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&["Some"]), "{marked}");
        }
    }

    #[test]
    fn editing_a_variant_name_offers_its_payload_and_description() {
        let items = items_at(
            r#"iso(`enum Mode { Off, On(String) @description("Lit.") }`) iso(`field Mode.card { when O| }`)"#,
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
            labels_at("iso(`field Option<Pet>.card { when Missing {}, when Some { | } }`)"),
            labels(&["name", "owner", "plain"])
        );
    }

    #[test]
    fn a_variant_without_a_payload_offers_the_fields_of_unit() {
        assert_eq!(
            labels_at(
                "iso(`field Unit.EmptyState`) iso(`field<T> T.describe`) iso(`field Option<Pet>.card { when None { | } }`)"
            ),
            labels(&["EmptyState", "describe"])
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
    fn wrong_type_arguments_leave_the_fields_of_the_target_available() {
        let marked = concat!(
            "iso(`entity Page<T>`) ",
            "iso(`field Page<Pet>.count`) ",
            "iso(`field Page<Number>.sum`) ",
            "iso(`field Pet.friends to Page<Pet>`) ",
            "iso(`field Pet.card { friends<Pet> { | } }`)",
        );
        assert_eq!(labels_at(marked), labels(&["count"]));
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
    fn a_name_that_another_selection_has_is_not_offered() {
        assert_eq!(
            labels_at("iso(`field Pet.card { name, | }`)"),
            labels(&["card", "owner", "plain"])
        );
        assert_eq!(
            labels_at("iso(`field Pet.card { plain: name, | }`)"),
            labels(&["card", "name", "owner"])
        );
        assert_eq!(
            labels_at("iso(`field Pet.card { owner { name }, | }`)"),
            labels(&["card", "name", "plain"])
        );
    }

    #[test]
    fn a_name_after_a_selection_on_the_same_line_is_not_offered() {
        for selections in [
            "owner |",
            "owner { name }|",
            "owner { name } |",
            "match owner { Some => {}| }",
            "a |: owner",
        ] {
            let marked = format!("iso(`field Pet.card {{ {selections} }}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&[]), "{marked}");
        }
    }

    #[test]
    fn an_alias_is_a_new_name() {
        assert_eq!(
            labels_at("iso(`field Pet.card { nam|: owner }`)"),
            labels(&[])
        );
    }

    #[test]
    fn a_name_in_front_of_a_selection_offers_every_field() {
        assert_eq!(
            labels_at("iso(`field Pet.card { | owner }`)"),
            labels(&["card", "name", "owner", "plain"])
        );
    }

    #[test]
    fn every_field_can_follow_an_alias() {
        for alias in ["a:|", "a: |", "a: fn() => |"] {
            let marked = format!("iso(`field Pet.card {{ name, {alias} }}`)");
            assert_eq!(
                labels_at(marked.as_str()),
                labels(&["card", "name", "owner", "plain"]),
                "{marked}"
            );
        }
    }

    /// `Pet.set` takes the arguments around the caret.
    fn labels_in_arguments(parameters: &str, arguments: &str) -> Option<Vec<String>> {
        let marked = format!("iso(`field Pet.card{parameters} {{ set{arguments} }}`)");
        labels_at(marked.as_str())
    }

    /// The labels where a value can be written, with the values that need no
    /// declaration.
    fn values(names: &[&str]) -> Option<Vec<String>> {
        let constants = [
            "Option.None",
            "Option.Some",
            "Result.Err",
            "Result.Ok",
            "false",
            "true",
        ];
        labels([constants.as_slice(), names].concat().as_slice())
    }

    #[test]
    fn an_argument_offers_each_parameter() {
        for arguments in ["(|)", "(fi|)", "(1, |)", "(|, 1)", "(first, |)"] {
            assert_eq!(
                labels_in_arguments("(first: Number, second: Pet)", arguments),
                values(&["first", "second"]),
                "{arguments:?}"
            );
        }
    }

    #[test]
    fn a_value_inside_a_value_offers_each_parameter() {
        for arguments in [
            "([|])",
            "([1, |])",
            "(Range { from: | })",
            "(Range { from: 1, to: [|] })",
            "(Cursor(|))",
            "(Option.Some(|))",
        ] {
            assert_eq!(
                labels_in_arguments("(first: Number)", arguments),
                values(&["first"]),
                "{arguments:?}"
            );
        }
    }

    /// The labels at the `|` in `selections`, which are in a field whose
    /// parameters have different types.
    fn labels_by_type(selections: &str) -> Option<Vec<String>> {
        labels_at(
            [
                "iso(`struct Range { from: Number, until: Option<Number> }`)",
                "iso(`struct Meters(Number)`)",
                "iso(`struct Pair<A> { count: Number, item: A }`)",
                "iso(`field Pet.number(value: Number)`)",
                "iso(`field Pet.flag(value: Boolean)`)",
                "iso(`field Pet.option(value: Option<Number>)`)",
                "iso(`field Pet.nested(value: Option<Option<Number>>)`)",
                "iso(`field Pet.list(value: Array<Option<Number>>)`)",
                "iso(`field Pet.range(value: Range)`)",
                "iso(`field Pet.meters(value: Meters)`)",
                "iso(`field Pet.pair(value: Pair<String>)`)",
                "iso(`field Pet.same<A>(left: A, right: Option<A>)`)",
                "iso(`field Pet.mixed<A>(count: Number, item: A)`)",
                "iso(`field Pet.broken(value: Missing, other: Number)`)",
                "iso(`field Pet.maybe to Option<Pet>`)",
                "iso(`field<A> Option<A>.or(other: A)`)",
                format!("iso(`field Pet.card<T>(n: Number, o: Option<Number>, s: String, t: T, u: Missing) {{ {selections} }}`)").as_str(),
            ]
            .join(" ")
            .as_str(),
        )
    }

    #[test]
    fn a_value_offers_what_fits_the_type_that_is_needed_there() {
        for (selections, expected) in [
            ("number(|)", ["n", "u"].as_slice()),
            ("flag(|)", &["false", "true", "u"]),
            ("option(|)", &["Option.None", "Option.Some", "o", "u"]),
            ("option(Option.Some(|))", &["n", "u"]),
            ("option(Option<Number>.Some(|))", &["n", "u"]),
            (
                "nested(Option.Some(|))",
                &["Option.None", "Option.Some", "o", "u"],
            ),
            ("nested(Option.Some(Option.Some(|)))", &["n", "u"]),
            ("list([|])", &["Option.None", "Option.Some", "o", "u"]),
            ("list([o, Option.Some(|)])", &["n", "u"]),
            ("range(Range { from: | })", &["n", "u"]),
            (
                "range(Range { from: 1, until: | })",
                &["Option.None", "Option.Some", "o", "u"],
            ),
            ("meters(Meters(|))", &["n", "u"]),
            ("pair(Pair { item: | })", &["s", "u"]),
            ("same<String>(|)", &["s", "u"]),
            ("same<T>(|)", &["t", "u"]),
            ("same<T>(t, Option.Some(|))", &["t", "u"]),
            ("maybe { or(|) }", &["u"]),
            ("range(|)", &["Range", "u"]),
            ("meters(|)", &["Meters", "u"]),
            ("pair(|)", &["Pair", "u"]),
            ("list(|)", &["[]", "u"]),
            ("same<Array<Range>>([|], Option.None)", &["Range", "u"]),
            ("same<Pet>(|)", &["u"]),
            ("fn(n: String) => same<String>(|)", &["n", "s", "u"]),
        ] {
            assert_eq!(labels_by_type(selections), labels(expected), "{selections}");
        }
    }

    #[test]
    fn a_value_whose_brackets_are_open_offers_what_fits() {
        for selections in [
            "option(Option.Some(|",
            "list([Option.Some(|",
            "list([o, Option.Some(|)",
            "range(Range { from: |",
            "range(Range { from: |, until: Option.None })",
            "range(Range { from: |\n until: Option.None })",
        ] {
            assert_eq!(
                labels_by_type(selections),
                labels(&["n", "u"]),
                "{selections}"
            );
        }
    }

    #[test]
    fn a_value_offers_everything_when_the_type_that_is_needed_is_not_known() {
        for selections in [
            "missing(|)",
            "number(1, |)",
            "broken(|)",
            "same(|)",
            "same<Missing>(|)",
            "mixed(1, |)",
            "mixed<Missing>(1, |)",
            "missing(Option.Some(|))",
            "option(Option.None(|))",
            "option(Option.Some(1, |))",
            "option(Missing(|))",
            "number(Option.Some(|))",
        ] {
            assert_eq!(
                labels_by_type(selections),
                values(&["n", "o", "s", "t", "u"]),
                "{selections}"
            );
        }
    }

    #[test]
    fn a_payload_of_type_unit_offers_only_a_unit() {
        let marked = "iso(`enum Mode { Off, On(Unit) }`) iso(`field Pet.mode(value: Mode)`) iso(`field Pet.card(n: Number, u: Unit) { mode(Mode.On(|)) }`)";
        assert_eq!(labels_at(marked), labels(&["u"]));
    }

    #[test]
    fn a_mistake_around_a_value_leaves_its_type_known() {
        for selections in [
            "missing(Range { from: | })",
            "number(Range { from: | })",
            "missing(Option<Number>.Some(|))",
            "missing(Pair { count: | })",
            "broken(1, |)",
            "broken(1 2, |)",
            "mixed(|, s)",
            "mixed<Missing>(|, s)",
            "mixed<Number, Number>(|, s)",
        ] {
            assert_eq!(
                labels_by_type(selections),
                labels(&["n", "u"]),
                "{selections}"
            );
        }
    }

    #[test]
    fn a_parameter_that_did_not_parse_leaves_the_types_of_the_others_known() {
        let marked = "iso(`field Pet.number(value: Number)`) iso(`field Pet.card(5, n: Number, s: String) { number(|) }`)";
        assert_eq!(labels_at(marked), labels(&["n"]));
    }

    #[test]
    fn a_constructor_is_offered_with_the_type_that_is_needed() {
        let items = items_at("iso(`struct Pair<A> @description(\"Two of a kind.\") { item: A }`) iso(`field Pet.pair(value: Pair<String>)`) iso(`field Pet.card { pair(|) }`)")
            .expect("the caret is in a literal");
        let [pair] = items.as_slice() else {
            panic!("only the constructor fits");
        };
        assert_eq!(pair.kind, lsp_types::CompletionItemKind::STRUCT.wrap_some());
        assert_eq!(pair.detail, "Pair<String>".to_owned().wrap_some());
        assert_eq!(
            pair.documentation,
            lsp_types::Documentation::String("Two of a kind.".to_owned()).wrap_some()
        );
    }

    #[test]
    fn an_editor_shows_the_parameters_before_the_other_values() {
        let items = items_at("iso(`field Pet.card(zone: Number) { set(|) }`)")
            .expect("the caret is in a literal");
        let first = items
            .iter()
            .min_by_key(|item| item.sort_text.as_ref().unwrap_or(item.label.reference()));
        assert_eq!(first.map(|item| item.label.as_str()), "zone".wrap_some());
    }

    #[test]
    fn an_unclosed_argument_list_offers_each_parameter() {
        for selections in [
            "set(|",
            "set(fi|",
            "set(1, |",
            "set([|",
            "set(Range { from: |",
            "set(|\n later: fn() => set(first)",
        ] {
            for end in [" }", ""] {
                let marked =
                    format!("iso(`field Pet.card(first: Number) {{ owner {{ {selections}{end}`)");
                assert_eq!(labels_at(marked.as_str()), values(&["first"]), "{marked}");
            }
        }
    }

    #[test]
    fn a_value_offers_the_variants_after_the_name_of_an_enum() {
        for arguments in [
            "(Option.|)",
            "(Option.No|)",
            "(Option.|(1))",
            "(Option<Pet>.|)",
            "([Option.|])",
            "(Range { from: Option.| })",
            "(Option.Some(Option.|))",
            "(Option.|",
            "(Option.|, 1)",
        ] {
            assert_eq!(
                labels_in_arguments("(first: Number)", arguments),
                labels(&["None", "Some"]),
                "{arguments:?}"
            );
        }
    }

    #[test]
    fn a_name_that_is_not_an_enum_has_no_variants() {
        for arguments in ["(Pet.|)", "(Missing.|)", "(first.|)", "(Never.|)"] {
            assert_eq!(
                labels_in_arguments("(first: Number)", arguments),
                labels(&[]),
                "{arguments:?}"
            );
        }
    }

    #[test]
    fn a_function_adds_its_own_parameters() {
        let marked = "iso(`field Pet.card(outer: Number) { set(outer), later: fn(inner: String) => fn(last: Pet) => set(|) }`)";
        assert_eq!(labels_at(marked), values(&["inner", "last", "outer"]));
        assert_eq!(
            labels_at("iso(`fn(id: Number) => set(|)`)"),
            values(&["id"])
        );
        assert_eq!(
            labels_at(
                "iso(`field Pet.card(outer: Number) { set(|), later: fn(inner: String) => set(inner) }`)"
            ),
            values(&["outer"])
        );
    }

    #[test]
    fn a_parameter_is_offered_with_its_type_and_its_description() {
        let items = items_at(
            r#"iso(`field Pet.card(id: Number, all: Array<Pet> @description("In order.")) { later: fn(id: String) => set(|) }`)"#,
        )
        .expect("the caret is in a literal");
        let [id, all, false_, ..] = items.as_slice() else {
            panic!("a value has more than two candidates");
        };
        assert_eq!(false_.label, "false", "the inner `id` hides the outer one");
        assert_eq!(id.kind, lsp_types::CompletionItemKind::VARIABLE.wrap_some());
        assert_eq!(id.label, "id");
        assert_eq!(id.detail, "String".to_owned().wrap_some());
        assert_eq!(id.documentation, None);
        assert_eq!(all.label, "all");
        assert_eq!(all.detail, "Array<Pet>".to_owned().wrap_some());
        assert_eq!(
            all.documentation,
            lsp_types::Documentation::String("In order.".to_owned()).wrap_some()
        );
    }

    #[test]
    fn a_mistake_elsewhere_leaves_the_parameters_available() {
        for marked in [
            "iso(`field Pet.card(first: Missing) { set(|) }`)",
            "iso(`field Pet.card(first: Pet<Pet>) { set(|) }`)",
            "iso(`field Pet.card(5, first: Number) { set(|) }`)",
            "iso(`field Missing.card(first: Number) to Nope { missing { set(|) } }`)",
        ] {
            assert_eq!(labels_at(marked), values(&["first"]), "{marked}");
        }
    }

    #[test]
    fn without_parameters_the_constants_are_offered() {
        for (parameters, arguments) in [
            ("", "(|)"),
            ("()", "(|)"),
            ("(true: Number, false: Number)", "(|)"),
        ] {
            assert_eq!(
                labels_in_arguments(parameters, arguments),
                values(&[]),
                "{parameters} {arguments}"
            );
        }
    }

    #[test]
    fn a_value_offers_the_variants_of_a_declared_enum() {
        let items = items_at(
            r#"iso(`enum Size { Compact @description("Fits in a list."), Custom(Number) }`) iso(`field Pet.card { set(|) }`)"#,
        )
        .expect("the caret is in a literal");
        let item = |label: &str| {
            items
                .iter()
                .find(|item| item.label == label)
                .expect("the label is offered")
        };
        let compact = item("Size.Compact");
        assert_eq!(
            compact.kind,
            lsp_types::CompletionItemKind::ENUM_MEMBER.wrap_some()
        );
        assert_eq!(
            compact.documentation,
            lsp_types::Documentation::String("Fits in a list.".to_owned()).wrap_some()
        );
        assert_eq!(item("Size.Custom").detail, "Number".to_owned().wrap_some());
    }

    #[test]
    fn no_value_is_offered_where_none_can_stand() {
        for (parameters, arguments) in [
            ("(first: Number)", "(first |)"),
            ("(first: Number)", "(Range { | })"),
            ("(first: Number)", "(1 |)"),
            ("(first: Number, |)", "(first)"),
        ] {
            assert_eq!(
                labels_in_arguments(parameters, arguments),
                labels(&[]),
                "{parameters} {arguments}"
            );
        }
    }

    #[test]
    fn an_argument_of_a_directive_offers_what_fits_and_no_variable() {
        for (directive, expected) in [
            ("@source(|)", labels(&[])),
            (
                r#"@source("a", |)"#,
                labels(&["Option.None", "Option.Some"]),
            ),
            (r#"@source("a", Option.Some(|))"#, labels(&["SourceRange"])),
            ("@disposable(|)", values(&[])),
        ] {
            assert_eq!(
                labels_in_arguments(format!("(first: String) {directive}").as_str(), ""),
                expected,
                "{directive}"
            );
        }
    }

    /// The labels where a type can be written, with the names of the built-in
    /// entities.
    fn types(names: &[&str]) -> Option<Vec<String>> {
        let built_in = [
            "Array",
            "Boolean",
            "Never",
            "Number",
            "Option",
            "Result",
            "Root",
            "SourcePosition",
            "SourceRange",
            "String",
            "Unit",
        ];
        labels([built_in.as_slice(), names].concat().as_slice())
    }

    #[test]
    fn a_place_for_a_type_offers_the_entities() {
        for marked in [
            "iso(`field Pet.card(first: |)`)",
            "iso(`field Pet.card(first: Pe|)`)",
            "iso(`field Pet.card(first: |, second: Pet)`)",
            "iso(`field Pet.card(first: Array<|>)`)",
            "iso(`field Pet.card to |`)",
            "iso(`field Pet.card to | @disposable { name }`)",
            "iso(`field Pet.card to Option<|>`)",
            "iso(`field |.card`)",
            "iso(`field Option<|>.card`)",
            "iso(`field Pet.card { get<|> }`)",
            "iso(`field Pet.card { later: fn(first: |) => name }`)",
            "iso(`fn(first: |) => name`)",
        ] {
            assert_eq!(labels_at(marked), types(&["Pet"]), "{marked}");
        }
    }

    #[test]
    fn a_declaration_of_an_entity_offers_the_entities_and_itself() {
        for marked in [
            "iso(`struct Item(|)`)",
            "iso(`struct Item { key: | }`)",
            "iso(`struct Item { key: Array<|> }`)",
            "iso(`enum Item { One(|) }`)",
        ] {
            assert_eq!(labels_at(marked), types(&["Item", "Pet"]), "{marked}");
        }
    }

    #[test]
    fn an_unclosed_list_of_parameters_offers_the_entities() {
        for marked in [
            "iso(`field Pet.card(first: |`)",
            "iso(`field Pet.card(first: | { name }`)",
            "iso(`field Pet.card(first: Array<|>`)",
        ] {
            assert_eq!(labels_at(marked), types(&["Pet"]), "{marked}");
        }
    }

    #[test]
    fn a_type_can_name_the_type_parameters_in_scope() {
        for (marked, names) in [
            (
                "iso(`field<A> Option<A>.card<B>(first: |)`)",
                vec!["A", "B", "Pet"],
            ),
            (
                "iso(`field<A> Option<A>.card<B> to |`)",
                vec!["A", "B", "Pet"],
            ),
            ("iso(`field<A> Option<|>.card<B>`)", vec!["A", "Pet"]),
            (
                "iso(`field<A> Option<A>.card { later: fn<B>(first: |) => get }`)",
                vec!["A", "B", "Pet"],
            ),
            ("iso(`fn<B>() => get<|>`)", vec!["B", "Pet"]),
            (
                "iso(`field<A> Option<A>.card @source(\"a\", Option<|>.None)`)",
                "Pet".wrap_vec(),
            ),
            ("iso(`struct Item<T> { key: | }`)", vec!["Item", "Pet", "T"]),
            ("iso(`enum Item<T> { One(|) }`)", vec!["Item", "Pet", "T"]),
        ] {
            assert_eq!(labels_at(marked), types(names.as_slice()), "{marked}");
        }
    }

    #[test]
    fn a_type_parameter_hides_the_entity_with_its_name() {
        assert_eq!(
            labels_at("iso(`field Pet.card<Pet>(first: |)`)"),
            types(&["Pet"])
        );
    }

    #[test]
    fn an_entity_is_offered_with_its_keyword_and_its_description() {
        let items = items_at(
            r#"iso(`struct Edge<T> @description("A step.") { node: T }`) iso(`field Pet.card<T>(first: |)`)"#,
        )
        .expect("the caret is in a literal");
        let item = |label: &str| {
            items
                .iter()
                .find(|item| item.label == label)
                .expect("the label is offered")
        };
        let edge = item("Edge");
        assert_eq!(edge.kind, lsp_types::CompletionItemKind::STRUCT.wrap_some());
        assert_eq!(edge.detail, "struct".to_owned().wrap_some());
        assert_eq!(
            edge.documentation,
            lsp_types::Documentation::String("A step.".to_owned()).wrap_some()
        );
        assert_eq!(
            item("T").kind,
            lsp_types::CompletionItemKind::TYPE_PARAMETER.wrap_some()
        );
    }

    #[test]
    fn a_new_name_is_not_completed() {
        for marked in [
            "iso(`entity |`)",
            "iso(`entity It|em`)",
            "iso(`field Pet.card(|: Pet)`)",
            "iso(`field Pet.card<|>`)",
            "iso(`struct Item { |: Pet }`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked}");
        }
    }

    #[test]
    fn a_directive_that_the_place_accepts_is_offered() {
        let of_entity = ["description", "readonly", "source"].as_slice();
        let of_field = ["description", "disposable", "source"].as_slice();
        let of_key = ["description", "id", "source"].as_slice();
        let description_and_source = ["description", "source"].as_slice();
        let description = ["description"].as_slice();
        for (marked, names) in [
            ("iso(`field Pet.card @|`)", of_field),
            ("iso(`field Pet.card to Pet @dis| { name }`)", of_field),
            ("iso(`field Pet.card @dis|posable`)", of_field),
            ("iso(`field Pet.card @other @|`)", of_field),
            ("iso(`struct Item { key: Number @| }`)", of_key),
            ("iso(`struct Item { key: Number @|`)", of_key),
            ("iso(`entity Item @|`)", of_entity),
            ("iso(`entity Item @read|`)", of_entity),
            ("iso(`entity Item @readonly @|`)", description_and_source),
            ("iso(`enum Item { Some @| }`)", description_and_source),
            ("iso(`field Pet.card(size: Number @|)`)", description),
            ("iso(`fn(size: Number @|) => name`)", description),
            (
                "iso(`field Pet.card @disposable @|`)",
                description_and_source,
            ),
            (
                "iso(`field Pet.card @| @disposable`)",
                description_and_source,
            ),
        ] {
            assert_eq!(labels_at(marked), labels(names), "{marked}");
        }
    }

    #[test]
    fn a_directive_that_the_place_does_not_accept_or_has_already_is_not_offered() {
        for marked in [
            "iso(`entity Item @description(\"a\") @readonly @source(\"a\", Option.None) @|`)",
            "iso(`field Pet.card { name @| }`)",
            "iso(`field Option<Pet>.card { when Some @| {} }`)",
            "iso(`fn() => name @|`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked}");
        }
    }

    #[test]
    fn a_record_value_offers_the_keys_that_it_does_not_write() {
        for (value, names) in [
            ("Range { | }", ["from", "until"].as_slice()),
            ("Range { fr| }", ["from", "until"].as_slice()),
            ("Range { |: 1 }", ["from", "until"].as_slice()),
            ("Range { from: 1, | }", ["until"].as_slice()),
            ("Range { |, until: 1 }", ["from"].as_slice()),
            ("Range { until: , | }", ["from"].as_slice()),
            ("Range { |", ["from", "until"].as_slice()),
            ("[Range { | }]", ["from", "until"].as_slice()),
            ("Missing { | }", [].as_slice()),
            ("Pet { | }", [].as_slice()),
            ("Option { | }", [].as_slice()),
        ] {
            let marked = format!(
                "iso(`struct Range {{ from: Number, until: Number }}`) iso(`field Pet.card {{ set({value}) }}`)"
            );
            assert_eq!(labels_at(marked.as_str()), labels(names), "{value}");
        }
    }

    #[test]
    fn a_key_is_offered_with_its_type_and_its_description() {
        let items = items_at(
            r#"iso(`struct Range<T> { from: Array<T> @description("The start.") }`) iso(`fn() => set(Range { | })`)"#,
        )
        .expect("the caret is in a literal");
        let [from] = items.as_slice() else {
            panic!("the struct has one key");
        };
        assert_eq!(
            from.kind,
            lsp_types::CompletionItemKind::PROPERTY.wrap_some()
        );
        assert_eq!(from.detail, "Array<T>".to_owned().wrap_some());
        assert_eq!(
            from.documentation,
            lsp_types::Documentation::String("The start.".to_owned()).wrap_some()
        );
    }

    #[test]
    fn outside_every_literal_is_none() {
        assert_eq!(labels_at("const a = 1;| iso(`field Pet.card { }`)"), None);
        assert_eq!(labels_at("iso(`field Pet.card { }`) |"), None);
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
    fn a_function_literal_without_its_arrow_offers_fields() {
        for literal in ["fn() |", "fn |"] {
            let marked = format!("iso(`field Root.page`) iso(`{literal}`)");
            assert_eq!(labels_at(marked.as_str()), labels(&["page"]), "{marked}");
        }
    }

    #[test]
    fn inside_a_literal_but_not_in_a_selection_set_is_empty() {
        for marked in [
            "iso(`field Root.page`) iso(`f|n() =>`)",
            "iso(`field Root.page`) iso(`fn(|) =>`)",
            "iso(`field Root.page`) iso(`fn|`)",
            "iso(`field Root.page`) iso(`fn(|)`)",
            "iso(`fi|eld Pet.card { }`)",
            "iso(`field Pet.card { name(1|) }`)",
            "iso(`|field Pet.card { }`)",
            "iso(`field Pet.card|`)",
            "iso(`field Pet.card { name }|`)",
            "iso(`field Root.pet to Pet`) iso(`fn() => pet { name }|`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked:?}");
        }
    }

    #[test]
    fn a_record_whose_type_does_not_resolve_has_no_fields() {
        for marked in [
            "iso(`field Nope.next`) iso(`field Nope.card { | }`)",
            "iso(`field Option<Pet>.next`) iso(`field Option<Nope>.card { | }`)",
            "iso(`field Pet.card { plain { | } }`)",
        ] {
            assert_eq!(labels_at(marked), labels(&[]), "{marked}");
        }
    }

    #[test]
    fn a_record_whose_type_does_not_resolve_has_no_variants() {
        assert_eq!(
            labels_at("iso(`field Option<Nope>.card { when Some| {} }`)"),
            labels(&[])
        );
    }

    #[test]
    fn a_field_defined_twice_is_offered_with_its_first_definition() {
        let mut db = db_with(&[]);
        db.insert_disk_file(
            path("src/Pet.ts"),
            "iso(`entity Pet`) iso(`field Pet.a to Pet @description(\"Once.\")`) iso(`field Pet.b to Pet @description(\"First.\")`) iso(`field Pet.b @description(\"Second.\")`)".to_owned(),
        );
        let marked = "iso(`field Pet.card { | }`)";
        db.insert_disk_file(path("src/x.ts"), marked.replacen('|', "", 1));
        let caret = marked.find('|').expect("the fixture marks the caret") as u32;
        let items = completion_at_lsp_position(
            &db,
            client(),
            path("src/x.ts"),
            Position::new(0, caret),
            None,
        )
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

    #[test]
    fn a_type_argument_with_an_error_does_not_hide_the_fields_of_a_target_without_it() {
        let items = items_at(concat!(
            "iso(`entity Dog`) iso(`field Option<Dog>.name`) ",
            "iso(`field Root.get<A, B> to Option<B>`) ",
            "iso(`field Root.page { get<Missing, Dog> { | } }`)",
        ))
        .expect("the caret is in a literal");
        assert_eq!(
            items
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            ["name"]
        );
    }

    #[test]
    fn a_member_is_offered_with_its_type_and_its_description() {
        let items = items_at(
            r#"iso(`struct Edge<T> { all: Array<T> @description("In order."), node: T }`) iso(`field Edge<Pet>.card { node, | }`)"#,
        )
        .expect("the caret is in a literal");
        let [all, card] = items.as_slice() else {
            panic!("one of the two members is not selected yet");
        };
        assert_eq!(card.label, "card");
        assert_eq!(all.label, "all");
        assert_eq!(all.detail, "Array<Pet>".to_owned().wrap_some());
        assert_eq!(
            all.documentation,
            lsp_types::Documentation::String("In order.".to_owned()).wrap_some()
        );
    }
}
