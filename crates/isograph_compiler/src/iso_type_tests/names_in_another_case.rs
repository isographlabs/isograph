use common_lang_types::{DeclarationId, LiteralId};
use prelude::Postfix;

use super::{db_with_fixture, error, fixture_errors, fixture_path};
use crate::iso_literal_validation_errors_in_file;
use crate::test_profile::{CLIENT, db_with, source_path};

#[test]
fn a_field_whose_name_differs_only_in_case_from_an_earlier_one_is_an_error() {
    assert_eq!(
        fixture_errors(
            db_with_fixture("iso(`field Root.name`) iso(`field Root.Name`)").reference()
        ),
        [error(
            "Name",
            "The names of the fields `Root.Name` and `Root.name` differ only in case."
        )]
    );
}

#[test]
fn type_arguments_of_the_parent_do_not_allow_names_that_differ_only_in_case() {
    let db = db_with_fixture("iso(`field Array<Number>.sum`) iso(`field Array<String>.Sum`)");
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "Sum",
            "The names of the fields `Array<String>.Sum` and `Array<Number>.sum` differ only in case."
        )]
    );
}

#[test]
fn a_member_whose_name_differs_only_in_case_from_an_earlier_name_is_an_error() {
    for text in [
        "iso(`struct Pet { name: String, Name: String }`)",
        "iso(`struct Pet { name: String }`) iso(`field Pet.Name`)",
        "iso(`field Pet.name`) iso(`struct Pet { Name: String }`)",
    ] {
        assert_eq!(
            fixture_errors(db_with_fixture(text).reference()),
            [error(
                "Name",
                "The names of the fields `Pet.Name` and `Pet.name` differ only in case."
            )],
            "{text}"
        );
    }
}

#[test]
fn an_entity_whose_name_differs_only_in_case_from_an_earlier_one_is_an_error() {
    assert_eq!(
        fixture_errors(db_with_fixture("iso(`entity Pet`) iso(`entity PET`)").reference()),
        [error(
            "PET",
            "The names of the entities `PET` and `Pet` differ only in case."
        )]
    );
}

#[test]
fn an_entity_whose_name_differs_only_in_case_from_a_built_in_one_is_an_error() {
    assert_eq!(
        fixture_errors(db_with_fixture("iso(`entity STRING`)").reference()),
        [error(
            "STRING",
            "The names of the entities `STRING` and `String` differ only in case."
        )]
    );
}

#[test]
fn the_error_is_in_the_file_with_the_later_path_and_points_to_the_earlier_one() {
    let db = db_with(&[
        ("src/b.ts", "iso(`field Root.name`)"),
        ("src/a.ts", "iso(`field Root.Name`)"),
    ]);
    let earlier = |path| {
        iso_literal_validation_errors_in_file(db.reference(), CLIENT, source_path(path))
            .iter()
            .flatten()
            .map(|error| {
                error
                    .related_information
                    .iter()
                    .map(|related| related.literal)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(earlier("src/a.ts"), Vec::<Vec<DeclarationId>>::new());
    assert_eq!(
        earlier("src/b.ts"),
        DeclarationId::Literal(LiteralId {
            client: CLIENT,
            path: source_path("src/a.ts"),
            index: 0,
        })
        .wrap_vec()
        .wrap_vec()
    );
}

#[test]
fn a_definition_of_an_equal_name_is_only_a_duplicate() {
    for (first, second, message) in [
        (
            "field Root.name",
            "field Root.Name",
            "Field `Root.name` is defined more than once.",
        ),
        (
            "entity Pet",
            "entity PET",
            "Entity `Pet` is defined more than once.",
        ),
    ] {
        let text = format!("iso(`{first}`) iso(`{second}`) iso(`{first}`)");
        let third = text.rfind(first).expect("the text ends with the literal");
        let db = db_with_fixture(text.as_str());
        let errors = iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path())
            .iter()
            .flatten()
            .filter(|error| error.location.0.as_usize_range().start > third)
            .map(|error| error.message.to_string())
            .collect::<Vec<_>>();
        assert_eq!(errors, [message], "{first}");
    }
}

#[test]
fn the_names_of_fields_on_two_entities_can_differ_only_in_case() {
    assert_eq!(
        fixture_errors(
            db_with_fixture("iso(`field Root.name`) iso(`field String.Name`)").reference()
        ),
        []
    );
}
