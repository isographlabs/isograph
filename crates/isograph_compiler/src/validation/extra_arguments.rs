use std::fmt::Display;

use intern::string_key::Intern;
use isograph_parser::{ArgumentList, complete};
use prelude::Postfix;
use span::{Span, WithSpan};

use super::removal;
use crate::QuickFix;

/// The edit that removes the arguments in `list`, which are passed to `callee`,
/// after the first `declared`.
pub(crate) fn extra_argument_removal(
    callee: impl Display,
    declared: usize,
    list: &WithSpan<ArgumentList>,
) -> Option<QuickFix> {
    let arguments = list.item.0.as_slice();
    let span = match arguments.get(..declared)?.last() {
        Some(kept) => {
            complete(arguments)?;
            Span::new(kept.location.end, arguments.last()?.location.end)
        }
        None => list.location,
    };
    removal(
        span,
        format!("Remove extra arguments from `{callee}`").intern(),
    )
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{LiteralId, QuickFix, iso_literal_validation_errors};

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
        let [QuickFix::EditLiteral(fix)] = first.code_actions.as_slice() else {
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

    #[test]
    fn a_list_that_a_field_does_not_accept_is_removed_also_when_an_argument_did_not_parse() {
        let page = "iso(`field String.page { take(1 2) }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take`)"),
            ("src/page.ts", page),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let [error] = iso_literal_validation_errors(db.reference(), literal).as_slice() else {
            panic!("the selection passes one argument that parsed");
        };
        let [QuickFix::EditLiteral(fix)] = error.code_actions.as_slice() else {
            panic!("the declaration is unambiguous");
        };
        assert_eq!(&page["iso(`".len()..][fix.span.0.as_usize_range()], "(1 2)");
    }

    #[test]
    fn a_syntax_error_in_the_declaration_prevents_the_edit() {
        let db = db_with(&[
            (
                "src/take.ts",
                "iso(`field String.take(n: Array<Number, m: Number>)`)",
            ),
            ("src/page.ts", "iso(`field String.page { take([1], 2) }`)"),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let [error] = iso_literal_validation_errors(db.reference(), literal).as_slice() else {
            panic!("the selection passes one argument more than the parameters that parsed");
        };
        assert!(error.code_actions.is_empty());
    }

    #[test]
    fn an_argument_too_many_for_a_directive_has_an_edit_that_removes_it() {
        let page = "iso(`field String.page @disposable(1)`)";
        let db = db_with(&[("src/page.ts", page)]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let [error] = iso_literal_validation_errors(db.reference(), literal).as_slice() else {
            panic!("the directive takes no arguments");
        };
        let [QuickFix::EditLiteral(fix)] = error.code_actions.as_slice() else {
            panic!("the list of arguments parses");
        };
        assert_eq!(fix.title, "Remove extra arguments from `@disposable`");
        assert_eq!(&page["iso(`".len()..][fix.span.0.as_usize_range()], "(1)");
    }
}
