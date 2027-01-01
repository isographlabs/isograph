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

fn errors_of_selection(type_of_name: &str, selections: &str) -> Vec<(String, String)> {
    let types =
        format!("iso(`struct Pet {{ id: String }}`) iso(`field Pet.name to {type_of_name}`)");
    let literal = format!("iso(`field Pet.PetCard => {selections}`)");
    let db = db_with(&[
        ("src/types.ts", types.as_str()),
        (FIXTURE, literal.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn the_entries_are_not_checked_if_text_in_the_parentheses_of_a_type_did_not_parse() {
    assert_eq!(
        errors_of_selection("Async<String>", "Async(*await *now) { *now name }"),
        []
    );
}

#[test]
fn a_name_at_a_cell_without_a_layer_of_its_type_inside_is_at_a_layer_of_another_type() {
    assert_eq!(
        errors_of_selection("Async<Cell<String>>", "Async(*await) { *await *_ name }"),
        [error(
            "*await",
            "`*await` is introduced by `Async`, and the layer at its position is `Cell`."
        )]
    );
}

#[test]
fn a_name_that_is_not_in_scope_is_the_only_error_at_its_selection() {
    assert_eq!(
        errors_of_selection("Async<String>", "{ *catch *_ *_ name }"),
        [error("*catch", "The name `*catch` is not in scope.")]
    );
}

#[test]
fn a_cell_inside_the_enum_of_a_field_around_the_selection_is_not_around_it() {
    for selections in [
        "Async* { access { describe } }",
        "Async* { match access { Denied => { text }, Granted => {} } }",
        "Async* { access { when Denied { text } } }",
    ] {
        let literal = format!("iso(`field Pet.PetCard => {selections}`)");
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`struct Pet { id: String }`) iso(`struct Reason { code: String }`) \
                 iso(`enum Access<T> { Denied(Reason), Granted(T) }`) \
                 iso(`field<T> Access<T>.describe to Async<String>`) \
                 iso(`field Pet.access to Access<Cell<Pet>>`) \
                 iso(`field Reason.text to Async<String>`)",
            ),
            (FIXTURE, literal.as_str()),
        ]);
        assert_eq!(fixture_errors(db.reference()), [], "{selections}");
    }
}
