mod declarations;

use common_lang_types::RelativePathToSourceFile;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::test_profile::{CLIENT, TestProfile, db_with};
use crate::{IsographDb, ValidationError, file_contents, iso_literal_validation_errors_in_file};

const FIXTURE: &str = "src/fixture.ts";

fn fixture_path() -> RelativePathToSourceFile {
    FIXTURE.intern().to()
}

fn db_with_fixture(fixture: &str) -> IsographDb<TestProfile> {
    db_with(&[(FIXTURE, fixture)])
}

/// Each validation error of `src/fixture.ts`, with the text at its span.
fn fixture_errors(db: &IsographDb<TestProfile>) -> Vec<(String, ValidationError)> {
    let contents = file_contents(db, CLIENT, fixture_path())
        .as_ref()
        .expect("the test writes the fixture");
    iso_literal_validation_errors_in_file(db, CLIENT, fixture_path())
        .clone()
        .expect("the test writes the fixture")
        .into_iter()
        .map(|error| {
            (
                contents[error.location.0.as_usize_range()].to_owned(),
                error.item,
            )
        })
        .collect()
}
