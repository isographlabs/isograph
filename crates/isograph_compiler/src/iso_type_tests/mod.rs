mod declarations;
mod fields;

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

#[test]
fn a_variable_whose_type_does_not_fit_the_position_it_fills_is_an_error() {
    let errors = |ty: &str| {
        fixture_errors(db_with_fixture(format!(
            "iso(`entity Query`) iso(`field Query.leaf(c: Option<Number>)`) iso(`field Query.Outer(a: {ty}) {{ leaf(a) }}`)"
        ).as_str()).reference())
    };
    let mismatch = errors("Option<String>");
    assert_eq!(mismatch.len(), 1);
    assert_eq!(mismatch[0].0, "a");
    assert_eq!(
        mismatch[0].1.to_string(),
        "`Query.Outer` passes the variable `a`, of type `Option<String>`, to `Query.leaf` at a position of type `Option<Number>`."
    );
    assert!(errors("Option<Number>").is_empty());
}

#[test]
fn an_undeclared_variable_in_a_nested_selection_set_is_at_its_use() {
    let db = db_with_fixture(
        "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.friend(id: Number) to User`) iso(`field Query.Page { u: user { f: friend(missing) } }`)",
    );
    let errors = fixture_errors(db.reference());
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].0, "missing");
    assert!(matches!(
        errors[0].1,
        ValidationError::UndeclaredVariable(_)
    ));
}
