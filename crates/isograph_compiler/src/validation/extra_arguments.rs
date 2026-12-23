use intern::string_key::Intern;
use isograph_parser::{ParseError, Selection, parse_error_in};
use prelude::Postfix;
use span::{Span, WithSpan};

use super::{removal, unique_declaration};
use crate::{ClientId, CompilationProfile, IsographDb, QuickFix, SelectableKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Too many arguments for `{field}`. Expected {declared}, got {passed}.")]
pub struct TooManyFieldArguments {
    pub field: SelectableKey,
    pub declared: usize,
    pub passed: usize,
}

impl TooManyFieldArguments {
    pub(super) fn removal<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        selection: &Selection,
        errors: &[WithSpan<ParseError>],
    ) -> Option<QuickFix> {
        let list = selection.arguments.as_ref()?;
        if parse_error_in(list.location, errors).is_some() {
            return None;
        }
        let (declaration, source) = unique_declaration(db, client, self.field)?;
        if let Some(parameters) = source.item.variable_definitions.as_ref()
            && parse_error_in(parameters.location, source.parsed.errors.as_slice()).is_some()
        {
            return None;
        }
        let arguments = list.item.0.as_slice();
        let span = match arguments.get(..self.declared)?.last() {
            Some(kept) => Span::new(kept.location.end, arguments.last()?.location.end),
            None => list.location,
        };
        removal(
            declaration,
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

    use crate::test_profile::{CLIENT, db_with};
    use crate::{LiteralId, iso_literal_validation_errors};

    #[test]
    fn each_surplus_diagnostic_carries_the_same_edit_for_all_extra_arguments() {
        let page = "iso(`field String.page { take(true, [2, 3], 4) }`)";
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
