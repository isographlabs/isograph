use iso_types::{
    ArgumentCountMismatch, EntityName, FieldError, FieldName, FieldOverlap, FieldProblem,
    FieldTypeError, FieldTypePosition, ParentKey, ParentKeyEntity, ParentKeyKind, Selection,
    SelectionError, SpecificParent, TypeError, TypeParameterName, TypeProblem, VariableName,
};
use prelude::Postfix;

use super::*;

/// Every error of the `field` literals `fields` against the declarations of
/// the examples.
fn validates(fields: &[&str]) -> Vec<FieldError> {
    validate_fields(compiled(DECLARATIONS).reference(), fields).errors
}

fn field_errors(errors: Vec<(usize, FieldProblem)>) -> Vec<FieldError> {
    errors
        .into_iter()
        .map(|(field, problem)| FieldError { field, problem })
        .collect()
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
        validates(&["field Root.president(number: Number) to President"]),
        Vec::new()
    );
}

#[test]
fn a_field_without_parameters_is_valid() {
    assert_eq!(validates(&["field Root.Nothing()"]), Vec::new());
}

#[test]
fn a_field_on_an_enum_is_valid() {
    assert_eq!(validates(&["field Size.label"]), Vec::new());
}

#[test]
fn a_field_on_a_struct_is_valid() {
    assert_eq!(validates(&["field Cursor.decode"]), Vec::new());
}

#[test]
fn a_field_on_a_built_in_type_is_valid() {
    assert_eq!(
        validates(&[
            "field String.uppercase to String",
            "field Number.double to Number",
            "field Boolean.not to Boolean"
        ]),
        Vec::new()
    );
}

#[test]
fn a_field_on_an_opaque_entity_is_valid() {
    assert_eq!(validates(&["field Clock.now"]), Vec::new());
}

#[test]
fn a_field_on_every_application_of_a_generic_struct_is_valid() {
    assert_eq!(
        validates(&["field<T> Page<T>.contains(item: T)"]),
        Vec::new()
    );
}

#[test]
fn a_field_on_one_application_of_a_generic_struct_is_valid() {
    assert_eq!(validates(&["field Page<Number>.sum"]), Vec::new());
}

#[test]
fn a_field_on_every_array_is_valid() {
    assert_eq!(validates(&["field<T> Array<T>.length"]), Vec::new());
}

#[test]
fn a_field_whose_parent_type_parameters_only_the_parent_uses_is_valid() {
    assert_eq!(validates(&["field<T, E> Result<T, E>.isOk"]), Vec::new());
}

#[test]
fn a_field_on_a_nested_application_is_valid() {
    assert_eq!(
        validates(&["field<T, E> Result<Option<T>, E>.isPresent"]),
        Vec::new()
    );
}

#[test]
fn a_field_whose_parent_repeats_a_type_parameter_is_valid() {
    assert_eq!(validates(&["field<T> Result<T, T>.either"]), Vec::new());
}

#[test]
fn a_field_on_a_result_that_cannot_be_an_err_is_valid() {
    assert_eq!(
        validates(&["field<T> Result<T, Never>.value to T"]),
        Vec::new()
    );
}

#[test]
fn a_field_on_every_type_is_valid() {
    assert_eq!(validates(&["field<T> T.describe"]), Vec::new());
}

#[test]
fn a_type_parameter_of_the_field_in_a_parameter_type_is_valid() {
    assert_eq!(validates(&["field Root.printId<T>(id: Id<T>)"]), Vec::new());
}

#[test]
fn a_type_parameter_of_the_field_after_to_is_valid() {
    assert_eq!(
        validates(&["field<T> T.asOk<E> to Result<T, E>"]),
        Vec::new()
    );
}

#[test]
fn a_field_on_every_option_is_valid() {
    assert_eq!(validates(&["field<T> Option<T>.isSome"]), Vec::new());
}

#[test]
fn a_parent_type_parameter_after_to_is_valid() {
    assert_eq!(
        validates(&["field<T> Page<T>.first to Option<T>"]),
        Vec::new()
    );
}

#[test]
fn a_generic_type_applied_after_to_is_valid() {
    assert_eq!(
        validates(&["field Root.firstPage to Page<Number>"]),
        Vec::new()
    );
}

#[test]
fn a_type_parameter_alone_after_to_is_valid() {
    assert_eq!(validates(&["field<T> T.identity to T"]), Vec::new());
}

#[test]
fn never_after_to_is_valid() {
    assert_eq!(validates(&["field User.impossible to Never"]), Vec::new());
}

// Fields that are not valid

#[test]
fn a_parent_without_its_type_argument_is_an_error() {
    assert_eq!(
        validates(&["field Page.count"]),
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
        validates(&["field Page<T>.count"]),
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
        validates(&["field<T> Cursor<T>.count"]),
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
        validates(&["field<T, T> Result<T, T>.both"]),
        field_errors((0, FieldProblem::DuplicateTypeParameter(type_parameter("T"))).wrap_vec())
    );
}

