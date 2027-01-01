use prelude::Postfix;

use super::{FIXTURE, db_with, db_with_fixture, error, fixture_errors, fixture_path};
use crate::iso_literal_validation_errors_in_file;
use crate::test_profile::{CLIENT, file, unmarked};

fn literal_errors(literal: &str) -> Vec<(String, String)> {
    let source = format!("iso(`{literal}`)");
    let db = db_with(&[
        (
            "src/types.ts",
            "iso(`struct Pet { name: String }`) iso(`enum Stay { AtHome }`)",
        ),
        (FIXTURE, source.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn a_type_in_front_of_a_selection_set_is_defined() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Loading* { name }"),
        [error("Loading", "Entity `Loading` is not defined.")]
    );
}

#[test]
fn an_enum_of_the_project_cannot_stand_in_front_of_a_selection_set() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Stay* { name }"),
        [error(
            "Stay",
            "`Stay` cannot stand in front of a selection set. Only `Async`, `Result`, `Option` and `Cell` can."
        )]
    );
}

#[test]
fn a_type_in_front_of_a_selection_set_introduces_exactly_one_name() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Async(*await, *now) { name }"),
        [error(
            "Async",
            "The parentheses after a type in front of a selection set hold exactly one name, as in `(*await)`."
        )]
    );
}

#[test]
fn a_type_in_front_of_a_selection_set_cannot_introduce_an_underscore() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Async(*_) { name }"),
        [error(
            "*_",
            "No type can introduce the name `_`. `*_` before a field marks a layer that stays."
        )]
    );
}

#[test]
fn a_name_that_is_introduced_a_second_time_is_an_error_at_the_second_one() {
    for literal in [
        "field Pet.PetCard => Async(*x) Result(^*x^) { name }",
        "field Pet.PetCard => Async(*x) { later: Result(^*x^) { name } }",
        "field Pet.PetCard => Async(*x) { load: fn() => Result(^*x^) { name } }",
        "field Pet.PetCard => { a: Async(*x) { name }, b: Result(*x) { name } }",
    ] {
        let literals = file(&["struct Pet { name: String }", literal]);
        let (source, expected) = unmarked(literals.as_str());
        let db = db_with_fixture(source.as_str());
        let errors = iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path())
            .iter()
            .flatten()
            .map(|error| (error.location, error.message.to_string()))
            .collect::<Vec<_>>();
        let message = "`Async` already introduces the name `*x`.";
        let expected = expected
            .into_iter()
            .map(|location| (location, message.to_owned()))
            .collect::<Vec<_>>();
        assert_eq!(errors, expected, "{literal}");
    }
}

#[test]
fn the_four_built_in_types_can_stand_in_front_of_a_selection_set() {
    assert_eq!(
        literal_errors(
            "field Pet.PetCard => Cell* Async(*await) Result* Option(*nonNull) { name }"
        ),
        []
    );
}
