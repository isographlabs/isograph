use iso_types::{
    ArgumentCountMismatch, Constructor, ConstructorShapeMismatch, EntityName, FloatLiteral,
    IntegerLiteral, LiteralMismatch, NameMismatch, QualifiedVariant, RecordKey, TypeError,
    TypeProblem, ValueError, ValueProblem, ValueStep, VariableMismatch, VariableName, VariantName,
};
use prelude::Postfix;

use super::*;

/// Each error of the value `source` against the type `expected`.
fn check(expected: &str, source: &str) -> Vec<ValueError> {
    let declarations = compiled(DECLARATIONS);
    declarations.check_value(
        Scope::default().reference(),
        value(source).reference(),
        resolved(declarations.reference(), expected).reference(),
    )
}

/// Each error of the value `source` against the type `expected`, in the
/// selection set of the `field` literal `enclosing`.
fn check_in(enclosing: &str, expected: &str, source: &str) -> Vec<ValueError> {
    let declarations = compiled(DECLARATIONS);
    let scope = valid_fields(declarations.reference(), &[enclosing])
        .field(0)
        .expect("the test declares one field")
        .scope();
    declarations.check_value(
        scope.reference(),
        value(source).reference(),
        resolved_in(declarations.reference(), scope.reference(), expected).reference(),
    )
}

/// `check_in` the selection set of `field Root.Example`.
fn check_in_example(expected: &str, source: &str) -> Vec<ValueError> {
    check_in(
        "field Root.Example(n: Number, c: Cursor, o: Option<Number>, b: Box<Number>, h: Handle<Number>, r: Result<User, Never>, x: Never)",
        expected,
        source,
    )
}

fn error(path: Vec<ValueStep>, problem: ValueProblem) -> Vec<ValueError> {
    ValueError { path, problem }.wrap_vec()
}

/// The error that the value at `path`, of type `found`, does not fit
/// `expected`.
fn literal_mismatch(path: Vec<ValueStep>, found: &str, expected: &str) -> Vec<ValueError> {
    let declarations = compiled(DECLARATIONS);
    error(
        path,
        ValueProblem::LiteralMismatch(LiteralMismatch {
            found: resolved(declarations.reference(), found),
            expected: resolved(declarations.reference(), expected),
        }),
    )
}

fn variable_mismatch(path: Vec<ValueStep>, variable_type: &str, expected: &str) -> Vec<ValueError> {
    let declarations = compiled(DECLARATIONS);
    error(
        path,
        ValueProblem::VariableMismatch(VariableMismatch {
            variable_type: resolved(declarations.reference(), variable_type),
            expected: resolved(declarations.reference(), expected),
        }),
    )
}

/// The error that a value of the type named `found`, which leaves its type
/// arguments out, does not fit `expected`.
fn name_mismatch(found: &str, expected: &str) -> Vec<ValueError> {
    error(
        vec![],
        ValueProblem::NameMismatch(NameMismatch {
            found: EntityName(found.to_string()),
            expected: resolved(compiled(DECLARATIONS).reference(), expected),
        }),
    )
}

fn shape_mismatch(mismatch: ConstructorShapeMismatch) -> Vec<ValueError> {
    error(vec![], ValueProblem::ConstructorShape(mismatch))
}

fn type_error(problem: TypeProblem) -> Vec<ValueError> {
    error(
        vec![],
        ValueProblem::Type(TypeError {
            path: vec![],
            problem,
        }),
    )
}

fn argument_count(name: &str, expected: usize, written: usize) -> TypeProblem {
    TypeProblem::ArgumentCount(ArgumentCountMismatch {
        name: EntityName(name.to_string()),
        expected,
        written,
    })
}

fn qualified(entity: &str, variant: &str) -> QualifiedVariant {
    QualifiedVariant {
        entity: value_type(entity),
        variant: VariantName(variant.to_string()),
    }
}

fn unknown_variable(name: &str) -> Vec<ValueError> {
    error(
        vec![],
        ValueProblem::UnknownVariable(VariableName(name.to_string())),
    )
}

// Values that fit

