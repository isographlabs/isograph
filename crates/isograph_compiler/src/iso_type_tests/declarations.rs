use common_lang_types::EntityName;
use intern::string_key::Intern;
use iso_types::TypeArgumentCountError;
use prelude::Postfix;

use super::{db_with_fixture, fixture_errors};
use crate::test_profile::CLIENT;
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};

fn name(text: &str) -> EntityName {
    text.intern().to()
}

fn unknown(text: &str) -> ValidationError {
    ValidationError::UnknownEntity(UnknownEntityError(name(text)))
}

fn invalid(text: &str) -> ValidationError {
    ValidationError::InvalidDeclaration(name(text))
}

#[test]
fn wrappers_of_primitives_a_declared_entity_and_an_empty_enum_compile() {
    let db = db_with_fixture(
        "iso(`struct Cursor(String)`) iso(`struct Score(Number)`) \
         iso(`struct Flag(Boolean)`) iso(`struct UserId(Clock)`) iso(`entity Clock`) \
         iso(`struct Empty(Never)`)",
    );
    assert_eq!(fixture_errors(db.reference()), vec![]);
}

#[test]
fn a_bare_generic_type_has_the_wrong_argument_count() {
    let db = db_with_fixture("iso(`struct A(Array)`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        (
            "Array".to_owned(),
            ValidationError::TypeArgumentCount(TypeArgumentCountError {
                entity: name("Array"),
                declared: 1,
                passed: 0
            })
        )
            .wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "Wrong number of type arguments: `Array` takes 1, and this type passes 0."
    );
}

#[test]
fn a_wrapper_with_no_types_reports_the_empty_parentheses() {
    let db = db_with_fixture("iso(`struct Cursor()`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        ("()".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "A payload in parentheses holds exactly one type, as in `(String)`."
    );
}

#[test]
fn a_wrapper_with_two_types_reports_the_second_type() {
    let db = db_with_fixture("iso(`struct Pair(Number, String)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("String".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
    );
}

#[test]
fn a_wrapper_checks_each_type_even_when_the_count_is_wrong() {
    let db = db_with_fixture("iso(`struct Pair(Number, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("Missing".to_owned(), ValidationError::WrappedTypeCount),
            ("Missing".to_owned(), unknown("Missing")),
        ]
    );
}

#[test]
fn an_unparsed_slot_suppresses_the_count_but_other_types_still_resolve() {
    let db = db_with_fixture("iso(`struct Pair(5, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_malformed_payload_defines_an_invalid_entity_without_a_count_error() {
    for source in [
        "iso(`struct Cursor(5)`)",
        "iso(`struct Cursor(String String)`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(fixture_errors(db.reference()), vec![]);
        assert_eq!(
            entity_validity(db.reference(), CLIENT, name("Cursor")),
            NameProblem::InvalidDeclaration(name("Cursor"))
                .wrap_err()
                .reference()
        );
    }
}

#[test]
fn an_error_invalidates_only_the_wrappers_that_reach_it() {
    let db = db_with_fixture(
        "iso(`struct A(Int)`) iso(`struct B(A)`) iso(`struct C(B)`) iso(`struct D(Number)`)",
    );
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        vec![
            ("Int".to_owned(), unknown("Int")),
            ("A".to_owned(), invalid("A")),
            ("B".to_owned(), invalid("B")),
        ]
    );
    assert_eq!(
        errors[1].1.to_string(),
        "The declaration of `A` has an error."
    );
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("C")),
        NameProblem::InvalidDeclaration(name("C"))
            .wrap_err()
            .reference()
    );
    assert!(entity_validity(db.reference(), CLIENT, name("D")).is_ok());
}

#[test]
fn recursive_wrappers_are_valid() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A)`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_validity(db.reference(), CLIENT, name("A")).is_ok());
}

#[test]
fn an_error_in_a_cycle_is_not_reported_back_to_its_source() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A, Number)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("B".to_owned(), invalid("B")),
            ("Number".to_owned(), ValidationError::WrappedTypeCount),
        ]
    );
}

#[test]
fn a_field_cannot_yet_use_an_enum_or_a_generic_entity() {
    let db = db_with_fixture("iso(`field String.empty to Never`) iso(`field Array.size`)");
    let error = ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::StructOrEnumReference);
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("Never".to_owned(), error.clone()),
            ("Array".to_owned(), error)
        ]
    );
}
