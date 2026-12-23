use intern::string_key::Intern;
use isograph_parser::{ParseError, Selection, SelectionBody, parse_error_in};
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use super::{LiteralSite, ValidationError, unique_declaration};
use crate::directive_set::field_directive_set;
use crate::{ClientId, CompilationProfile, FileDiagnostic, IsographDb, SelectableKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, thiserror::Error)]
#[error("Field `{0}` has no target to select into.")]
pub struct SelectionSetOnFieldWithoutTargetError(pub SelectableKey);

impl SelectionSetOnFieldWithoutTargetError {
    pub(super) fn diagnostic<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        call: LiteralSite,
        selection: Option<&Selection>,
        nested: &WithSpan<SelectionBody>,
        errors: &[WithSpan<ParseError>],
    ) -> FileDiagnostic<ValidationError> {
        let removal = selection.and_then(|selection| {
            // Removing only the braces would leave the match keyword.
            if matches!(nested.item, SelectionBody::Match(_))
                || parse_error_in(nested.location, errors).is_some()
            {
                return None;
            }
            let source = unique_declaration(db, client, self.0)?;
            // `field String.f @ User` declares a target with a mistake.
            field_directive_set(db, client, self.0).as_ref().ok()?;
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
            call.removal(
                source,
                span,
                format!("Remove the selection set from `{}`", self.0.selectable).intern(),
            )
            .wrap_some()
        });
        FileDiagnostic {
            code_actions: removal.into_iter().collect(),
            ..call.diagnostic(
                ValidationError::SelectionSetOnFieldWithoutTarget(self).with_span(nested.location),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;

    use crate::compiler_errors_in_file;
    use crate::test_profile::{CLIENT, db_with};

    #[test]
    fn deleting_only_the_match_body_would_leave_invalid_syntax() {
        let db = db_with(&[(
            "src/page.ts",
            "iso(`field String.label`) iso(`field String.page { match label { _ => {} } }`)",
        )]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, "src/page.ts".intern().to())
            .as_deref()
            .expect("the page is in the project");
        let [problem] = errors else {
            panic!("label has no target");
        };
        assert!(problem.code_actions.is_empty());
    }

    #[test]
    fn a_selection_set_diagnostic_carries_the_edit_that_preserves_the_argument_list() {
        let page = "iso(`field String.page { first: take(1) { nested } }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take(n: Number)`)"),
            ("src/page.ts", page),
        ]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, "src/page.ts".intern().to())
            .as_deref()
            .expect("the page is in the project");
        let [problem] = errors else {
            panic!("the only invalid selection is the set under take");
        };
        let [fix] = problem.code_actions.as_slice() else {
            panic!("take has no target");
        };
        assert_eq!(fix.title, "Remove the selection set from `take`");
        assert_eq!(&page[fix.span.0.as_usize_range()], " { nested }");
        assert_eq!(fix.replacement, "");
    }
}