#[test]
fn a_string_is_a_string() {
    assert_eq!(check("String", "\"abc\""), vec![]);
}

#[test]
fn true_is_a_boolean() {
    assert_eq!(check("Boolean", "true"), vec![]);
}

#[test]
fn a_negative_integer_is_a_number() {
    assert_eq!(check("Number", "-3"), vec![]);
}

#[test]
fn a_number_with_a_fraction_is_a_number() {
    assert_eq!(check("Number", "1.5"), vec![]);
}

#[test]
fn a_number_with_an_exponent_is_a_number() {
    assert_eq!(check("Number", "1e10"), vec![]);
}

#[test]
fn a_wrapper_value_is_its_wrapper() {
    assert_eq!(check("Cursor", "Cursor(\"abc\")"), vec![]);
}

#[test]
fn a_record_value_with_every_key_is_its_record() {
    assert_eq!(check("Range", "Range { from: 1, to: 16 }"), vec![]);
}

#[test]
fn the_keys_of_a_record_value_may_be_in_any_order() {
    assert_eq!(check("Range", "Range { to: 16, from: 1 }"), vec![]);
}

#[test]
fn an_empty_record_value_is_a_record_without_keys() {
    assert_eq!(check("Empty", "Empty {}"), vec![]);
}

#[test]
fn a_unit_variant_is_its_enum() {
    assert_eq!(check("Size", "Size.Compact"), vec![]);
}

#[test]
fn the_variant_of_an_enum_of_one_variant_is_its_enum() {
    assert_eq!(check("Single", "Single.Only"), vec![]);
}

#[test]
fn a_wrapper_variant_is_its_enum() {
    assert_eq!(
        check("Filter", "Filter.Between(Range { from: 1, to: 16 })"),
        vec![]
    );
}

#[test]
fn a_value_of_an_enum_that_reaches_itself_is_its_enum() {
    assert_eq!(
        check(
            "Expr",
            "Expr.Add(Sum { left: Expr.Lit(1), right: Expr.Neg(Expr.Lit(2)) })"
        ),
        vec![]
    );
}

#[test]
fn a_list_is_an_array() {
    assert_eq!(check("Array<Number>", "Array<Number>[1, 2]"), vec![]);
}

#[test]
fn an_empty_list_is_an_array() {
    assert_eq!(check("Array<Number>", "Array<Number>[]"), vec![]);
}

#[test]
fn a_list_of_lists_is_an_array_of_arrays() {
    assert_eq!(
        check(
            "Array<Array<Number>>",
            "Array<Array<Number>>[Array<Number>[1], Array<Number>[]]"
        ),
        vec![]
    );
}

#[test]
fn a_generic_wrapper_value_is_its_application() {
    assert_eq!(check("Box<Number>", "Box<Number>(1)"), vec![]);
}

#[test]
fn a_generic_wrapper_of_itself_is_its_application() {
    assert_eq!(
        check("Box<Box<Number>>", "Box<Box<Number>>(Box<Number>(1))"),
        vec![]
    );
}

#[test]
fn a_wrapper_with_an_unused_type_parameter_is_its_application() {
    assert_eq!(check("Id<User>", "Id<User>(\"u1\")"), vec![]);
}

#[test]
fn a_generic_record_value_is_its_application() {
    assert_eq!(
        check(
            "Page<Cursor>",
            "Page<Cursor> { items: Array<Cursor>[Cursor(\"a\")], next: Option<Cursor>.None }"
        ),
        vec![]
    );
}

#[test]
fn a_variant_of_a_generic_enum_is_its_application() {
    assert_eq!(
        check("Either<Number, String>", "Either<Number, String>.Left(1)"),
        vec![]
    );
}

#[test]
fn a_unit_variant_of_an_enum_with_an_unused_type_parameter_is_its_application() {
    assert_eq!(check("Tagged<User>", "Tagged<User>.Only"), vec![]);
}

#[test]
fn option_some_is_an_option() {
    assert_eq!(check("Option<Number>", "Option<Number>.Some(5)"), vec![]);
}

#[test]
fn option_none_is_an_option() {
    assert_eq!(check("Option<Number>", "Option<Number>.None"), vec![]);
}

