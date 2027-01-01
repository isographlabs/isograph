use intern::string_key::Intern;
use isograph_parser::{Selection, SelectionBody};
use prelude::Postfix;
use span::Span;

use super::{TypeSource, removal, unique_declaration};
use crate::check_value::EnclosingSets;
use crate::selectable_definition::{TargetClause, target_clause};
use crate::{
    ClientId, CompilationProfile, IsographDb, QuickFix, SelectableKey, written_field_name,
};

pub(crate) fn no_target_message<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> String {
    let type_ = match target_clause(db, client, field) {
        Ok(TargetClause::Omitted) => "declares no `to`, so its type is `_`",
        Ok(TargetClause::Written) | Err(_) => "has type `_`",
    };
    let field = written_field_name(db, client, field);
    format!("Field `{field}` {type_}. {NOTHING_TO_SELECT}")
}

pub(crate) fn opaque_record_message(source: Option<TypeSource>) -> String {
    match source {
        Some(source) => format!("{source} has type `_`. {NOTHING_TO_SELECT}"),
        None => NOTHING_TO_SELECT.to_owned(),
    }
}

const NOTHING_TO_SELECT: &str = "Nothing can be selected on a `_`.";

pub(super) fn selection_set_removal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    enclosing_sets: EnclosingSets,
    field: SelectableKey,
    selection: &Selection,
) -> Option<QuickFix> {
    // The `}` after the set can be the one written for an unclosed set or match.
    let EnclosingSets::EachIsClosed = enclosing_sets else {
        return None;
    };
    let nested = selection.selection_set.as_ref()?.as_ref().ok()?;
    // Removing only the braces would leave the match keyword.
    let SelectionBody::Fields(selections) = nested.item.reference() else {
        return None;
    };
    let end = selections.1?.location.end;
    unique_declaration(db, client, field)?;
    let previous = if let Some(directives) = selection.directive_set.as_ref() {
        directives.location
    } else if let Some(arguments) = selection.arguments.as_ref() {
        arguments.location
    } else if let Some(types) = selection.type_arguments.as_ref() {
        types.as_ref().ok()?.location
    } else {
        selection.name.location
    };
    let span = Span::new(previous.end, end);
    removal(
        span,
        format!("Remove the selection set from `{}`", field.selectable).intern(),
    )
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{LiteralId, QuickFix, iso_literal_validation_errors};

    #[test]
    fn no_edit_is_offered_that_would_leave_invalid_syntax() {
        for selection in ["match label { _ => {} }", "label { nested } 5"] {
            let page =
                format!("iso(`field String.label`) iso(`field String.page => {{ {selection} }}`)");
            let db = db_with(&[("src/page.ts", page.as_str())]);
            let literal = LiteralId {
                client: CLIENT,
                path: source_path("src/page.ts"),
                index: 1,
            };
            let problem = iso_literal_validation_errors(db.reference(), literal)
                .iter()
                .find(|error| {
                    error.message
                        == "Field `String.label` declares no `to`, so its type is `_`. Nothing can be selected on a `_`."
                })
                .expect("the type of `label` is `_`");
            assert!(problem.code_actions.is_empty(), "{selection}");
        }
    }

    #[test]
    fn a_selection_set_diagnostic_carries_the_edit_that_preserves_the_argument_list() {
        let page = "iso(`field String.page => { first: take(1) { nested } }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take(n: Number) => {}`)"),
            ("src/page.ts", page),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        let errors = iso_literal_validation_errors(db.reference(), literal).as_slice();
        let [problem] = errors else {
            panic!("the only invalid selection is the set under take");
        };
        let [QuickFix::EditLiteral(fix)] = problem.code_actions.as_slice() else {
            panic!("take has no target");
        };
        assert_eq!(fix.title, "Remove the selection set from `take`");
        assert_eq!(
            &page["iso(`".len()..][fix.span.0.as_usize_range()],
            " { nested }"
        );
        assert_eq!(fix.replacement, "");
    }
}
