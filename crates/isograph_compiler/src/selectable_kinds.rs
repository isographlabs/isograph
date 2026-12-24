use isograph_parser::{IsographResolutionNode as Node, SelectionNameWrapperParent};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::schema::selectable_kind_of_declaration;
use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableKind, for_each_path_with_records,
    parsed_iso_literal, selectable_kind,
};

/// The kind of the selectable at each selectable name of the literal that
/// resolves, in source order. Spans are relative to the literal.
#[memo]
pub fn selectable_kinds_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Vec<WithSpan<SelectableKind>> {
    let parsed = parsed_iso_literal(db, iso_literal_text);
    let mut kinds = Vec::new();
    for_each_path_with_records(parsed, |path, records| match path.item {
        Node::SelectableDeclaration(field) => kinds
            .push(selectable_kind_of_declaration(field.inner).with_span(field.inner.name.location)),
        Node::SelectionNameWrapper(name) => {
            if let SelectionNameWrapperParent::Selection(selection) = name.parent.reference()
                && let Ok(parent) = records.item_context(db, client, selection.parent.reference())
                && let Ok(key) = parent.key(db, client, name.inner.0.unchecked_conversion())
                && let Ok(kind) = selectable_kind(db, client, key)
            {
                kinds.push(kind.dereference().with_span(path.location));
            }
        }
        _ => {}
    });
    kinds
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::selectable_kinds_in_literal;
    use crate::SelectableKind;
    use crate::test_profile::{CLIENT, DEMO, db_with};

    fn kinds(literal: &str) -> Vec<(SelectableKind, &str)> {
        let db = db_with(&[("src/demo.ts", DEMO)]);
        selectable_kinds_in_literal(&db, CLIENT, literal.to_owned())
            .iter()
            .map(|kind| (kind.item, &literal[kind.location.as_usize_range()]))
            .collect()
    }

    #[test]
    fn a_member_has_the_kind_of_a_field_with_a_target() {
        let db = db_with(&[("src/a.iso", "struct Term { number: Number }")]);
        assert_eq!(
            selectable_kinds_in_literal(&db, CLIENT, "field Term.Card { number }".to_owned())
                .iter()
                .map(|kind| kind.item)
                .collect::<Vec<_>>(),
            [SelectableKind::Opaque, to("Number")]
        );
    }

    fn to(entity: &str) -> SelectableKind {
        SelectableKind::To(
            entity
                .intern()
                .to::<common_lang_types::EntityName>()
                .wrap_some(),
        )
    }

    #[test]
    fn a_declaration_lists_its_own_kind_then_each_selection_that_resolves() {
        assert_eq!(
            kinds("field Root.Page to President { featuredPresident { name missing } missing }"),
            vec![
                (to("President"), "Page"),
                (to("President"), "featuredPresident"),
                (to("Name"), "name"),
            ]
        );
    }

    #[test]
    fn match_arms_highlight_fields_on_the_substituted_payload() {
        let db = db_with(&[(
            "src/p.ts",
            "iso(`field Number.pick to Option<String>`) iso(`field String.length`)",
        )]);
        let literal = "field Number.page { match pick { Some => { length } } }";
        let found = selectable_kinds_in_literal(db.reference(), CLIENT, literal.to_owned());
        let last = found.last().expect("the declaration has a name");
        assert_eq!(&literal[last.location.as_usize_range()], "length");
        assert_eq!(last.item, SelectableKind::Opaque);
    }

    #[test]
    fn a_loadable_lists_the_kind_of_the_selectable_it_names() {
        assert_eq!(
            kinds("fn() => HomePage"),
            (SelectableKind::Opaque, "HomePage").wrap_vec()
        );
        assert_eq!(kinds("fn() => missing"), vec![]);
    }

    #[test]
    fn a_selection_set_on_an_entity_that_is_not_defined_lists_only_the_declaration() {
        assert_eq!(
            kinds("field Missing.x { featuredPresident }"),
            (SelectableKind::Opaque, "x").wrap_vec()
        );
    }

    #[test]
    fn a_selection_that_does_not_parse_leaves_the_selections_that_parse() {
        assert_eq!(
            kinds("field Root.x { 1, featuredPresident }"),
            vec![
                (SelectableKind::Opaque, "x"),
                (to("President"), "featuredPresident"),
            ]
        );
    }

    #[test]
    fn a_payload_keeps_its_parent_after_a_broken_nested_selection() {
        assert_eq!(
            kinds(
                "field Option<President>.card { when Some { name { 1, text: asString }, number }, when None {} }"
            ),
            vec![
                (SelectableKind::Opaque, "card"),
                (to("Name"), "name"),
                (to("String"), "asString"),
                (to("Int"), "number"),
            ]
        );
    }

    #[test]
    fn an_entity_declaration_and_an_unparsed_literal_list_nothing() {
        assert_eq!(kinds("entity User"), vec![]);
        assert_eq!(kinds("field {"), vec![]);
    }
}