#[test]
fn option_some_of_option_none_is_a_nested_option() {
    assert_eq!(
        check(
            "Option<Option<Number>>",
            "Option<Option<Number>>.Some(Option<Number>.None)"
        ),
        vec![]
    );
}

#[test]
fn result_ok_of_an_option_is_its_result() {
    assert_eq!(
        check(
            "Result<Option<Number>, String>",
            "Result<Option<Number>, String>.Ok(Option<Number>.Some(1))"
        ),
        vec![]
    );
}

#[test]
fn result_err_is_its_result() {
    assert_eq!(
        check(
            "Result<Option<Number>, String>",
            "Result<Option<Number>, String>.Err(\"missing\")"
        ),
        vec![]
    );
}

#[test]
fn result_ok_is_a_result_whose_error_type_is_never() {
    assert_eq!(
        check("Result<Number, Never>", "Result<Number, Never>.Ok(1)"),
        vec![]
    );
}

#[test]
fn a_generic_record_of_nested_built_in_types_is_its_application() {
    assert_eq!(
        check(
            "Lookup<Number>",
            "Lookup<Number> { found: Result<Option<Number>, String>.Ok(Option<Number>.None) }"
        ),
        vec![]
    );
}

// Values that leave their type arguments out

#[test]
fn option_some_without_its_type_argument_has_the_expected_type_argument() {
    assert_eq!(check("Option<Number>", "Option.Some(5)"), vec![]);
}

#[test]
fn option_none_without_its_type_argument_has_the_expected_type_argument() {
    assert_eq!(check("Option<Number>", "Option.None"), vec![]);
}

#[test]
fn a_list_after_its_type_name_has_the_expected_item_type() {
    assert_eq!(check("Array<Number>", "Array[1, 2]"), vec![]);
}

#[test]
fn an_empty_list_after_its_type_name_has_the_expected_item_type() {
    assert_eq!(check("Array<Number>", "Array[]"), vec![]);
}

#[test]
fn a_wrapper_without_its_unused_type_argument_has_the_expected_type_argument() {
    assert_eq!(check("Id<User>", "Id(\"u1\")"), vec![]);
}

#[test]
fn a_unit_variant_without_its_unused_type_argument_has_the_expected_type_argument() {
    assert_eq!(check("Tagged<User>", "Tagged.Only"), vec![]);
}

#[test]
fn the_payload_without_type_arguments_takes_the_payload_type_of_the_expected_type() {
    assert_eq!(
        check("Option<Option<Number>>", "Option.Some(Option.None)"),
        vec![]
    );
}

#[test]
fn a_record_key_without_type_arguments_takes_the_declared_key_type() {
    assert_eq!(
        check(
            "Page<Cursor>",
            "Page { items: Array[Cursor(\"a\")], next: Option.None }"
        ),
        vec![]
    );
}

#[test]
fn type_arguments_may_be_written_outside_and_left_out_inside() {
    assert_eq!(
        check(
            "Option<Option<Number>>",
            "Option<Option<Number>>.Some(Option.None)"
        ),
        vec![]
    );
}

#[test]
fn result_err_without_its_type_arguments_has_the_expected_type_arguments() {
    assert_eq!(
        check("Result<Option<Number>, String>", "Result.Err(\"missing\")"),
        vec![]
    );
}

// Numbers

#[test]
fn two_to_the_53_is_a_number() {
    assert_eq!(check("Number", "9007199254740992"), vec![]);
}

#[test]
fn negative_zero_is_a_number() {
    assert_eq!(check("Number", "-0"), vec![]);
}

#[test]
fn negative_zero_with_a_fraction_is_a_number() {
    assert_eq!(check("Number", "-0.0"), vec![]);
}

#[test]
fn an_integer_without_an_exact_value_is_not_a_number() {
    assert_eq!(
        check("Number", "9007199254740993"),
        error(vec![], ValueProblem::InexactInteger)
    );
}

#[test]
fn a_number_with_a_fraction_is_rounded() {
    assert_eq!(check("Number", "9007199254740993.0"), vec![]);
}

