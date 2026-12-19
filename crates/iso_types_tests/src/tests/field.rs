use iso_types::{
    ArgumentCountMismatch, EntityName, FieldError, FieldOverlap, FieldProblem, FieldTypeError,
    FieldTypePosition, TypeError, TypeProblem,
};
use prelude::Postfix;

use super::*;

/// `Ok` when every field of `fields` is valid against the declarations of
/// the examples.
fn validates(fields: Vec<FieldDeclaration>) -> Result<(), NonEmpty<FieldError>> {
    compiled(DECLARATIONS)
        .validate_fields(fields.as_slice())
        .map(drop)
}

fn field_errors(errors: Vec<(usize, FieldProblem)>) -> Result<(), NonEmpty<FieldError>> {
    NonEmpty::from_vec(
        errors
            .into_iter()
            .map(|(field, problem)| FieldError { field, problem })
            .collect(),
    )
    .expect("each test that expects errors lists at least one")
    .wrap_err()
}

fn type_error(position: FieldTypePosition, path: Vec<usize>, problem: TypeProblem) -> FieldProblem {
    FieldProblem::Type(
        FieldTypeError {
            position,
            error: TypeError { path, problem },
        }
        .boxed(),
    )
}

fn unknown_name(name: &str) -> TypeProblem {
    TypeProblem::UnknownName(EntityName(name.to_string()))
}

fn argument_count(name: &str, expected: usize, written: usize) -> TypeProblem {
    TypeProblem::ArgumentCount(ArgumentCountMismatch {
        name: EntityName(name.to_string()),
        expected,
        written,
    })
}

fn parameter(name: &str) -> FieldTypePosition {
    FieldTypePosition::Parameter(VariableName(name.to_string()))
}

fn type_parameter(name: &str) -> TypeParameterName {
    TypeParameterName(name.to_string())
}

// Fields that are valid

