use intern::string_key::Intern;
use isograph_parser::{ArgumentList, ParseError, parse_error_in};
use prelude::Postfix;
use span::{Span, WithSpan};

use super::{LiteralSite, ValidationError, unique_declaration};
use crate::{ClientId, CompilationProfile, FileDiagnostic, IsographDb, QuickFix, SelectableKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Too many arguments for `{field}`. Expected {declared}, got {passed}.")]
pub struct TooManyFieldArguments {
    pub field: SelectableKey,
    pub declared: usize,
    pub passed: usize,
}

impl LiteralSite {
    pub(super) fn argument_diagnostics<'a, TProfile: CompilationProfile>(
        self,
        db: &'a IsographDb<TProfile>,
        client: ClientId,
        arguments: Option<&'a WithSpan<ArgumentList>>,
        errors: &'a [WithSpan<ParseError>],
        report: &'a mut impl FnMut(FileDiagnostic<ValidationError>),
    ) -> impl FnMut(WithSpan<ValidationError>) + 'a {
        let mut removal = None;
        move |error| {
            let mut diagnostic = self.diagnostic(error);
            if let ValidationError::TooManyFieldArguments(problem) = diagnostic.message
                && let Some(list) = arguments
                && let Some(edit) =
                    *removal.get_or_insert_with(|| problem.removal(db, client, self, list, errors))
            {
                diagnostic.code_actions.push(edit);
            }
            report(diagnostic);
        }
    }
}

impl TooManyFieldArguments {
    fn removal<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        call: LiteralSite,
        list: &WithSpan<ArgumentList>,
        errors: &[WithSpan<ParseError>],
    ) -> Option<QuickFix> {
        if parse_error_in(list.location, errors).is_some() {
            return None;
        }
        let source = unique_declaration(db, client, self.field)?;
        // Validation counts only the first declaration of each parameter.
        if let Some(parameters) = source.item.variable_definitions.as_ref()
            && (parameters.item.0.len() != self.declared
                || parse_error_in(parameters.location, source.parsed.errors.as_slice()).is_some())
        {
            return None;
        }
        let arguments = list.item.0.as_slice();
        let span = match arguments.get(..self.declared)?.last() {
            Some(kept) => Span::new(kept.location.end, arguments.last()?.location.end),
            None => list.location,
        };
        call.removal(
            source,
            span,
            format!("Remove extra arguments from `{}`", self.field.selectable).intern(),
        )
        .wrap_some()
    }
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;

    use crate::compiler_errors_in_file;
    use crate::test_profile::{CLIENT, db_with};

    #[test]
    fn each_surplus_diagnostic_carries_the_same_edit_for_all_extra_arguments() {
        let page = "iso(`field String.page { take(true, [2, 3], 4) }`)";
        let db = db_with(&[
            ("src/take.ts", "iso(`field String.take(n: Number)`)"),
            ("src/page.ts", page),
        ]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, "src/page.ts".intern().to())
            .as_deref()
            .expect("the page is in the project");
        let [first, second, mismatch] = errors else {
            panic!("the selection passes two extra arguments and a boolean instead of a number");
        };
        let [fix] = first.code_actions.as_slice() else {
            panic!("the declaration is unambiguous");
        };
        assert_eq!(second.code_actions, first.code_actions);
        assert!(mismatch.code_actions.is_empty());
        assert_eq!(fix.title, "Remove extra arguments from `take`");
        assert_eq!(&page[fix.span.0.as_usize_range()], ", [2, 3], 4");
        assert_eq!(fix.replacement, "");
    }
}