#[test]
fn a_number_with_a_fraction_has_the_value_of_the_nearest_number() {
    assert_eq!(
        FloatLiteral::new("9007199254740993.0".to_string()).map(|literal| literal.value()),
        9007199254740992.0.wrap_some()
    );
}

#[test]
fn a_text_that_is_not_an_integer_is_no_integer_literal() {
    assert_eq!(IntegerLiteral::new("1.5".to_string()), None);
}

#[test]
fn a_text_that_is_not_a_number_is_no_float_literal() {
    assert_eq!(FloatLiteral::new("inf".to_string()), None);
}

#[test]
fn a_large_finite_number_is_a_number() {
    assert_eq!(check("Number", "1e308"), vec![]);
}

#[test]
fn a_number_beyond_the_finite_values_is_not_a_number() {
    assert_eq!(
        check("Number", "1e309"),
        error(vec![], ValueProblem::NotFinite)
    );
}

#[test]
fn a_string_is_not_a_number() {
    assert_eq!(
        check("Number", "\"1\""),
        literal_mismatch(vec![], "String", "Number")
    );
}

// Wrappers

#[test]
fn a_payload_without_its_wrapper_is_not_the_wrapper() {
    assert_eq!(
        check("Cursor", "\"abc\""),
        literal_mismatch(vec![], "String", "Cursor")
    );
}

#[test]
fn the_payload_of_a_wrapper_is_checked_against_its_type() {
    assert_eq!(
        check("Cursor", "Cursor(1)"),
        literal_mismatch(ValueStep::Payload.wrap_vec(), "Number", "String")
    );
}

#[test]
fn a_wrapper_written_with_record_entries_is_an_error() {
    assert_eq!(
        check("Cursor", "Cursor { value: \"abc\" }"),
        shape_mismatch(ConstructorShapeMismatch::Wrapper(Constructor::Entity(
            value_type("Cursor")
        )))
    );
}

#[test]
fn a_constructed_value_of_a_built_in_type_is_an_error() {
    assert_eq!(
        check("String", "String(\"a\")"),
        shape_mismatch(ConstructorShapeMismatch::Unconstructed(value_type(
            "String"
        )))
    );
}

#[test]
fn an_array_written_as_a_wrapper_is_an_error() {
    assert_eq!(
        check("Array<Number>", "Array(1)"),
        shape_mismatch(ConstructorShapeMismatch::List(value_type("Array")))
    );
}

#[test]
fn a_constructed_value_of_a_type_parameter_is_an_error() {
    assert_eq!(
        check_in("field<T> T.t", "T", "T(1)"),
        shape_mismatch(ConstructorShapeMismatch::Unconstructed(value_type("T")))
    );
}

#[test]
fn a_value_of_a_declaration_with_an_error_is_an_error_about_that_declaration() {
    let validated = validate_declarations(item_declarations("struct A(Int)").as_slice(), &[]);
    assert_eq!(
        validated.declarations.check_value(
            Scope::default().reference(),
            value("A(1)").reference(),
            resolved(validated.declarations.reference(), "Number").reference(),
        ),
        type_error(TypeProblem::InvalidDeclaration(EntityName("A".to_string())))
    );
}

// Records

#[test]
fn a_record_value_without_a_key_is_an_error() {
    assert_eq!(
        check("Range", "Range { from: 1 }"),
        error(
            vec![],
            ValueProblem::MissingKey(RecordKey("to".to_string()))
        )
    );
}

#[test]
fn a_record_value_with_an_undeclared_key_is_an_error() {
    assert_eq!(
        check("Range", "Range { from: 1, to: 2, by: 3 }"),
        error(
            vec![],
            ValueProblem::UnknownKey(RecordKey("by".to_string()))
        )
    );
}

#[test]
fn a_record_value_with_a_key_written_twice_is_an_error() {
    assert_eq!(
        check("Range", "Range { from: 1, from: 2, to: 3 }"),
        error(
            vec![],
            ValueProblem::DuplicateKey(RecordKey("from".to_string()))
        )
    );
}

