use super::{FIXTURE, db_with, db_with_fixture, error, fixture_errors};
use prelude::Postfix;

fn selection_errors(declarations: &str, selection: &str) -> Vec<(String, String)> {
    let source = format!("iso(`field String.page => {{ {selection} }}`)");
    let db = db_with(&[("src/fields.ts", declarations), (FIXTURE, source.as_str())]);
    fixture_errors(db.reference())
}

fn assert_mismatch_in_invalid_field(declarations: &str, selection: &str) {
    assert_eq!(
        selection_errors(declarations, selection),
        [error(
            "true",
            "A value of type `Boolean` does not fit `Number`."
        )]
    );
}

#[test]
fn a_type_parameter_constructs_no_value() {
    for value in ["T(1)", "T.Foo", "T<Number>(1)"] {
        let db = db_with_fixture(
            format!(
                "iso(`field<T> T.use(a: Number)`) iso(`field<T> T.page => {{ use({value}) }}`)"
            )
            .as_str(),
        );
        assert_eq!(
            fixture_errors(db.reference()),
            [error(
                "T",
                "`T` is a type parameter, so it has no constructor."
            )],
            "{value}"
        );
    }
}

fn errors_of_a_fallback_of_an_opaque_type(fallback: &str) -> Vec<(String, String)> {
    selection_errors(
        "iso(`entity Edge<T>`) iso(`field<T> Edge<T>.withFallback(fallback: Option<T>)`) \
         iso(`field String.edge to Edge<_>`)",
        format!("edge {{ withFallback({fallback}) }}").as_str(),
    )
}

#[test]
fn no_value_fits_an_opaque_type() {
    assert_eq!(
        errors_of_a_fallback_of_an_opaque_type("Option.Some(1)"),
        [error(
            "1",
            "The expected type is `_`. No value can be passed to a `_`."
        )]
    );
}

#[test]
fn a_variant_without_a_payload_fits_an_option_of_an_opaque_type() {
    assert_eq!(errors_of_a_fallback_of_an_opaque_type("Option.None"), []);
}

#[test]
fn an_undeclared_variable_at_an_opaque_type_has_one_error() {
    assert_eq!(
        errors_of_a_fallback_of_an_opaque_type("Option.Some(x)"),
        [error("x", "Undeclared variable `x` in `String.page`.")]
    );
}

#[test]
fn a_variant_payload_checks_each_element_of_the_expected_array() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Array<Number>>)`)",
        "use(Option.Some([1, false]))",
    );
    assert_eq!(
        errors,
        [error(
            "false",
            "A value of type `Boolean` does not fit `Number`."
        )]
    );
}

#[test]
fn a_variant_that_declares_the_payload_unit_takes_one_value() {
    let db = db_with_fixture(
        "iso(`enum Mode { On(Unit), Off }`) iso(`field Mode.itself(mode: Mode)`) \
         iso(`field Mode.page(unit: Unit) => { \
            a: itself(Mode.On(unit)), b: itself(Mode.Off), c: itself(Mode.On) \
         }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "Mode.On",
            "`Mode.On` takes one value, so it is written `Mode.On(<value>)`."
        )]
    );
}

#[test]
fn a_payload_free_variant_still_needs_the_expected_type_arguments() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Number>)`)",
        "use(Option<String>.None)",
    );
    assert_eq!(
        errors,
        [error(
            "Option<String>.None",
            "A value of type `Option<String>` does not fit `Option<Number>`."
        )]
    );
}

#[test]
fn a_broken_parameter_does_not_hide_a_mismatch_in_the_next_argument() {
    assert_mismatch_in_invalid_field(
        "iso(`field String.use(a: Missing, b: Number)`)",
        "use(0, true)",
    );
}

#[test]
fn a_broken_field_of_another_type_does_not_hide_the_error() {
    let errors = selection_errors("iso(`field Number.use(a: Missing)`)", "use");
    assert_eq!(errors, [error("use", "Field `String.use` is not defined.")]);
}

#[test]
fn a_broken_record_member_type_leaves_the_key_list_and_other_types_known() {
    let errors = selection_errors(
        "iso(`struct Range { start: Number, end: Missing }`) iso(`field String.use(value: Range)`)",
        "use(Range { start: true, extra: 1 })",
    );
    assert_eq!(
        errors,
        [
            error("true", "A value of type `Boolean` does not fit `Number`."),
            error(
                "extra",
                "The constructor of this record declares no key `extra`."
            ),
            error(
                "Range { start: true, extra: 1 }",
                "This record does not write the key `end`."
            ),
        ]
    );
}

#[test]
fn a_key_without_a_value_is_written() {
    let errors = selection_errors(
        "iso(`struct Range { start: Number, end: Number }`) iso(`field String.use(value: Range)`)",
        "use(Range { start: })",
    );
    assert_eq!(
        errors,
        [error(
            "Range { start: }",
            "This record does not write the key `end`."
        )]
    );
}

#[test]
fn an_incomplete_record_checks_known_values_without_guessing_missing_or_unknown_keys() {
    assert_mismatch_in_invalid_field(
        "iso(`struct Range { start: Number, bad, end: Number }`) iso(`field String.use(value: Range)`)",
        "use(Range { start: true, extra: 1 })",
    );
}

#[test]
fn a_broken_variant_does_not_hide_a_mismatch_in_another_payload() {
    assert_mismatch_in_invalid_field(
        "iso(`enum Choice { Good(Number), Bad(Missing) }`) iso(`field String.use(value: Choice)`)",
        "use(Choice.Good(true))",
    );
}

#[test]
fn only_the_first_wrapper_argument_has_a_declared_type() {
    let errors = selection_errors(
        "iso(`struct Cursor(String)`) iso(`field String.use(value: Cursor)`)",
        "use(Cursor(true, 1))",
    );
    assert_eq!(
        errors,
        [
            error(
                "1",
                "`Cursor` takes one value, so it is written `Cursor(<value>)`."
            ),
            error("true", "A value of type `Boolean` does not fit `String`."),
        ]
    );
}

#[test]
fn an_extra_variant_argument_still_checks_nested_names_and_numbers() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Number>)`)",
        "use(Option.Some(1, [Unknown(missing), Option.Nope, 1e309]))",
    );
    assert_eq!(
        errors,
        [
            error("missing", "Undeclared variable `missing` in `String.page`."),
            error(
                "[Unknown(missing), Option.Nope, 1e309]",
                "`Option.Some` takes one value, so it is written `Option.Some(<value>)`."
            ),
            error("Unknown", "Entity `Unknown` is not defined."),
            error("Nope", "`Option` declares no variant `Nope`."),
            error("1e309", "This number has no finite value as a `Number`."),
        ]
    );
}

