use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, VariableName};
use indexmap::set::Slice;
use intern::Lookup;
use iso_types::{Parameter, root_type};
use isograph_parser::parse_iso_literal;
use pico_macros::memo;
use prelude::Postfix;

use crate::check_value::{Scope, SelectionOwner};
use crate::field_declaration::{
    ReaderSelection, UncheckedArgumentsError, loadable_variables, reader_selection,
};
use crate::validation::UnparsedSelectionError;
use crate::{ClientId, CompilationProfile, IsographDb};

/// A selected field with declared parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnonymousField {
    /// The position of a parameter is the index of its plan variable.
    pub parameters: Vec<Parameter>,
    pub selection: ReaderSelection<VariableName>,
}

/// The anonymous field of a top-level literal. `Err` when a parameter or the
/// selection has an error.
#[memo]
pub fn anonymous_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<AnonymousField> {
    #[cfg(test)]
    tests::count_run(text);
    let owner = SelectionOwner::Loadable;
    let unparsed = || Diagnostic::new(UnparsedSelectionError(owner).to_string(), None);
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(owner).to_string(), None);
    let parsed = parse_iso_literal(text.lookup());
    let declaration = parsed.loadable().ok_or_else(unparsed)?;
    let selection = declaration.selection.as_ref().map_err(|()| unparsed())?;
    let scope = Scope {
        owner,
        type_parameters: Slice::new(),
        variables: [].as_slice().wrap_some(),
        parse_errors: parsed.errors.as_slice(),
    };
    let variables = loadable_variables(db, client, scope, declaration)?;
    let parameters = variables
        .iter()
        .map(|definition| {
            Parameter {
                name: definition.name,
                type_: definition.type_.clone().map_err(|_| unchecked())?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let scope = Scope {
        variables: variables.as_slice().wrap_some(),
        ..scope
    };
    AnonymousField {
        parameters,
        selection: reader_selection(
            db,
            client,
            scope,
            root_type().reference(),
            selection.item.reference(),
        )?,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::LoadableText;
    use intern::Lookup;
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::anonymous_field;
    use crate::schema::loadable_text;
    use crate::test_profile::{CLIENT, db_with};

    /// No other test has a literal with this text.
    const COUNTED: &str = "loadable counted";
    static RUNS: AtomicUsize = AtomicUsize::new(0);

    pub(super) fn count_run(text: LoadableText) {
        if text.lookup() == COUNTED {
            RUNS.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn a_change_that_the_literal_does_not_read_runs_nothing_again() {
        let mut db = db_with(&[
            ("src/page.ts", "iso(`field Root.counted`)"),
            ("src/loadable.ts", "iso(`loadable counted`)"),
            (
                "src/other.ts",
                "iso(`field Root.other`) iso(`loadable other`)",
            ),
        ]);
        let text = loadable_text(COUNTED);
        assert!(anonymous_field(db.reference(), CLIENT, text).is_ok());
        for (change, path, source) in [
            (
                "a description of another field",
                "src/other.ts",
                "iso(`field Root.other \"\"\"Text\"\"\"`) iso(`loadable other`)",
            ),
            (
                "a line above another loadable",
                "src/other.ts",
                "\niso(`field Root.other`) iso(`loadable other`)",
            ),
            (
                "a line above the literal",
                "src/loadable.ts",
                "\niso(`loadable counted`)",
            ),
        ] {
            db.insert_disk_file(path.intern().to(), source.to_owned());
            assert!(anonymous_field(db.reference(), CLIENT, text).is_ok());
            assert_eq!(RUNS.load(Ordering::SeqCst), 1, "{change}");
        }
    }
}