#[test]
fn a_field_with_a_parameter_and_a_type_after_to_is_valid() {
    assert_eq!(
        validates(
            field(
                &[],
                "Root",
                "president",
                &[],
                &[("number", "Number")],
                "President".wrap_some()
            )
            .wrap_vec()
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_field_without_parameters_is_valid() {
    assert_eq!(
        validates(field(&[], "Root", "Nothing", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_an_enum_is_valid() {
    assert_eq!(
        validates(field(&[], "Size", "label", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_a_struct_is_valid() {
    assert_eq!(
        validates(field(&[], "Cursor", "decode", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_an_opaque_entity_is_valid() {
    assert_eq!(
        validates(field(&[], "Clock", "now", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_application_of_a_generic_struct_is_valid() {
    assert_eq!(
        validates(field(&["T"], "Page<T>", "contains", &[], &[("item", "T")], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_one_application_of_a_generic_struct_is_valid() {
    assert_eq!(
        validates(field(&[], "Page<Number>", "sum", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_array_is_valid() {
    assert_eq!(
        validates(field(&["T"], "Array<T>", "length", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_whose_parent_type_parameters_only_the_parent_uses_is_valid() {
    assert_eq!(
        validates(field(&["T", "E"], "Result<T, E>", "isOk", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_a_nested_application_is_valid() {
    assert_eq!(
        validates(
            field(
                &["T", "E"],
                "Result<Option<T>, E>",
                "isPresent",
                &[],
                &[],
                None
            )
            .wrap_vec()
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_field_whose_parent_repeats_a_type_parameter_is_valid() {
    assert_eq!(
        validates(field(&["T"], "Result<T, T>", "either", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_a_result_that_cannot_be_an_err_is_valid() {
    assert_eq!(
        validates(
            field(
                &["T"],
                "Result<T, Never>",
                "value",
                &[],
                &[],
                "T".wrap_some()
            )
            .wrap_vec()
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_type_is_valid() {
    assert_eq!(
        validates(field(&["T"], "T", "describe", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_type_parameter_of_the_field_in_a_parameter_type_is_valid() {
    assert_eq!(
        validates(field(&[], "Root", "printId", &["T"], &[("id", "Id<T>")], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_type_parameter_of_the_field_after_to_is_valid() {
    assert_eq!(
        validates(field(&["T"], "T", "asOk", &["E"], &[], "Result<T, E>".wrap_some()).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_option_is_valid() {
    assert_eq!(
        validates(field(&["T"], "Option<T>", "isSome", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn a_parent_type_parameter_after_to_is_valid() {
    assert_eq!(
        validates(
            field(
                &["T"],
                "Page<T>",
                "first",
                &[],
                &[],
                "Option<T>".wrap_some()
            )
            .wrap_vec()
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_generic_type_applied_after_to_is_valid() {
    assert_eq!(
        validates(
            field(
                &[],
                "Root",
                "firstPage",
                &[],
                &[],
                "Page<Number>".wrap_some()
            )
            .wrap_vec()
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_type_parameter_alone_after_to_is_valid() {
    assert_eq!(
        validates(field(&["T"], "T", "identity", &[], &[], "T".wrap_some()).wrap_vec()),
        ().wrap_ok()
    );
}

#[test]
fn never_after_to_is_valid() {
    assert_eq!(
        validates(field(&[], "User", "impossible", &[], &[], "Never".wrap_some()).wrap_vec()),
        ().wrap_ok()
    );
}

// Fields that are not valid

#[test]
fn a_parent_without_its_type_argument_is_an_error() {
    assert_eq!(
        validates(field(&[], "Page", "count", &[], &[], None).wrap_vec()),
        field_errors(
            (
                0,
                type_error(
                    FieldTypePosition::Parent,
                    vec![],
                    argument_count("Page", 1, 0)
                )
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_that_the_field_does_not_declare_is_not_a_type() {
    assert_eq!(
        validates(field(&[], "Page<T>", "count", &[], &[], None).wrap_vec()),
        field_errors(
            (
                0,
                type_error(FieldTypePosition::Parent, 0.wrap_vec(), unknown_name("T"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_parent_with_a_type_argument_that_it_does_not_take_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "Cursor<T>", "count", &[], &[], None).wrap_vec()),
        field_errors(
            (
                0,
                type_error(
                    FieldTypePosition::Parent,
                    vec![],
                    argument_count("Cursor", 0, 1)
                )
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_parent_type_parameter_declared_twice_is_an_error() {
    assert_eq!(
        validates(field(&["T", "T"], "Result<T, T>", "both", &[], &[], None).wrap_vec()),
        field_errors((0, FieldProblem::DuplicateTypeParameter(type_parameter("T"))).wrap_vec())
    );
}

#[test]
fn a_type_parameter_with_the_name_of_a_type_is_an_error() {
    assert_eq!(
        validates(field(&["Cursor"], "Page<Cursor>", "count", &[], &[], None).wrap_vec()),
        field_errors(
            (
                0,
                FieldProblem::ShadowingTypeParameter(type_parameter("Cursor"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_parent_type_parameter_that_is_not_in_the_parent_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "Page<Number>", "total", &[], &[], None).wrap_vec()),
        field_errors(
            (
                0,
                FieldProblem::ParentTypeParameterNotInParent(type_parameter("T"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_of_the_field_in_no_parameter_type_and_not_after_to_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "Page<T>", "add", &["U"], &[], None).wrap_vec()),
        field_errors((0, FieldProblem::UnusedTypeParameter(type_parameter("U"))).wrap_vec())
    );
}

#[test]
fn a_type_parameter_in_both_lists_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "T", "asOk", &["T"], &[], "Result<T, T>".wrap_some()).wrap_vec()),
        field_errors((0, FieldProblem::DuplicateTypeParameter(type_parameter("T"))).wrap_vec())
    );
}

#[test]
fn an_undeclared_type_parameter_in_a_parameter_type_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "Page<T>", "add", &[], &[("x", "U")], None).wrap_vec()),
        field_errors((0, type_error(parameter("x"), vec![], unknown_name("U"))).wrap_vec())
    );
}

#[test]
fn int_is_not_a_parameter_type() {
    assert_eq!(
        validates(field(&[], "Root", "president", &[], &[("number", "Int")], None).wrap_vec()),
        field_errors(
            (
                0,
                type_error(parameter("number"), vec![], unknown_name("Int"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_parameter_declared_twice_is_an_error() {
    assert_eq!(
        validates(
            field(
                &[],
                "Root",
                "president",
                &[],
                &[("number", "Number"), ("number", "String")],
                None
            )
            .wrap_vec()
        ),
        field_errors(
            (
                0,
                FieldProblem::DuplicateParameter(VariableName("number".to_string()))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_generic_type_after_to_without_its_type_argument_is_an_error() {
    assert_eq!(
        validates(field(&[], "User", "x", &[], &[], "Page".wrap_some()).wrap_vec()),
        field_errors(
            (
                0,
                type_error(FieldTypePosition::To, vec![], argument_count("Page", 1, 0))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn an_undeclared_type_parameter_after_to_is_an_error() {
    assert_eq!(
        validates(field(&[], "User", "x", &[], &[], "Page<T>".wrap_some()).wrap_vec()),
        field_errors(
            (
                0,
                type_error(FieldTypePosition::To, 0.wrap_vec(), unknown_name("T"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_after_to_with_too_few_type_arguments_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "Page<T>", "x", &[], &[], "Result<T>".wrap_some()).wrap_vec()),
        field_errors(
            (
                0,
                type_error(
                    FieldTypePosition::To,
                    vec![],
                    argument_count("Result", 2, 1)
                )
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_with_a_type_argument_after_to_is_an_error() {
    assert_eq!(
        validates(field(&["T"], "T", "x", &[], &[], "T<Number>".wrap_some()).wrap_vec()),
        field_errors(
            (
                0,
                type_error(FieldTypePosition::To, vec![], argument_count("T", 0, 1))
            )
                .wrap_vec()
        )
    );
}

// Overlapping fields

/// The error that the field at `field` and the earlier field at `other`
/// both match a record of type `record`.
fn overlap(field: usize, other: usize, record: &str) -> Result<(), NonEmpty<FieldError>> {
    field_errors(
        (
            field,
            FieldProblem::Overlap(FieldOverlap {
                other,
                record: resolved(compiled(DECLARATIONS).reference(), record),
            }),
        )
            .wrap_vec(),
    )
}

#[test]
fn fields_of_one_name_on_different_applications_are_valid() {
    assert_eq!(
        validates(vec![
            field(&[], "Option<Cursor>", "after", &[], &[], None),
            field(&[], "Option<Range>", "after", &[], &[], None),
        ]),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_application_overlaps_a_field_of_its_name_on_one_application() {
    assert_eq!(
        validates(vec![
            field(&["T"], "Option<T>", "after", &[], &[], None),
            field(&[], "Option<Cursor>", "after", &[], &[], None),
        ]),
        overlap(1, 0, "Option<Cursor>")
    );
}

#[test]
fn two_parents_overlap_on_the_application_that_both_match() {
    assert_eq!(
        validates(vec![
            field(&["T", "E"], "Result<T, E>", "x", &[], &[], None),
            field(&[], "Result<String, Foo>", "x", &[], &[], None),
        ]),
        overlap(1, 0, "Result<String, Foo>")
    );
}

#[test]
fn parents_that_differ_in_a_type_argument_written_in_both_do_not_overlap() {
    assert_eq!(
        validates(vec![
            field(&["T"], "Result<T, Foo>", "y", &[], &[], None),
            field(&[], "Result<String, Bar>", "y", &[], &[], None),
        ]),
        ().wrap_ok()
    );
}

#[test]
fn a_repeated_type_parameter_does_not_overlap_an_application_to_different_types() {
    assert_eq!(
        validates(vec![
            field(&["T"], "Result<T, T>", "z", &[], &[], None),
            field(&[], "Result<String, Foo>", "z", &[], &[], None),
        ]),
        ().wrap_ok()
    );
}

#[test]
fn two_generic_parents_overlap_on_the_application_that_both_match() {
    assert_eq!(
        validates(vec![
            field(&["T"], "Result<T, String>", "w", &[], &[], None),
            field(&["U"], "Result<Number, U>", "w", &[], &[], None),
        ]),
        overlap(1, 0, "Result<Number, String>")
    );
}

#[test]
fn parents_that_only_an_infinite_type_matches_do_not_overlap() {
    assert_eq!(
        validates(vec![
            field(&["T"], "Result<T, Option<T>>", "v", &[], &[], None),
            field(&["U"], "Result<Option<U>, U>", "v", &[], &[], None),
        ]),
        ().wrap_ok()
    );
}

#[test]
fn a_field_on_every_type_overlaps_a_field_of_its_name_on_an_entity() {
    assert_eq!(
        validates(vec![
            field(&["T"], "T", "describe", &[], &[], None),
            field(&[], "User", "describe", &[], &[], None),
        ]),
        overlap(1, 0, "User")
    );
}

#[test]
fn fields_of_one_name_on_different_entities_are_valid() {
    assert_eq!(
        validates(vec![
            field(&[], "Size", "label", &[], &[], None),
            field(&[], "Cursor", "label", &[], &[], None),
        ]),
        ().wrap_ok()
    );
}

#[test]
fn a_field_may_have_the_name_of_a_record_key() {
    assert_eq!(
        validates(field(&[], "User", "name", &[], &[], None).wrap_vec()),
        ().wrap_ok()
    );
}
