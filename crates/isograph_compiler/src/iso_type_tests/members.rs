use super::{db_with_fixture, error, fixture_errors};
use crate::test_profile::{CLIENT, db_with, file, source_path};
use crate::{LiteralId, iso_literal_validation_errors};
use prelude::Postfix;

const SCHEMA: [&str; 7] = [
    "entity Portrait",
    "struct President { name: String, portrait: Portrait }",
    "struct Term { number: Number, president: President, next: Option<Term> }",
    "struct Edge<T> { node: T }",
    "struct Connection<T> { edges: Array<Edge<T>>, rows: Array<Array<T>> }",
    "struct Name(String)",
    "field Root.terms to Connection<Term>",
];

fn errors_with(literals: &[&str]) -> Vec<(String, String)> {
    let contents = file([SCHEMA.as_slice(), literals].concat().as_slice());
    fixture_errors(db_with_fixture(contents.as_str()).reference())
}

#[test]
fn a_member_is_selected_wherever_a_field_with_the_same_target_is() {
    for literal in [
        "field Term.Card { number, president, label: number }",
        "field Term.Card { president { name, portrait } }",
        "field Term.Card { details: { president { name } } }",
        "field Term.Card { fn() => president { name } }",
        "field Term.Card { next { when Some { number }, when None {} } }",
        "field Term.Card { match next { Some => { number }, None => {} } }",
        "field Option<Term>.Card { when Some { president { name } } }",
        "field<T> Edge<T>.Card { node }",
        "field Edge<Term>.Card { node { number } }",
        "fn() => terms { edges { node { president { name } } } }",
    ] {
        assert_eq!(errors_with(&[literal]), [], "{literal}");
    }
}

#[test]
fn one_level_of_a_list_member_is_unwrapped() {
    let first = "field<T> Array<T>.first to T";
    assert_eq!(
        errors_with(&[first, "fn() => terms { rows { first { number } } }"]),
        []
    );
    assert_eq!(
        errors_with(&["fn() => terms { rows { number } }"]),
        [error(
            "number",
            "Field `Array<Term>.number` is not defined."
        )]
    );
}

/// The type of `node` is `T`, and the selection set reads the value of `node`
/// also when `T` stands for a list.
#[test]
fn a_member_whose_type_is_a_parameter_is_not_unwrapped() {
    assert_eq!(
        errors_with(&["field Edge<Array<Term>>.Card { node { number } }"]),
        [error(
            "number",
            "Field `Array<Term>.number` is not defined."
        )]
    );
}

#[test]
fn a_selection_that_a_field_could_not_have_is_the_same_error_on_a_member() {
    for (literal, expected) in [
        (
            "field Term.Card { number(1) }",
            error(
                "1",
                "Too many arguments for `Term.number`. Expected 0, got 1.",
            ),
        ),
        (
            "field Term.Card { number<String> }",
            error(
                "number",
                "Wrong number of type arguments: `number` takes 0, and this selection passes 1.",
            ),
        ),
        (
            "field Term.Card { president { age } }",
            error("age", "Field `President.age` is not defined."),
        ),
        (
            "field Term.Card { president { when Some {} } }",
            error(
                "Some",
                "`president` has type `President`, and `President` is a struct, so it has no variant `Some`.",
            ),
        ),
        (
            "field Name.Card { value }",
            error("value", "Field `Name.value` is not defined."),
        ),
    ] {
        assert_eq!(errors_with(&[literal]), [expected], "{literal}");
    }
}

#[test]
fn a_member_that_did_not_parse_can_have_any_name() {
    let db = db_with_fixture(
        file(&[
            "struct Broken { a: Number, 5 }",
            "field Broken.Card { a, b }",
        ])
        .as_str(),
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn a_member_whose_type_has_an_error_is_still_defined() {
    let db = db_with_fixture(
        file(&[
            "struct Broken { a: Missing }",
            "field Broken.Card { a { b } }",
        ])
        .as_str(),
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("Missing", "Entity `Missing` is not defined.")]
    );
}

fn defined_twice(field: &str, name: &str, entity: &str) -> (String, String) {
    (
        name.to_owned(),
        format!(
            "Field `{field}` is defined more than once: `{name}` is also a member of the struct `{entity}`."
        ),
    )
}

#[test]
fn a_field_with_the_name_of_a_member_of_the_same_record_is_an_error() {
    for (field, expected) in [
        (
            "field Term.number to Number",
            [defined_twice("Term.number", "number", "Term")].as_slice(),
        ),
        (
            "field Edge<Term>.node",
            &[defined_twice("Edge<Term>.node", "node", "Edge")],
        ),
        (
            "field<T> T.portrait",
            &[defined_twice("T0.portrait", "portrait", "President")],
        ),
        ("field President.number", &[]),
        ("field Name.name", &[]),
    ] {
        assert_eq!(errors_with(&[field]), expected, "{field}");
    }
}

#[test]
fn a_selection_reads_the_member_when_a_field_has_the_same_name() {
    let twice = defined_twice("Term.number", "number", "Term");
    assert_eq!(
        errors_with(&[
            "field Term.number(size: Number)",
            "field Term.Card { number(1) }",
        ]),
        [
            twice.clone(),
            error(
                "1",
                "Too many arguments for `Term.number`. Expected 0, got 1."
            )
        ]
    );
    assert_eq!(errors_with(&["field Term.number { number }"]), [twice]);
}

#[test]
fn the_error_for_a_field_with_the_name_of_a_member_leads_to_the_member() {
    let model = "iso(`struct Term { number: Number }`)";
    let db = db_with(&[
        ("src/model.ts", model),
        ("src/view.ts", "iso(`field Term.number`)"),
    ]);
    let at = |path: &str| LiteralId {
        client: CLIENT,
        path: source_path(path),
        index: 0,
    };
    let [error] = iso_literal_validation_errors(db.reference(), at("src/view.ts")).as_slice()
    else {
        panic!("the field has the name of a member");
    };
    let [related] = error.related_information.as_slice() else {
        panic!("one struct has the member");
    };
    assert_eq!(related.literal, at("src/model.ts"));
    assert_eq!(
        &model["iso(`".len()..][related.span.0.as_usize_range()],
        "number"
    );
}

#[test]
fn a_field_can_select_itself_through_a_member() {
    assert_eq!(
        errors_with(&[
            "field Edge<Term>.Card { node { edge { Card } } }",
            "field Term.edge to Edge<Term>"
        ]),
        []
    );
    assert_eq!(
        errors_with(&[
            "struct Node { next: Node }",
            "field Node.Card { next { Card }, Card }"
        ]),
        [error(
            "Card",
            "`Node.Card` selects itself on the same record: `Node.Card` selects `Node.Card`."
        )]
    );
}