#[test]
fn a_record_written_with_a_payload_is_an_error() {
    assert_eq!(
        check("Range", "Range(1)"),
        shape_mismatch(ConstructorShapeMismatch::Record(value_type("Range")))
    );
}

// Enums

#[test]
fn an_unqualified_variant_is_a_variable() {
    assert_eq!(check("Size", "Compact"), unknown_variable("Compact"));
}

#[test]
fn a_variant_that_the_enum_does_not_declare_is_an_error() {
    assert_eq!(
        check("Size", "Size.Large"),
        error(
            vec![],
            ValueProblem::UnknownVariant(qualified("Size", "Large"))
        )
    );
}

#[test]
fn a_variant_of_a_struct_is_an_error() {
    assert_eq!(
        check("Cursor", "Cursor.Foo"),
        error(
            vec![],
            ValueProblem::UnknownVariant(qualified("Cursor", "Foo"))
        )
    );
}

#[test]
fn a_variant_of_a_built_in_type_is_an_error() {
    assert_eq!(
        check("String", "String.Foo"),
        error(
            vec![],
            ValueProblem::UnknownVariant(qualified("String", "Foo"))
        )
    );
}

#[test]
fn a_variant_of_an_array_is_an_error() {
    assert_eq!(
        check("Array<Number>", "Array.Foo"),
        error(
            vec![],
            ValueProblem::UnknownVariant(qualified("Array", "Foo"))
        )
    );
}

#[test]
fn a_variant_of_a_type_parameter_is_an_error() {
    assert_eq!(
        check_in("field<T> T.t", "T", "T.Foo"),
        error(vec![], ValueProblem::UnknownVariant(qualified("T", "Foo")))
    );
}

#[test]
fn a_unit_variant_with_a_payload_is_an_error() {
    assert_eq!(
        check("Size", "Size.Compact(1)"),
        shape_mismatch(ConstructorShapeMismatch::Unit(qualified("Size", "Compact")))
    );
}

#[test]
fn an_enum_name_with_a_payload_is_an_error() {
    assert_eq!(
        check("Size", "Size(1)"),
        shape_mismatch(ConstructorShapeMismatch::Enum(value_type("Size")))
    );
}

#[test]
fn a_variant_of_another_enum_is_not_the_enum() {
    assert_eq!(
        check("Size", "Density.Compact"),
        name_mismatch("Density", "Size")
    );
}

#[test]
fn a_variant_of_a_generic_enum_without_its_type_arguments_is_not_another_enum() {
    assert_eq!(
        check("Size", "Option.None"),
        name_mismatch("Option", "Size")
    );
}

#[test]
fn a_wrapper_variant_without_a_payload_is_an_error() {
    assert_eq!(
        check("Filter", "Filter.Between"),
        shape_mismatch(ConstructorShapeMismatch::Wrapper(Constructor::Variant(
            qualified("Filter", "Between")
        )))
    );
}

#[test]
fn a_constructed_value_of_an_opaque_entity_is_an_error() {
    assert_eq!(
        check("Clock", "Clock(1)"),
        shape_mismatch(ConstructorShapeMismatch::Opaque(value_type("Clock")))
    );
}

#[test]
fn never_declares_no_variant() {
    assert_eq!(
        check("Never", "Never.Some"),
        error(
            vec![],
            ValueProblem::UnknownVariant(qualified("Never", "Some"))
        )
    );
}

#[test]
fn a_variant_of_another_enum_without_variants_is_not_never() {
    assert_eq!(check("Never", "Void.Some"), name_mismatch("Void", "Never"));
}

// Lists

#[test]
fn a_list_without_its_type_is_an_error() {
    assert_eq!(
        check("Array<Number>", "[1, 2]"),
        error(vec![], ValueProblem::ListWithoutType)
    );
}

#[test]
fn an_item_of_a_list_without_its_type_arguments_is_checked_against_the_expected_item_type() {
    assert_eq!(
        check("Array<Number>", "Array[\"a\"]"),
        literal_mismatch(ValueStep::Item(0).wrap_vec(), "String", "Number")
    );
}

