use common_lang_types::EntityName;
use isograph_parser::{IsoLiteralItem, SelectionSet, items_that_parsed};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::schema::selectable_kind_of_declaration;
use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableKind, parsed_iso_literal, selectable_kind,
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
    if let Ok(parse) = parsed.item.reference() {
        item_selectable_kinds(db, client, parse.item.item.item.reference(), &mut |kind| {
            kinds.push(kind)
        });
    }
    kinds
}

fn item_selectable_kinds<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &IsoLiteralItem,
    push: &mut impl FnMut(WithSpan<SelectableKind>),
) {
    match item {
        IsoLiteralItem::Entity(_) => {}
        IsoLiteralItem::Entrypoint(declaration) => {
            if let Ok(kind) = selectable_kind(
                db,
                client,
                crate::SelectableKey::bare(
                    declaration.parent_type.item.name.item.0,
                    declaration.name.item.0,
                ),
            ) {
                push(kind.dereference().with_span(declaration.name.location));
            }
        }
        IsoLiteralItem::Selectable(declaration) => {
            push(selectable_kind_of_declaration(declaration).with_span(declaration.name.location));
            if let Some(selection_set) = declaration.selection_set.as_ref() {
                selection_set_kinds(
                    db,
                    client,
                    declaration.parent_name().item.0,
                    selection_set.item.reference(),
                    push,
                );
            }
        }
    }
}

fn selection_set_kinds<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &SelectionSet,
    push: &mut impl FnMut(WithSpan<SelectableKind>),
) {
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        let selection = selection.item.reference();
        let Ok(kind) = selectable_kind(
            db,
            client,
            crate::SelectableKey::bare(parent, selection.name.item.0.unchecked_conversion()),
        ) else {
            return;
        };
        push(kind.dereference().with_span(selection.name.location));
        if let (SelectableKind::To(Some(target)), Some(nested)) =
            (kind.dereference(), selection.selection_set.as_ref())
        {
            selection_set_kinds(db, client, target, nested.item.reference(), push);
        }
    });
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
            kinds("field Query.Page to President { featuredPresident { name missing } missing }"),
            vec![
                (to("President"), "Page"),
                (to("President"), "featuredPresident"),
                (to("Name"), "name"),
            ]
        );
    }

    #[test]
    fn an_entrypoint_lists_the_kind_of_the_selectable_it_names() {
        assert_eq!(
            kinds("entrypoint Query.HomePage"),
            (SelectableKind::Opaque, "HomePage").wrap_vec()
        );
        assert_eq!(kinds("entrypoint Query.missing"), vec![]);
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
            kinds("field Query.x { 1, featuredPresident }"),
            vec![
                (SelectableKind::Opaque, "x"),
                (to("President"), "featuredPresident"),
            ]
        );
    }

    #[test]
    fn an_entity_declaration_and_an_unparsed_literal_list_nothing() {
        assert_eq!(kinds("entity Query"), vec![]);
        assert_eq!(kinds("field {"), vec![]);
    }
}
