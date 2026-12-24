use common_lang_types::{EntityName, RelativePathToSourceFile};
use isograph_compiler::{
    ClientId, CompilationProfile, EntityMember, IsographDb, LiteralRecords, LiteralSpan,
    MemberName, SelectableKey, WithFileSpan, for_each_path_with_records,
    iso_literal_starts_in_file, iso_literals_in_file, member_of_key, parsed_iso_literal,
    type_parameter_for_path, variable_for_path,
};
use isograph_parser::{
    IsographResolutionNode as Node, ParsedIsoLiteral, SelectionNameWrapperParent,
    VariableNameWrapperParent, VariantNameWrapperParent,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::entity_or_selectable::{
    NavigationTarget, entity_or_selectable_of_node, schema_declaration_name,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ReferenceTarget {
    Entity(EntityName),
    /// A field.
    Selectable(SelectableKey),
    Member(EntityMember),
}

impl ReferenceTarget {
    /// What a selection of `key` refers to.
    pub(crate) fn of_selection<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        key: SelectableKey,
    ) -> Self {
        match member_of_key(db, client, key) {
            Some(entity) => Self::Member(EntityMember {
                entity,
                member: MemberName::Key(key.selectable.unchecked_conversion()),
            }),
            None => Self::Selectable(key),
        }
    }
}

#[memo]
pub(crate) fn references_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ReferenceTarget>>> {
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    let mut references = Vec::new();
    for (literal, start) in literals.iter().zip(starts) {
        let start = start.dereference();
        let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
        for_each_path_with_records(parsed, |path, records| {
            if let Some(target) = schema_reference(db, client, path.item.reference(), records) {
                references.push(WithFileSpan {
                    item: target,
                    location: LiteralSpan(path.location).in_file(start),
                });
            }
        });
    }
    references.wrap_some()
}

fn schema_reference<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &Node<'_>,
    records: &mut LiteralRecords,
) -> Option<ReferenceTarget> {
    match node {
        Node::TypeParameterNameWrapper(_) | Node::VariableNameWrapper(_) => return None,
        Node::SelectionNameWrapper(name) => {
            let SelectionNameWrapperParent::Selection(selection) = name.parent.reference() else {
                return None;
            };
            return records
                .item_context(db, client, selection.parent.reference())
                .ok()?
                .key(db, client, name.inner.0.unchecked_conversion())
                .ok()
                .map(|key| ReferenceTarget::of_selection(db, client, key));
        }
        Node::VariantNameWrapper(name) => {
            let entity = match name.parent.reference() {
                VariantNameWrapperParent::Selection(variant) => records
                    .item_context(db, client, variant.parent.reference())
                    .ok()?
                    .entity_name()?,
                VariantNameWrapperParent::MatchArm(arm) => records
                    .body_context(db, client, arm.parent.parent.parent.reference())
                    .ok()?
                    .entity_name()?,
                VariantNameWrapperParent::Value(value) => value.inner.entity.item.name.item.0,
                VariantNameWrapperParent::Declaration(_) => return None,
            };
            return ReferenceTarget::Member(EntityMember {
                entity,
                member: MemberName::Variant(name.inner.0),
            })
            .wrap_some();
        }
        node if schema_declaration_name(node).is_some() => return None,
        _ => {}
    }
    match entity_or_selectable_of_node(db, client, node)? {
        NavigationTarget::Schema(target) => target.wrap_some(),
        NavigationTarget::Parameter(_) => None,
    }
}

