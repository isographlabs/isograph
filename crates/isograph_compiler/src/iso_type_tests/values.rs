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
            [(_, ValidationError::InvalidSelectable(_)), (value, ValidationError::LiteralMismatch(_))]
                if value == "true"
        ),
        "{errors:?}"
    );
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
fn a_broken_record_member_type_leaves_the_key_list_and_other_types_known() {
    let errors = selection_errors(
        "iso(`struct Range { start: Number, end: Missing }`) iso(`field String.use(value: Range)`)",
        "use(Range { start: true, extra: 1 })",
    );
    assert!(
        matches!(
            errors.as_slice(),
            [
                (_, ValidationError::InvalidSelectable(_)),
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