#[test]
fn a_list_item_that_does_not_fit_is_an_error_at_its_index() {
    assert_eq!(
        check("Array<Number>", "Array<Number>[1, \"a\"]"),
        literal_mismatch(ValueStep::Item(1).wrap_vec(), "String", "Number")
    );
}

#[test]
fn a_list_of_another_item_type_is_not_the_array() {
    assert_eq!(
        check("Array<Number>", "Array<String>[\"a\"]"),
        literal_mismatch(vec![], "Array<String>", "Array<Number>")
    );
}

// Option

#[test]
fn the_payload_of_option_some_without_its_type_argument_is_checked_against_the_expected_type_argument()
 {
    assert_eq!(
        check("Option<Number>", "Option.Some(\"a\")"),
        literal_mismatch(ValueStep::Payload.wrap_vec(), "String", "Number")
    );
}

#[test]
fn option_none_of_another_type_is_not_the_option() {
    assert_eq!(
        check("Option<Number>", "Option<String>.None"),
        literal_mismatch(vec![], "Option<String>", "Option<Number>")
    );
}

#[test]
fn the_payload_of_option_some_is_checked_against_its_type_argument() {
    assert_eq!(
        check("Option<Number>", "Option<Number>.Some(\"a\")"),
        literal_mismatch(ValueStep::Payload.wrap_vec(), "String", "Number")
    );
}

#[test]
fn option_some_without_a_payload_is_an_error() {
    assert_eq!(
        check("Option<Number>", "Option<Number>.Some"),
        shape_mismatch(ConstructorShapeMismatch::Wrapper(Constructor::Variant(
            qualified("Option<Number>", "Some")
        )))
    );
}

#[test]
fn option_none_with_a_payload_is_an_error() {
    assert_eq!(
        check("Option<Number>", "Option<Number>.None(5)"),
        shape_mismatch(ConstructorShapeMismatch::Unit(qualified(
            "Option<Number>",
            "None"
        )))
    );
}

#[test]
fn a_number_is_not_an_option() {
    assert_eq!(
        check("Option<Number>", "5"),
        literal_mismatch(vec![], "Number", "Option<Number>")
    );
}

#[test]
fn an_unqualified_some_is_a_wrapper_of_an_entity_named_some() {
    assert_eq!(
        check("Option<Number>", "Some(5)"),
        type_error(TypeProblem::UnknownName(EntityName("Some".to_string())))
    );
}

#[test]
fn null_is_a_variable() {
    assert_eq!(check("Option<Number>", "null"), unknown_variable("null"));
}

#[test]
fn a_number_in_the_payload_of_a_nested_option_is_not_an_option() {
    assert_eq!(
        check("Option<Option<Number>>", "Option<Option<Number>>.Some(5)"),
        literal_mismatch(ValueStep::Payload.wrap_vec(), "Number", "Option<Number>")
    );
}

#[test]
fn an_option_of_another_type_in_the_payload_of_a_nested_option_is_an_error() {
    assert_eq!(
        check(
            "Option<Option<Number>>",
            "Option<Option<Number>>.Some(Option<String>.None)"
        ),
        literal_mismatch(
            ValueStep::Payload.wrap_vec(),
            "Option<String>",
            "Option<Number>"
        )
    );
}

#[test]
fn some_but_not_all_type_arguments_are_an_error() {
    assert_eq!(
        check(
            "Result<Option<Number>, String>",
            "Result<Option<Number>>.Ok(Option.None)"
        ),
        type_error(argument_count("Result", 2, 1))
    );
}

// Unused type parameters

#[test]
fn applications_that_differ_in_an_unused_type_argument_differ() {
    assert_eq!(
        check("Id<User>", "Id<Post>(\"u1\")"),
        literal_mismatch(vec![], "Id<Post>", "Id<User>")
    );
}

// Never

#[test]
fn no_number_is_a_never() {
    assert_eq!(
        check("Result<Number, Never>", "Result<Number, Never>.Err(1)"),
        literal_mismatch(ValueStep::Payload.wrap_vec(), "Number", "Never")
    );
}

