mod declarations;
mod fields;
mod matches;
mod members;
mod names_in_another_case;
mod values;
mod variables;

use common_lang_types::RelativePathToSourceFile;
use prelude::Postfix;

use crate::test_profile::{CLIENT, TestProfile, db_with, source_path};
use crate::{
    IsographDb, file_contents, iso_literal_starts_in_file, iso_literal_validation_errors_in_file,
};

const FIXTURE: &str = "src/fixture.ts";

fn fixture_path() -> RelativePathToSourceFile {
    source_path(FIXTURE)
}

fn db_with_fixture(fixture: &str) -> IsographDb<TestProfile> {
    db_with(&[(FIXTURE, fixture)])
}

/// The text at the span of each validation error of `src/fixture.ts`, and the
/// message of the error.
fn fixture_errors(db: &IsographDb<TestProfile>) -> Vec<(String, String)> {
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
                error.message.to_string(),
            )
        })
        .collect()
}

/// Where each related location of the validation errors starts in
/// `src/fixture.ts`.
fn related_starts(db: &IsographDb<TestProfile>) -> Vec<usize> {
    let literals = iso_literal_starts_in_file(db, CLIENT, fixture_path())
        .as_ref()
        .expect("the test writes the fixture");
    iso_literal_validation_errors_in_file(db, CLIENT, fixture_path())
        .iter()
        .flatten()
        .flat_map(|error| error.related_information.iter())
        .map(|related| literals[related.literal.index].0 + related.span.0.start as usize)
        .collect()
}

fn error(span: &str, message: &str) -> (String, String) {
    (span.to_owned(), message.to_owned())
}

#[test]
fn a_variable_whose_type_does_not_fit_the_position_it_fills_is_an_error() {
    let errors = |ty: &str| {
        fixture_errors(db_with_fixture(format!(
            "iso(`field Root.leaf(c: Option<Number>)`) iso(`field Root.Outer(a: {ty}) {{ leaf(a) }}`)"
        ).as_str()).reference())
    };
    assert_eq!(
        errors("Option<String>"),
        [error(
            "a",
            "`Root.leaf` expects `Option<Number>`, but `Root.Outer` declares `a` as `Option<String>`."
        )]
    );
    assert!(errors("Option<Number>").is_empty());
}
