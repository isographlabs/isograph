use intern::string_key::Intern;
use isograph_parser::{ParseError, Selection, SelectionBody, parse_error_in};
use prelude::Postfix;
use span::{Span, WithSpan};

use super::{removal, unique_declaration};
use crate::{ClientId, CompilationProfile, IsographDb, QuickFix, SelectableKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
#[error("Field `{0}` has no target to select into.")]
pub struct SelectionSetOnFieldWithoutTargetError(pub SelectableKey);

impl SelectionSetOnFieldWithoutTargetError {
    pub(super) fn removal<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        selection: &Selection,
        errors: &[WithSpan<ParseError>],
    ) -> Option<QuickFix> {
        let nested = selection.selection_set.as_ref()?.as_ref().ok()?;
        // Removing only the braces would leave the match keyword.
        if matches!(nested.item, SelectionBody::Match(_))
            || parse_error_in(nested.location, errors).is_some()
        {
            return None;
        }
        let (declaration, _) = unique_declaration(db, client, self.0)?;
        let previous = if let Some(directives) = selection.directive_set.as_ref() {
            directives.location
        } else if let Some(arguments) = selection.arguments.as_ref() {
            arguments.location
        } else if let Some(types) = selection.type_arguments.as_ref() {
            types.as_ref().ok()?.location
        } else {
            selection.name.location
        };
        let span = Span::new(previous.end, nested.location.end);
        removal(
            declaration,
            span,
            format!("Remove the selection set from `{}`", self.0.selectable).intern(),
        )
        .wrap_some()
    }
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with};
    use crate::{LiteralId, ValidationError, iso_literal_validation_errors};

    #[test]
    fn no_edit_is_offered_that_would_leave_invalid_syntax() {
        for selection in ["match label { _ => {} }", "label { nested } 5"] {
            let page =
                format!("iso(`field String.label`) iso(`field String.page {{ {selection} }}`)");
            let db = db_with(&[("src/page.ts", page.as_str())]);
            let literal = LiteralId {
                client: CLIENT,
                path: "src/page.ts".intern().to(),
                index: 1,
            };
            let problem = iso_literal_validation_errors(db.reference(), literal)
                .iter()
                .find(|error| {
                    matches!(
                        error.message,
                        ValidationError::SelectionSetOnFieldWithoutTarget(_)
                    )
                })
                .expect("label has no target");
            assert!(problem.code_actions.is_empty(), "{selection}");
        }
    }

    #[test]
    fn a_selection_set_diagnostic_carries_the_edit_that_preserves_the_argument_list() {
        let page = "iso(`field String.page { first: take(1) { nested } }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take(n: Number)`)"),
            ("src/page.ts", page),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: "src/page.ts".intern().to(),
            index: 0,
        };
        let errors = iso_literal_validation_errors(db.reference(), literal).as_slice();
        let [problem] = errors else {
            panic!("the only invalid selection is the set under take");
        };
        let [fix] = problem.code_actions.as_slice() else {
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