#[test]
fn a_result_of_another_error_type_is_not_a_result_whose_error_type_is_never() {
    assert_eq!(
        check("Result<Number, Never>", "Result<Number, String>.Ok(1)"),
        literal_mismatch(vec![], "Result<Number, String>", "Result<Number, Never>")
    );
}

#[test]
fn an_error_in_the_payload_of_a_payload_has_its_full_path() {
    assert_eq!(
        check(
            "Result<Option<Number>, String>",
            "Result<Option<Number>, String>.Ok(Option<Number>.Some(1e309))"
        ),
        error(
            vec![ValueStep::Payload, ValueStep::Payload],
            ValueProblem::NotFinite
        )
    );
}

// Variables

#[test]
fn a_variable_fits_its_type() {
    assert_eq!(check_in_example("Number", "n"), vec![]);
}

#[test]
fn a_variable_does_not_fit_another_type() {
    assert_eq!(
        check_in_example("String", "c"),
        variable_mismatch(vec![], "Cursor", "String")
    );
}

#[test]
fn a_variable_of_an_option_fits_its_option() {
    assert_eq!(check_in_example("Option<Number>", "o"), vec![]);
}

#[test]
fn a_variable_in_the_payload_of_option_some_fits_its_type() {
    assert_eq!(
        check_in_example("Option<Number>", "Option<Number>.Some(n)"),
        vec![]
    );
}

#[test]
fn a_variable_is_not_its_option() {
    assert_eq!(
        check_in_example("Option<Number>", "n"),
        variable_mismatch(vec![], "Number", "Option<Number>")
    );
}

#[test]
fn a_variable_of_an_option_in_the_payload_of_a_nested_option_fits() {
    assert_eq!(
        check_in_example("Option<Option<Number>>", "Option<Option<Number>>.Some(o)"),
        vec![]
    );
}

#[test]
fn a_variable_of_an_option_is_not_a_nested_option() {
    assert_eq!(
        check_in_example("Option<Option<Number>>", "o"),
        variable_mismatch(vec![], "Option<Number>", "Option<Option<Number>>")
    );
}

#[test]
fn a_variable_of_a_generic_struct_does_not_fit_another_application() {
    assert_eq!(
        check_in_example("Box<String>", "b"),
        variable_mismatch(vec![], "Box<Number>", "Box<String>")
    );
}

#[test]
fn a_variable_of_a_generic_opaque_entity_does_not_fit_another_application() {
    assert_eq!(
        check_in_example("Handle<String>", "h"),
        variable_mismatch(vec![], "Handle<Number>", "Handle<String>")
    );
}

#[test]
fn a_variable_may_be_a_list_item() {
    assert_eq!(
        check_in_example("Array<Number>", "Array<Number>[n, 7]"),
        vec![]
    );
}

#[test]
fn a_variable_may_be_a_record_entry() {
    assert_eq!(
        check_in_example("Range", "Range { from: n, to: 46 }"),
        vec![]
    );
}

#[test]
fn a_variable_of_a_result_whose_error_type_is_never_fits_its_type() {
    assert_eq!(check_in_example("Result<User, Never>", "r"), vec![]);
}

#[test]
fn a_variable_of_a_result_whose_error_type_is_never_does_not_fit_another_error_type() {
    assert_eq!(
        check_in_example("Result<User, String>", "r"),
        variable_mismatch(vec![], "Result<User, Never>", "Result<User, String>")
    );
}

#[test]
fn a_variable_of_never_fits_never() {
    assert_eq!(check_in_example("Never", "x"), vec![]);
}

#[test]
fn a_variable_of_never_does_not_fit_another_type() {
    assert_eq!(
        check_in_example("String", "x"),
        variable_mismatch(vec![], "Never", "String")
    );
}

#[test]
fn a_variable_of_never_in_a_payload_does_not_fit_another_type() {
    assert_eq!(
        check_in_example("Result<User, String>", "Result<User, String>.Err(x)"),
        variable_mismatch(ValueStep::Payload.wrap_vec(), "Never", "String")
    );
}

#[test]
fn an_undeclared_variable_is_an_error() {
    assert_eq!(
        check_in_example("Number", "missing"),
        unknown_variable("missing")
    );
}