pub(crate) fn parameter_uses(
    parsed: &ParsedIsoLiteral,
    declaration: LiteralSpan,
    mut visit: impl FnMut(LiteralSpan),
) {
    parsed.for_each_path(|path| {
        let target = match path.item {
            Node::EntityNameWrapper(name) => {
                type_parameter_for_path(name.reference()).map(|parameter| parameter.location)
            }
            Node::VariableNameWrapper(name)
                if matches!(name.parent, VariableNameWrapperParent::Usage(_)) =>
            {
                variable_for_path(name.reference()).map(|variable| variable.name.location)
            }
            _ => None,
        };
        if target == declaration.0.wrap_some() {
            visit(LiteralSpan(path.location));
        }
    });
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpanPostfix};

    use super::{ReferenceTarget, parameter_uses, references_in_file};
    use crate::test_profile::{TestProfile, db_with, source_path};
    use isograph_compiler::LiteralSpan;
    use isograph_compiler::{ClientId, FileSpan, IsographDb, SelectableKey};
    use isograph_parser::parse_iso_literal;

    const PET: &str = "iso(`entity Pet`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";

    fn path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn entity(name: &str) -> ReferenceTarget {
        ReferenceTarget::Entity(name.intern().to())
    }

    fn selectable(entity: &str, name: &str) -> ReferenceTarget {
        ReferenceTarget::Selectable(SelectableKey::bare(
            entity.intern().to(),
            name.intern().to(),
        ))
    }

    fn references_in_x<'a>(
        db: &'a IsographDb<TestProfile>,
        contents: &'a str,
    ) -> impl Iterator<Item = (ReferenceTarget, &'a str)> {
        references_in_file(db, ClientId(1), path("src/x.ts"))
            .as_ref()
            .expect("the fixture writes src/x.ts")
            .iter()
            .map(|reference| {
                (
                    reference.item,
                    &contents[reference.location.0.as_usize_range()],
                )
            })
    }

    /// Returns the references in `contents`, stored as `src/x.ts` in a database
    /// that also holds `files`.
    fn references_beside(files: &[(&str, &str)], contents: &str) -> Vec<(ReferenceTarget, String)> {
        let db = db_with(&[files, &[("src/x.ts", contents)]].concat());
        references_in_x(db.reference(), contents)
            .map(|(target, text)| (target, text.to_owned()))
            .collect()
    }

    fn named(target: ReferenceTarget, text: &str) -> (ReferenceTarget, String) {
        (target, text.to_owned())
    }

    #[test]
    fn entity_names_outside_declarations_are_entity_references() {
        let contents = "iso(`entity Pet`) iso(`fn() => Home`) \
                        iso(`field Pet.x(id: ID, ids: Key) to Owner`) \
                        iso(`field Pet.y to Pet`) iso(`field Pet.z to Pet`)";
        assert_eq!(
            references_beside(&[], contents),
            vec![
                named(selectable("Root", "Home"), "Home"),
                named(entity("Pet"), "Pet"),
                named(entity("ID"), "ID"),
                named(entity("Key"), "Key"),
                named(entity("Owner"), "Owner"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
            ]
        );
    }

    #[test]
    fn spans_are_file_absolute_in_each_literal() {
        let contents = "iso(`entity Pet`)\niso(`field Pet.x { id }`)";
        let db = db_with(&[("src/x.ts", contents)]);
        let start_of = |needle: &str| {
            contents
                .find(needle)
                .expect("the fixture contains the needle")
        };
        assert_eq!(
            references_in_file(db.reference(), ClientId(1), path("src/x.ts")).clone(),
            vec![
                entity("Pet")
                    .with_span(Span::from_usize(start_of("Pet.x"), start_of("Pet.x") + 3))
                    .map_location(FileSpan),
                selectable("Pet", "id")
                    .with_span(Span::from_usize(start_of("id"), start_of("id") + 2))
                    .map_location(FileSpan),
            ]
            .wrap_some()
        );
    }

    #[test]
    fn match_arguments_refer_to_the_enclosing_fields_variables() {
        let text = "field Pet.page(n: Number) { match owner { Some => { pick(n) } } }";
        let parsed = parse_iso_literal(text);
        let span = |pattern: &str| {
            let start = text
                .find(pattern)
                .expect("the fixture contains the variable");
            isograph_compiler::LiteralSpan(Span::from_usize(start, start + 1))
        };
        let mut uses = Vec::new();
        parameter_uses(parsed.reference(), span("n:"), |span| uses.push(span));
        assert_eq!(uses, [span("n)")]);
    }

    #[test]
    fn references_follow_nested_match_arms_to_their_declared_payloads() {
        let schema =
            "iso(`field String.result to Option<Result<String, Number>>`) iso(`field String.size`)";
        let contents = "iso(`field String.page { match result { Some => match { Ok => { size } }, _ => {} } }`)";
        let variant = |entity: &str, name: &str| {
            ReferenceTarget::Member(isograph_compiler::EntityMember {
                entity: entity.intern().to(),
                member: isograph_compiler::MemberName::Variant(name.intern().to()),
            })
        };
        assert_eq!(
            references_beside(&[("src/schema.ts", schema)], contents),
            vec![
                named(entity("String"), "String"),
                named(selectable("String", "result"), "result"),
                named(variant("Option", "Some"), "Some"),
                named(variant("Result", "Ok"), "Ok"),
                named(selectable("String", "size"), "size"),
            ],
        );
    }

    #[test]
    fn selections_resolve_top_down_through_pointers() {
        let contents = "iso(`field Pet.x { owner { n: fullName, bogus } }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET), ("src/owner.ts", OWNER)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "owner"), "owner"),
                named(selectable("Pet", "fullName"), "fullName"),
                named(selectable("Pet", "bogus"), "bogus"),
            ]
        );
    }

    #[test]
    fn parameters_still_resolve_under_an_unknown_field() {
        let text = "field Pet.x<T>(arg: T) { unknown { name<T>(arg) } }";
        let parsed = parse_iso_literal(text);
        for name in ["T", "arg"] {
            let mut spans = text
                .match_indices(name)
                .map(|(start, _)| LiteralSpan(Span::from_usize(start, start + name.len())));
            let declaration = spans.next().expect("the field declares this parameter");
            let mut uses = Vec::new();
            parameter_uses(parsed.reference(), declaration, |span| uses.push(span));
            assert!(uses.into_iter().eq(spans));
        }
    }

    #[test]
    fn a_failed_lookup_stops_its_branch_and_not_its_siblings() {
        let contents = "iso(`field Pet.x { plain { a }, lost { b }, missing { c }, id }`) \
                        iso(`field Gone.y { z }`)";
        let files = [
            ("src/Pet.ts", PET),
            ("src/plain.ts", "iso(`field Pet.plain { id }`)"),
            ("src/lost.ts", "iso(`field Pet.lost to Gone { id }`)"),
        ];
        assert_eq!(
            references_beside(files.reference(), contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "plain"), "plain"),
                named(selectable("Pet", "lost"), "lost"),
                named(selectable("Gone", "b"), "b"),
                named(selectable("Pet", "missing"), "missing"),
                named(selectable("Pet", "id"), "id"),
                named(entity("Gone"), "Gone"),
                named(selectable("Gone", "z"), "z"),
            ]
        );
    }

    #[test]
    fn variant_aliases_are_not_references_and_siblings_use_their_own_payloads() {
        let contents = "iso(`field Result<String, Number>.page { left: when Ok { item }, right: when Err { item } }`)";
        let arm = |name: &str| {
            ReferenceTarget::Member(isograph_compiler::EntityMember {
                entity: "Result".intern().to(),
                member: isograph_compiler::MemberName::Variant(name.intern().to()),
            })
        };
        assert_eq!(
            references_beside(&[], contents),
            vec![
                named(entity("Result"), "Result"),
                named(entity("String"), "String"),
                named(entity("Number"), "Number"),
                named(arm("Ok"), "Ok"),
                named(selectable("String", "item"), "item"),
                named(arm("Err"), "Err"),
                named(selectable("Number", "item"), "item"),
            ]
        );
    }

    #[test]
    fn a_selection_of_a_member_refers_to_the_key_of_the_struct() {
        let contents = "iso(`field Edge<Pet>.page { alias: node { name } }`)";
        let key = |entity: &str, name: &str| {
            ReferenceTarget::Member(isograph_compiler::EntityMember {
                entity: entity.intern().to(),
                member: isograph_compiler::MemberName::Key(name.intern().to()),
            })
        };
        assert_eq!(
            references_beside(
                &[
                    ("src/pet.iso", "struct Pet { name: String }"),
                    ("src/edge.iso", "struct Edge<T> { node: T }"),
                ],
                contents
            ),
            vec![
                named(entity("Edge"), "Edge"),
                named(entity("Pet"), "Pet"),
                named(key("Edge", "node"), "node"),
                named(key("Pet", "name"), "name"),
            ]
        );
    }

    #[test]
    fn a_duplicated_parent_entity_does_not_stop_the_selection_walk() {
        let contents = "iso(`field Pet.x { id }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET), ("src/Pet2.ts", PET)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "id"), "id"),
            ]
        );
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET)], "iso(`field Pet.x to`)"),
            named(entity("Pet"), "Pet").wrap_vec()
        );
        let contents = "iso(`field Pet.x { a, ) }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "a"), "a"),
            ]
        );
    }

    #[test]
    fn a_declaration_that_does_not_parse_has_no_references() {
        for contents in ["iso(`fieldd Pet.x { id }`)", "iso(`field Pet.`)"] {
            assert_eq!(
                references_beside(&[("src/Pet.ts", PET)], contents),
                Vec::new(),
                "{contents:?}"
            );
        }
    }

    #[test]
    fn a_file_without_text_has_no_references() {
        let db = db_with(&[]);
        assert_eq!(
            references_in_file(db.reference(), ClientId(1), path("src/x.ts")).clone(),
            None
        );
    }

    #[test]
    fn a_file_without_literals_or_with_an_empty_literal_has_none() {
        for contents in ["const x = 1;", "iso(``)", "iso(`  `)"] {
            assert_eq!(references_beside(&[], contents), Vec::new(), "{contents:?}");
        }
    }

    #[test]
    fn the_type_of_a_wrapper_that_parsed_is_an_entity_reference() {
        let contents = "iso(`struct W(Cursor)`) iso(`struct E(5)`)";
        assert_eq!(
            references_beside(&[], contents),
            named(entity("Cursor"), "Cursor").wrap_vec()
        );
    }

    #[test]
    fn a_record_references_its_member_types_in_source_order() {
        assert_eq!(
            references_beside(&[], "iso(`struct Page { next: Cursor, count: Number }`)"),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }

    #[test]
    fn an_enum_references_the_parsed_payload_types_in_source_order() {
        let source = "iso(`enum Position { At(Cursor), First, Bad(5), After(Number) }`)";
        assert_eq!(
            references_beside(&[], source),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }
}