#[test]
fn a_type_parameter_with_the_name_of_a_type_is_an_error() {
    assert_eq!(
        validates(&["field<Cursor> Page<Cursor>.count"]),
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
        validates(&["field<T> Page<Number>.total"]),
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
        validates(&["field<T> Page<T>.add<U>"]),
        field_errors((0, FieldProblem::UnusedTypeParameter(type_parameter("U"))).wrap_vec())
    );
}

#[test]
fn a_type_parameter_in_both_lists_is_an_error() {
    assert_eq!(
        validates(&["field<T> T.asOk<T> to Result<T, T>"]),
        field_errors((0, FieldProblem::DuplicateTypeParameter(type_parameter("T"))).wrap_vec())
    );
}

#[test]
fn an_undeclared_type_parameter_in_a_parameter_type_is_an_error() {
    assert_eq!(
        validates(&["field<T> Page<T>.add(x: U)"]),
        field_errors((0, type_error(parameter("x"), vec![], unknown_name("U"))).wrap_vec())
    );
}

#[test]
fn int_is_not_a_parameter_type() {
    assert_eq!(
        validates(&["field Root.president(number: Int)"]),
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
        validates(&["field Root.president(number: Number, number: String)"]),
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
        validates(&["field User.x to Page"]),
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
        validates(&["field User.x to Page<T>"]),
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
        validates(&["field<T> Page<T>.x to Result<T>"]),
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
        validates(&["field<T> T.x to T<Number>"]),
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
fn overlap(field: usize, other: usize, record: &str) -> Vec<FieldError> {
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
fn a_field_that_overlaps_an_earlier_field_does_not_exclude_a_later_field() {
    assert_eq!(
        validates(&[
            "field Option<Cursor>.x",
            "field<T> Option<T>.x",
            "field Option<Range>.x"
        ]),
        overlap(1, 0, "Option<Cursor>")
    );
}

#[test]
fn an_overlap_names_the_type_parameters_of_the_earlier_field() {
    let declarations = compiled(DECLARATIONS);
    let scope = valid_fields(declarations.reference(), &["field<T> T.t"])
        .field(0)
        .expect("the test declares one field")
        .scope();
    assert_eq!(
        validates(&["field<T> Option<T>.x", "field<T> Option<T>.x"]),
        field_errors(
            (
                1,
                FieldProblem::Overlap(FieldOverlap {
                    other: 0,
                    record: resolved_in(declarations.reference(), scope.reference(), "Option<T>"),
                }),
            )
                .wrap_vec()
        )
    );
}

#[test]
fn fields_of_one_name_on_different_applications_are_valid() {
    assert_eq!(
        validates(&["field Option<Cursor>.after", "field Option<Range>.after"]),
        Vec::new()
    );
}

#[test]
fn a_field_on_every_application_overlaps_a_field_of_its_name_on_one_application() {
    assert_eq!(
        validates(&["field<T> Option<T>.after", "field Option<Cursor>.after"]),
        overlap(1, 0, "Option<Cursor>")
    );
}

#[test]
fn two_parents_overlap_on_the_application_that_both_match() {
    assert_eq!(
        validates(&["field<T, E> Result<T, E>.x", "field Result<String, Foo>.x"]),
        overlap(1, 0, "Result<String, Foo>")
    );
}

#[test]
fn parents_that_differ_in_a_type_argument_written_in_both_do_not_overlap() {
    assert_eq!(
        validates(&["field<T> Result<T, Foo>.y", "field Result<String, Bar>.y"]),
        Vec::new()
    );
}

#[test]
fn a_repeated_type_parameter_does_not_overlap_an_application_to_different_types() {
    assert_eq!(
        validates(&["field<T> Result<T, T>.z", "field Result<String, Foo>.z"]),
        Vec::new()
    );
}

#[test]
fn two_generic_parents_overlap_on_the_application_that_both_match() {
    assert_eq!(
        validates(&[
            "field<T> Result<T, String>.w",
            "field<U> Result<Number, U>.w"
        ]),
        overlap(1, 0, "Result<Number, String>")
    );
}

#[test]
fn parents_that_only_an_infinite_type_matches_do_not_overlap() {
    assert_eq!(
        validates(&[
            "field<T> Result<T, Option<T>>.v",
            "field<U> Result<Option<U>, U>.v"
        ]),
        Vec::new()
    );
}

#[test]
fn a_field_on_every_type_overlaps_a_field_of_its_name_on_an_entity() {
    assert_eq!(
        validates(&["field<T> T.describe", "field User.describe"]),
        overlap(1, 0, "User")
    );
}

#[test]
fn fields_of_one_name_on_different_entities_are_valid() {
    assert_eq!(
        validates(&["field Size.label", "field Cursor.label"]),
        Vec::new()
    );
}

#[test]
fn a_field_may_have_the_name_of_a_record_key() {
    assert_eq!(validates(&["field User.name"]), Vec::new());
}

// Fields next to a field with an error

/// The index of the field that a selection of `name` without arguments on a
/// `Root` record selects among `fields`.
fn select_on_root(fields: &Fields, name: &str) -> Result<usize, NonEmpty<SelectionError>> {
    let declarations = compiled(DECLARATIONS);
    fields
        .resolve_selection(
            declarations.reference(),
            Scope::default().reference(),
            resolved(declarations.reference(), "Root").reference(),
            Selection {
                field: FieldName(name.to_string()),
                type_arguments: vec![],
                arguments: vec![],
            }
            .reference(),
        )
        .map(|resolved| resolved.field)
}

#[test]
fn a_field_with_an_error_leaves_the_other_fields_valid() {
    let validated = validate_fields(
        compiled(DECLARATIONS).reference(),
        &["field Root.broken(x: Int)", "field Root.fine"],
    );
    assert_eq!(
        (
            validated.fields.field(0).is_some(),
            validated.fields.field(1).is_some()
        ),
        (false, true)
    );
}

#[test]
fn a_selection_of_a_field_with_an_error_is_an_error_about_that_field() {
    let validated = validate_fields(
        compiled(DECLARATIONS).reference(),
        &["field Root.broken(x: Int)"],
    );
    assert_eq!(
        select_on_root(validated.fields.reference(), "broken"),
        NonEmpty::new(SelectionError::InvalidField(FieldName(
            "broken".to_string()
        )))
        .wrap_err()
    );
}

#[test]
fn a_selection_of_an_invalid_name_is_an_error_about_that_field() {
    let validated = compiled(DECLARATIONS).validate_fields(
        &[],
        FieldName("unconverted".to_string()).wrap_vec().as_slice(),
    );
    assert_eq!(
        select_on_root(validated.fields.reference(), "unconverted"),
        NonEmpty::new(SelectionError::InvalidField(FieldName(
            "unconverted".to_string()
        )))
        .wrap_err()
    );
}

#[test]
fn of_two_overlapping_fields_the_first_is_valid() {
    let validated = validate_fields(
        compiled(DECLARATIONS).reference(),
        &["field<T> T.describe", "field User.describe"],
    );
    assert_eq!(
        (
            validated.fields.field(0).is_some(),
            validated.fields.field(1).is_some()
        ),
        (true, false)
    );
}

#[test]
fn a_field_whose_parent_names_a_declaration_with_an_error_is_an_error() {
    let validated = validate_declarations(item_declarations("struct A(Int)").as_slice(), &[]);
    assert_eq!(
        validate_fields(validated.declarations.reference(), &["field A.x"]).errors,
        field_errors(
            (
                0,
                type_error(
                    FieldTypePosition::Parent,
                    vec![],
                    TypeProblem::InvalidDeclaration(EntityName("A".to_string()))
                )
            )
                .wrap_vec()
        )
    );
}

// Parent keys

fn parent_key(literal: &str) -> ParentKey {
    valid_fields(compiled(DECLARATIONS).reference(), &[literal])
        .field(0)
        .expect("the test declares one field")
        .parent_key()
}

fn entity_key(name: &str, arguments: Vec<ParentKey>) -> ParentKey {
    ParentKey::Entity(ParentKeyEntity {
        name: EntityName(name.to_string()),
        arguments,
    })
}

#[test]
fn a_parent_key_replaces_each_parent_type_parameter_by_its_position() {
    assert_eq!(
        parent_key("field<A, B> Result<B, A>.swap"),
        entity_key(
            "Result",
            vec![ParentKey::Position(1), ParentKey::Position(0)]
        )
    );
}

#[test]
fn a_parent_on_an_entity_without_type_arguments_is_general() {
    assert_eq!(
        parent_key("field User.name").kind(),
        ParentKeyKind::General("User")
    );
}

#[test]
fn a_parent_on_a_built_in_type_is_general() {
    assert_eq!(
        parent_key("field String.uppercase to String").kind(),
        ParentKeyKind::General("String")
    );
}

#[test]
fn a_parent_on_distinct_parent_type_parameters_is_general() {
    assert_eq!(
        parent_key("field<A, B> Result<B, A>.swap").kind(),
        ParentKeyKind::General("Result")
    );
}

#[test]
fn a_parent_with_a_written_type_argument_is_specific() {
    let key = parent_key("field Option<Cursor>.after");
    assert_eq!(
        key.kind(),
        ParentKeyKind::Specific(SpecificParent {
            name: "Option",
            arguments: entity_key("Cursor", vec![]).wrap_vec().as_slice(),
        })
    );
}

#[test]
fn a_parent_that_repeats_a_parent_type_parameter_is_specific() {
    let key = parent_key("field<T> Result<T, T>.either");
    assert_eq!(
        key.kind(),
        ParentKeyKind::Specific(SpecificParent {
            name: "Result",
            arguments: &[ParentKey::Position(0), ParentKey::Position(0)],
        })
    );
}

#[test]
fn a_parent_that_is_a_parent_type_parameter_is_every_type() {
    assert_eq!(
        parent_key("field<T> T.describe").kind(),
        ParentKeyKind::EveryType
    );
}
