use std::collections::BTreeMap;

use common_lang_types::{DiagnosticResult, LoadableText, VariableName};
use indexmap::set::Slice;
use intern::Lookup;
use iso_types::root_type;
use iso_value_check::Variables;
use isograph_parser::parse_iso_literal;
use pico_macros::memo;
use prelude::Postfix;

use crate::check_value::{EnclosingSets, Scope, SelectionOwner};
use crate::field_declaration::{ReaderLoadable, reader_loadable, unparsed_selection};
use crate::validation::ParentType;
use crate::{ClientId, CompilationProfile, IsographDb};

/// The `fn` of a top-level literal. `Err` when a parameter or the
/// selection has an error.
#[memo]
pub fn anonymous_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<ReaderLoadable<VariableName>> {
    #[cfg(test)]
    tests::count_run(text);
    let owner = SelectionOwner::Loadable;
    let parsed = parse_iso_literal(text.lookup());
    let loadable = parsed.loadable().ok_or_else(|| unparsed_selection(owner))?;
    let variables = Variables::Complete(BTreeMap::new());
    let scope = Scope {
        owner,
        type_parameters: Slice::new(),
        variables: variables.reference(),
        enclosing_sets: EnclosingSets::EachIsClosed,
    };
    let root = root_type();
    let parent = ParentType {
        type_: root.reference(),
        type_source: None,
    };
    reader_loadable(db, client, scope, parent, loadable)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::LoadableText;
    use intern::Lookup;
    use prelude::Postfix;

    use super::anonymous_field;
    use crate::schema::loadable_text;
    use crate::test_profile::{CLIENT, db_with, source_path};

    /// No other test has a literal with this text.
    const COUNTED: &str = "fn() => counted";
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
            ("src/loadable.ts", "iso(`fn() => counted`)"),
            (
                "src/other.ts",
                "iso(`field Root.other`) iso(`fn() => other`)",
            ),
        ]);
        let text = loadable_text(COUNTED);
        assert!(anonymous_field(db.reference(), CLIENT, text).is_ok());
        for (change, path, source) in [
            (
                "a description of another field",
                "src/other.ts",
                "iso(`field Root.other \"\"\"Text\"\"\"`) iso(`fn() => other`)",
            ),
            (
                "a line above another loadable",
                "src/other.ts",
                "\niso(`field Root.other`) iso(`fn() => other`)",
            ),
            (
                "a line above the literal",
                "src/loadable.ts",
                "\niso(`fn() => counted`)",
            ),
        ] {
            db.insert_disk_file(source_path(path), source.to_owned());
            assert!(anonymous_field(db.reference(), CLIENT, text).is_ok());
            assert_eq!(RUNS.load(Ordering::SeqCst), 1, "{change}");
        }
    }
}
