use intern::string_key::Intern;
use isograph_parser::Selection;
use prelude::Postfix;
use span::Span;

use super::{complete, removal, unique_declaration};
use crate::schema::source_entity_definitions;
use crate::{ClientId, CompilationProfile, IsographDb, QuickFix, SelectableKey, member_of_key};

/// The edit that removes the arguments of `selection` after the first
/// `declared`.
pub(crate) fn extra_argument_removal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    declared: usize,
    selection: &Selection,
) -> Option<QuickFix> {
    let list = selection.arguments.as_ref()?;
    complete(list.item.0.reference())?;
    let declaration = match member_of_key(db, client, field) {
        Some(entity) => source_entity_definitions(db, client, entity).next()?.0,
        None => {
            let (declaration, source) = unique_declaration(db, client, field)?;
            if let Some(parameters) = source.item.variable_definitions.as_ref() {
                complete(parameters.item.0.reference())?;
            }
            declaration
        }
    };
    let arguments = list.item.0.as_slice();
    let span = match arguments.get(..declared)?.last() {
        Some(kept) => Span::new(kept.location.end, arguments.last()?.location.end),
        None => list.location,
    };
    removal(
        declaration,
        span,
        format!("Remove extra arguments from `{}`", field.selectable).intern(),
    )
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{LiteralId, iso_literal_validation_errors};

    #[test]
    fn an_argument_of_a_member_can_be_removed() {
        let page = "iso(`field Term.Card { number(1) }`)";
        let db = db_with(&[
            ("src/term.iso", "struct Term { number: Number }"),
            ("src/page.ts", page),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let [error] = iso_literal_validation_errors(db.reference(), literal).as_slice() else {
            panic!("the only mistake is the argument");
        };
        let [fix] = error.code_actions.as_slice() else {
            panic!("the struct is declared once");
        };
        assert_eq!(&page["iso(`".len()..][fix.span.0.as_usize_range()], "(1)");
    }

    #[test]
    fn each_surplus_diagnostic_carries_the_same_edit_for_all_extra_arguments() {
        let page = "iso(`field String.page { take(true, [2, 3], 4) }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take(n: Number)`)"),
            ("src/page.ts", page),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let errors = iso_literal_validation_errors(db.reference(), literal).as_slice();
        let [first, second, mismatch] = errors else {
            panic!("the selection passes two extra arguments and a boolean instead of a number");
        };
        let [fix] = first.code_actions.as_slice() else {
            panic!("the declaration is unambiguous");
        };
        assert_eq!(second.code_actions, first.code_actions);
        assert!(mismatch.code_actions.is_empty());
        assert_eq!(fix.title, "Remove extra arguments from `take`");
        assert_eq!(
            &page["iso(`".len()..][fix.span.0.as_usize_range()],
            ", [2, 3], 4"
        );
        assert_eq!(fix.replacement, "");
    }
}