#[test]
fn an_extra_record_argument_still_checks_its_keys() {
    let errors = selection_errors(
        "iso(`struct R { x: Number }`) iso(`field String.use(value: Option<R>)`)",
        "use(Option.Some(R { x: 1 }, R { x: 2, x: 3 }))",
    );
    assert_eq!(
        errors,
        [
            error(
                "R { x: 2, x: 3 }",
                "`Option.Some` takes one value, so it is written `Option.Some(<value>)`."
            ),
            error("x", "This object has more than one entry named `x`."),
        ]
    );
}

#[test]
fn an_extra_variant_argument_still_checks_whether_the_variant_needs_a_payload() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Option<Number>>)`)",
        "use(Option.Some(Option.None, Option.Some))",
    );
    assert_eq!(
        errors,
        [
            error(
                "Option.Some",
                "`Option.Some` takes one value, so it is written `Option.Some(<value>)`."
            ),
            error(
                "Option.Some",
                "`Option.Some` takes one value, so it is written `Option.Some(<value>)`."
            ),
        ]
    );
}

#[test]
fn an_extra_generic_record_checks_members_with_independent_types() {
    let errors = selection_errors(
        "iso(`struct R<T> { x: Number, y: T }`) iso(`field String.use(value: Option<R<String>>)`)",
        "use(Option.Some(R { x: 1, y: \"a\" }, R { x: true, y: 1 }))",
    );
    assert_eq!(
        errors,
        [
            error(
                "R { x: true, y: 1 }",
                "`Option.Some` takes one value, so it is written `Option.Some(<value>)`."
            ),
            error("true", "A value of type `Boolean` does not fit `Number`."),
        ]
    );
}

#[test]
fn a_value_whose_declared_type_is_broken_still_reports_an_undeclared_variable() {
    for (declaration, value) in [
        ("struct Broken(Missing)", "Broken(missing)"),
        ("enum Broken { Bad(Missing) }", "Broken.Bad(missing)"),
        ("struct Broken { a: Missing }", "Broken { a: missing }"),
        ("struct Broken", "Broken(missing)"),
    ] {
        let errors = selection_errors(
            &format!("iso(`{declaration}`) iso(`field String.use(value: Broken)`)"),
            &format!("use({value})"),
        );
        assert_eq!(
            errors,
            [error(
                "missing",
                "Undeclared variable `missing` in `String.page`."
            )]
        );
    }
}

#[test]
fn a_missing_body_does_not_hide_the_errors_that_do_not_need_it() {
    for (declaration, selection, mistake) in [
        (
            "struct User",
            "user { when Guest {} }",
            error(
                "Guest",
                "`user` has type `User`, and `User` is a struct, so it has no variant `Guest`.",
            ),
        ),
        (
            "struct User",
            "use(User {})",
            error("User", "A value of `User` does not fit `Number`."),
        ),
        (
            "enum User",
            "user { name }",
            error("name", "Field `User.name` is not defined."),
        ),
    ] {
        let errors = selection_errors(
            &format!(
                "iso(`{declaration}`) iso(`field String.user to User`) \
                 iso(`field String.use(value: Number)`)"
            ),
            selection,
        );
        assert_eq!(errors, [mistake], "{selection}");
    }
}

#[test]
fn a_value_in_a_constructor_that_does_not_fit_reports_an_undeclared_variable() {
    for (declaration, value) in [
        ("enum E { Off }", "E.Off(missing)"),
        ("struct E(Number)", "E { a: missing }"),
    ] {
        let errors = selection_errors(
            &format!("iso(`{declaration}`) iso(`field String.use(value: E)`)"),
            &format!("use({value})"),
        );
        let mistakes = errors.iter().map(|(text, _)| text).collect::<Vec<_>>();
        assert_eq!(mistakes, ["missing", value], "{declaration}");
    }
}

#[test]
fn a_duplicate_record_key_still_checks_the_value_at_the_second_occurrence() {
    let errors = selection_errors(
        "iso(`struct R { x: Number }`) iso(`field String.use(value: R)`)",
        "use(R { x: 1, x: false })",
    );
    assert_eq!(
        errors,
        [
            error("x", "This object has more than one entry named `x`."),
            error("false", "A value of type `Boolean` does not fit `Number`."),
        ]
    );
}
