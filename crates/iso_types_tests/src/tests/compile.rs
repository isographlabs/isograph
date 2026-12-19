use iso_types::{
    ArgumentCountMismatch, DeclaredTypeError, EntityName, PayloadPosition, RecordKey, Shape,
    TypeError, TypeParameterName, TypePosition, TypeProblem, VariantName,
};
use prelude::Postfix;

use super::*;

/// Every error of `source`.
fn compiles(source: &str) -> Vec<DeclarationError> {
    compile(source).errors
}

fn wrapped_payload() -> TypePosition {
    TypePosition::Wrapped(PayloadPosition::Entity)
}

fn type_error(
    position: TypePosition,
    path: Vec<usize>,
    problem: TypeProblem,
) -> DeclarationProblem {
    DeclarationProblem::Type(
        DeclaredTypeError {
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

// Declarations that compile

#[test]
fn an_empty_source_compiles() {
    assert_eq!(compiles(""), Vec::new());
}

#[test]
fn an_opaque_entity_compiles() {
    assert_eq!(compiles("entity Clock"), Vec::new());
}

#[test]
fn an_opaque_entity_with_a_type_parameter_compiles() {
    assert_eq!(compiles("entity Handle<T>"), Vec::new());
}

#[test]
fn a_wrapper_compiles() {
    assert_eq!(compiles("struct Cursor(String)"), Vec::new());
}

#[test]
fn a_record_compiles() {
    assert_eq!(
        compiles("struct Range { from: Number, to: Number }"),
        Vec::new()
    );
}

#[test]
fn a_record_without_keys_compiles() {
    assert_eq!(compiles("struct Empty {}"), Vec::new());
}

#[test]
fn a_generic_wrapper_compiles() {
    assert_eq!(compiles("struct Box<T>(T)"), Vec::new());
}

#[test]
fn a_generic_record_compiles() {
    assert_eq!(
        compiles("struct Cursor(String)\nstruct Page<T> { items: Array<T>, next: Option<Cursor> }"),
        Vec::new()
    );
}

#[test]
fn a_struct_with_an_unused_type_parameter_compiles() {
    assert_eq!(compiles("struct Id<T>(String)"), Vec::new());
}

#[test]
fn an_enum_of_unit_variants_compiles() {
    assert_eq!(compiles("enum Size { Compact, Full }"), Vec::new());
}

#[test]
fn an_enum_with_unit_and_wrapper_variants_compiles() {
    assert_eq!(
        compiles("struct Range { from: Number, to: Number }\nenum Filter { All, Between(Range) }"),
        Vec::new()
    );
}

#[test]
fn a_generic_enum_compiles() {
    assert_eq!(
        compiles("enum Either<A, B> { Left(A), Right(B) }"),
        Vec::new()
    );
}

#[test]
fn an_enum_with_an_unused_type_parameter_compiles() {
    assert_eq!(compiles("enum Tagged<T> { Only }"), Vec::new());
}

#[test]
fn an_enum_of_one_variant_compiles() {
    assert_eq!(compiles("enum Single { Only }"), Vec::new());
}

#[test]
fn an_enum_without_variants_compiles() {
    assert_eq!(compiles("enum Void {}"), Vec::new());
}

#[test]
fn every_built_in_type_compiles_as_a_record_key() {
    assert_eq!(
        compiles(
            "struct All { a: String, b: Boolean, c: Number, d: Array<Number>, e: Option<Number>, f: Result<Number, String>, g: Never }"
        ),
        Vec::new()
    );
}

#[test]
fn a_record_that_reaches_itself_compiles() {
    assert_eq!(compiles("struct Path { parent: Option<Path> }"), Vec::new());
}

#[test]
fn an_enum_that_reaches_itself_through_a_record_compiles() {
    assert_eq!(
        compiles(
            "enum Expr { Lit(Number), Neg(Expr), Add(Sum) }\nstruct Sum { left: Expr, right: Expr }"
        ),
        Vec::new()
    );
}

#[test]
fn a_generic_enum_that_reaches_itself_with_another_type_argument_compiles() {
    assert_eq!(
        compiles("enum Nested<T> { Leaf(T), Deeper(Nested<Array<T>>) }"),
        Vec::new()
    );
}

#[test]
fn nested_built_in_types_compile() {
    assert_eq!(
        compiles("struct Lookup<T> { found: Result<Option<T>, String> }"),
        Vec::new()
    );
}

#[test]
fn a_declaration_may_refer_to_a_later_declaration() {
    assert_eq!(compiles("struct A(B)\nstruct B(Number)"), Vec::new());
}

#[test]
fn two_enums_may_declare_variants_of_the_same_name() {
    assert_eq!(
        compiles("enum Size { Compact, Full }\nenum Density { Compact, Sparse }"),
        Vec::new()
    );
}

#[test]
fn a_variant_may_have_the_name_of_an_entity() {
    assert_eq!(
        compiles("enum Size { Compact, Full }\nstruct Compact(Number)"),
        Vec::new()
    );
}

// Declarations that do not compile

#[test]
fn int_is_not_a_type() {
    assert_eq!(
        compiles("struct A(Int)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], unknown_name("Int"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn i32_is_not_a_type() {
    assert_eq!(
        compiles("struct A(I32)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], unknown_name("I32"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_variant_is_not_a_type() {
    assert_eq!(
        compiles("enum Size { Compact, Full }\nstruct A(Compact)"),
        declaration_errors(
            (
                1,
                type_error(wrapped_payload(), vec![], unknown_name("Compact"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn array_without_a_type_argument_does_not_compile() {
    assert_eq!(
        compiles("struct A(Array)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], argument_count("Array", 1, 0))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn result_with_one_type_argument_does_not_compile() {
    assert_eq!(
        compiles("struct A(Result<Number>)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], argument_count("Result", 2, 1))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn string_with_a_type_argument_does_not_compile() {
    assert_eq!(
        compiles("struct A(String<Number>)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], argument_count("String", 0, 1))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_with_a_type_argument_does_not_compile() {
    assert_eq!(
        compiles("struct Box<T>(T<Number>)"),
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], argument_count("T", 0, 1))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn an_undeclared_type_parameter_is_not_a_type() {
    assert_eq!(
        compiles("struct Box<T>(U)"),
        declaration_errors(
            (0, type_error(wrapped_payload(), vec![], unknown_name("U"))).wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_with_the_name_of_a_type_does_not_compile() {
    assert_eq!(
        compiles("struct Box<String>(String)"),
        declaration_errors(
            (
                0,
                DeclarationProblem::ShadowingTypeParameter(TypeParameterName("String".to_string()))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_declared_twice_does_not_compile() {
    assert_eq!(
        compiles("struct Pair<A, A> { a: A }"),
        declaration_errors(
            (
                0,
                DeclarationProblem::DuplicateTypeParameter(TypeParameterName("A".to_string()))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_declared_three_times_has_one_error() {
    assert_eq!(
        compiles("struct Triple<A, A, A> { a: A }"),
        declaration_errors(
            (
                0,
                DeclarationProblem::DuplicateTypeParameter(TypeParameterName("A".to_string()))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_parameter_with_the_name_of_a_type_declared_twice_has_one_error_of_each() {
    let string = || TypeParameterName("String".to_string());
    assert_eq!(
        compiles("struct Box<String, String>(String)"),
        declaration_errors(vec![
            (0, DeclarationProblem::DuplicateTypeParameter(string())),
            (0, DeclarationProblem::ShadowingTypeParameter(string())),
        ])
    );
}

#[test]
fn declaring_number_does_not_compile() {
    assert_eq!(
        compiles("struct Number(String)"),
        declaration_errors((0, DeclarationProblem::ReservedName).wrap_vec())
    );
}

#[test]
fn declaring_never_does_not_compile() {
    assert_eq!(
        compiles("enum Never {}"),
        declaration_errors((0, DeclarationProblem::ReservedName).wrap_vec())
    );
}

#[test]
fn declaring_a_name_twice_does_not_compile() {
    assert_eq!(
        compiles("struct Cursor(String)\nentity Cursor"),
        declaration_errors((1, DeclarationProblem::Redeclared).wrap_vec())
    );
}

#[test]
fn a_record_key_declared_twice_does_not_compile() {
    assert_eq!(
        compiles("struct User { name: String, name: Number }"),
        declaration_errors(
            (
                0,
                DeclarationProblem::DuplicateKey(RecordKey("name".to_string()))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_record_key_named_kind_does_not_compile() {
    assert_eq!(
        compiles("struct User { kind: String }"),
        declaration_errors((0, DeclarationProblem::KindKey).wrap_vec())
    );
}

#[test]
fn two_record_keys_named_kind_have_one_error_of_each() {
    assert_eq!(
        compiles("struct User { kind: String, kind: Number }"),
        declaration_errors(vec![
            (
                0,
                DeclarationProblem::DuplicateKey(RecordKey("kind".to_string()))
            ),
            (0, DeclarationProblem::KindKey),
        ])
    );
}

#[test]
fn a_variant_declared_twice_does_not_compile() {
    assert_eq!(
        compiles("enum Size { Compact, Compact }"),
        declaration_errors(
            (
                0,
                DeclarationProblem::DuplicateVariant(VariantName("Compact".to_string()))
            )
                .wrap_vec()
        )
    );
}

// Declarations next to a declaration with an error

#[test]
fn the_first_declaration_of_a_name_declared_twice_is_valid() {
    assert!(matches!(
        compile("struct Cursor(String)\nentity Cursor")
            .declarations
            .entity(EntityName("Cursor".to_string()).reference())
            .map(|entity| entity.shape()),
        Some(Shape::Payload(_))
    ));
}

#[test]
fn a_declaration_with_an_error_leaves_the_other_declarations_valid() {
    let validated = compile("struct A(Int)\nstruct B(Number)");
    assert_eq!(
        (
            validated
                .declarations
                .entity(EntityName("A".to_string()).reference())
                .is_some(),
            validated
                .declarations
                .entity(EntityName("B".to_string()).reference())
                .is_some()
        ),
        (false, true)
    );
}

#[test]
fn a_type_that_names_a_declaration_with_an_error_is_an_error() {
    assert_eq!(
        compiles("struct A(Int)\nstruct C(A)"),
        declaration_errors(vec![
            (
                0,
                type_error(wrapped_payload(), vec![], unknown_name("Int"))
            ),
            (
                1,
                type_error(wrapped_payload(), vec![], invalid_declaration("A"))
            ),
        ])
    );
}

#[test]
fn a_declaration_that_names_a_declaration_with_an_error_has_an_error_too() {
    assert_eq!(
        compiles("struct A(Int)\nstruct C(A)\nstruct D(Option<C>)"),
        declaration_errors(vec![
            (
                0,
                type_error(wrapped_payload(), vec![], unknown_name("Int"))
            ),
            (
                1,
                type_error(wrapped_payload(), vec![], invalid_declaration("A"))
            ),
            (
                2,
                type_error(wrapped_payload(), 0.wrap_vec(), invalid_declaration("C"))
            ),
        ])
    );
}

#[test]
fn a_type_that_names_an_invalid_name_is_an_error() {
    let declarations = item_declarations("struct B(A)");
    assert_eq!(
        validate_declarations(
            declarations.as_slice(),
            EntityName("A".to_string()).wrap_vec().as_slice()
        )
        .errors,
        declaration_errors(
            (
                0,
                type_error(wrapped_payload(), vec![], invalid_declaration("A"))
            )
                .wrap_vec()
        )
    );
}

#[test]
fn a_type_that_names_an_invalid_name_and_an_unknown_type_argument_has_both_errors() {
    let declarations = item_declarations("struct B(A<Missing>)");
    assert_eq!(
        validate_declarations(
            declarations.as_slice(),
            EntityName("A".to_string()).wrap_vec().as_slice()
        )
        .errors,
        declaration_errors(vec![
            (
                0,
                type_error(wrapped_payload(), vec![], invalid_declaration("A"))
            ),
            (
                0,
                type_error(wrapped_payload(), 0.wrap_vec(), unknown_name("Missing"))
            ),
        ])
    );
}

#[test]
fn an_invalid_name_that_is_a_built_in_type_has_no_effect() {
    let declarations = item_declarations("struct A(Option<Number>)\nstruct B(String)");
    assert_eq!(
        validate_declarations(
            declarations.as_slice(),
            &[
                EntityName("Option".to_string()),
                EntityName("String".to_string())
            ]
        )
        .errors,
        vec![]
    );
}

#[test]
fn a_declaration_of_an_invalid_name_is_a_redeclaration() {
    let declarations = item_declarations("struct A(Number)");
    assert_eq!(
        validate_declarations(
            declarations.as_slice(),
            EntityName("A".to_string()).wrap_vec().as_slice()
        )
        .errors,
        declaration_errors((0, DeclarationProblem::Redeclared).wrap_vec())
    );
}

fn invalid_declaration(name: &str) -> TypeProblem {
    TypeProblem::InvalidDeclaration(EntityName(name.to_string()))
}
