use super::{FIXTURE, db_with, fixture_errors};
use crate::ValidationError;
use prelude::Postfix;

fn selection_errors(declarations: &str, selection: &str) -> Vec<(String, ValidationError)> {
    let source = format!("iso(`field String.page {{ {selection} }}`)");
    let db = db_with(&[("src/fields.ts", declarations), (FIXTURE, source.as_str())]);
    fixture_errors(db.reference())
}

fn assert_mismatch_in_invalid_field(declarations: &str, selection: &str) {
    let errors = selection_errors(declarations, selection);
    assert!(
        matches!(
            errors.as_slice(),
            [(value, ValidationError::LiteralMismatch(_))] if value == "true"
        ),
        "{errors:?}"
    );
}

#[test]
fn only_the_overflowing_number_argument_gets_a_diagnostic() {
    let errors = selection_errors(
        "iso(`field String.use(a: Number, b: Number)`)",
        "use(1e308, 1e309)",
    );
    assert!(matches!(
        errors.as_slice(),
        [(literal, ValidationError::NotFinite(_))] if literal == "1e309"
    ));
}

#[test]
fn a_variant_payload_checks_each_element_of_the_expected_array() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Array<Number>>)`)",
        "use(Option.Some([1, false]))",
    );
    assert!(matches!(
        errors.as_slice(),
        [(item, ValidationError::LiteralMismatch(_))] if item == "false"
    ));
}

#[test]
fn a_payload_free_variant_still_needs_the_expected_type_arguments() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Number>)`)",
        "use(Option<String>.None)",
    );
    assert!(matches!(
        errors.as_slice(),
        [(_, ValidationError::WrittenTypeMismatch(_))]
    ));
}

#[test]
fn a_broken_parameter_does_not_hide_a_mismatch_in_the_next_argument() {
    assert_mismatch_in_invalid_field(
        "iso(`field String.use(a: Missing, b: Number)`)",
        "use(0, true)",
    );
}

#[test]
fn a_variant_whose_payload_did_not_parse_accepts_a_value_with_a_payload() {
    let errors = selection_errors(
        "iso(`enum TermEnd { Died of(Number) }`) iso(`field String.use(value: TermEnd)`)",
        "use(TermEnd.Died(1))",
    );
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_broken_parameter_does_not_hide_the_known_parents_of_a_field() {
    let errors = selection_errors(
        "iso(`field Number.use(a: Missing)`) iso(`field Boolean.use`)",
        "use",
    );
    assert!(matches!(errors.as_slice(),
        [(name, ValidationError::ParentMismatch(problem))]
            if name == "use" && problem.parents.iter().map(ToString::to_string).eq(["Number", "Boolean"])));
}

#[test]
fn a_broken_record_member_type_leaves_the_key_list_and_other_types_known() {
    let errors = selection_errors(
        "iso(`struct Range { start: Number, end: Missing }`) iso(`field String.use(value: Range)`)",
        "use(Range { start: true, extra: 1 })",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (value, ValidationError::LiteralMismatch(_)),
                (key, ValidationError::UnknownKey(_)),
                (_, ValidationError::MissingKey(missing))
            ] if value == "true" && key == "extra" && missing.dereference() == "end"
        ),
        "{errors:?}"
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
    assert!(
        matches!(
            errors.as_slice(),
            [
                (extra, ValidationError::ConstructorShape(_)),
                (first, ValidationError::LiteralMismatch(_)),
            ] if extra == "1" && first == "true"
        ),
        "{errors:?}"
    );
}

#[test]
fn an_extra_variant_argument_still_checks_nested_names_and_numbers() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Number>)`)",
        "use(Option.Some(1, [Unknown(missing), Option.Nope, 1e309]))",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (_, ValidationError::ConstructorShape(_)),
                (entity, ValidationError::UnknownEntity(_)),
                (variable, ValidationError::UndeclaredVariable(_)),
                (variant, ValidationError::UnknownVariant(_)),
                (number, ValidationError::NotFinite(_)),
            ] if entity == "Unknown" && variable == "missing" && variant == "Nope" && number == "1e309"
        ),
        "{errors:?}"
    );
}

#[test]
fn an_extra_record_argument_still_checks_its_keys() {
    let errors = selection_errors(
        "iso(`struct R { x: Number }`) iso(`field String.use(value: Option<R>)`)",
        "use(Option.Some(R { x: 1 }, R { x: 2, x: 3 }))",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (_, ValidationError::ConstructorShape(_)),
                (key, ValidationError::DuplicateObjectKey(_)),
            ] if key == "x"
        ),
        "{errors:?}"
    );
}

#[test]
fn an_extra_variant_argument_still_checks_whether_the_variant_needs_a_payload() {
    let errors = selection_errors(
        "iso(`field String.use(value: Option<Option<Number>>)`)",
        "use(Option.Some(Option.None, Option.Some))",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (_, ValidationError::ConstructorShape(_)),
                (variant, ValidationError::ConstructorShape(iso_value_check::ConstructorShapeMismatch::Wrapper(_))),
            ] if variant == "Option.Some"
        ),
        "{errors:?}"
    );
}

#[test]
fn an_extra_generic_record_checks_members_with_independent_types() {
    let errors = selection_errors(
        "iso(`struct R<T> { x: Number, y: T }`) iso(`field String.use(value: Option<R<String>>)`)",
        "use(Option.Some(R { x: 1, y: \"a\" }, R { x: true, y: 1 }))",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (_, ValidationError::ConstructorShape(_)),
                (x, ValidationError::LiteralMismatch(_)),
            ] if x == "true"
        ),
        "{errors:?}"
    );
}

#[test]
fn a_value_whose_declared_type_is_broken_still_reports_an_undeclared_variable() {
    for (declaration, value) in [
        ("struct Broken(Missing)", "Broken(missing)"),
        ("enum Broken { Bad(Missing) }", "Broken.Bad(missing)"),
        ("struct Broken { a: Missing }", "Broken { a: missing }"),
        ("struct Broken", "Broken(missing)"),
        ("enum Broken { Bad of(Number) }", "Broken.Bad(missing)"),
    ] {
        let errors = selection_errors(
            &format!("iso(`{declaration}`) iso(`field String.use(value: Broken)`)"),
            &format!("use({value})"),
        );
        assert!(
            matches!(errors.as_slice(), [(name, ValidationError::UndeclaredVariable(_))]
                if name == "missing"),
            "{errors:?}"
        );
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
        assert_eq!(mistakes, [value, "missing"], "{declaration}");
    }
}

#[test]
fn a_duplicate_record_key_still_checks_the_value_at_the_second_occurrence() {
    let errors = selection_errors(
        "iso(`struct R { x: Number }`) iso(`field String.use(value: R)`)",
        "use(R { x: 1, x: false })",
    );
    assert!(matches!(errors.as_slice(), [
        (key, ValidationError::DuplicateObjectKey(_)),
        (value, ValidationError::LiteralMismatch(_)),
    ] if key == "x" && value == "false"));
}
