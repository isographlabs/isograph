use iso_types::{
    ArgumentCountMismatch, DeclaredTypeError, EntityName, PayloadPosition, RecordKey, TypeError,
    TypePosition, TypeProblem, VariantName,
};
use prelude::Postfix;

use super::*;

/// `Ok` when `source` compiles.
fn compiles(source: &str) -> Result<(), CompileError> {
    compile(source).map(drop)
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
    assert_eq!(compiles(""), ().wrap_ok());
}

#[test]
fn an_opaque_entity_compiles() {
    assert_eq!(compiles("entity Clock"), ().wrap_ok());
}

#[test]
fn an_opaque_entity_with_a_type_parameter_compiles() {
    assert_eq!(compiles("entity Handle<T>"), ().wrap_ok());
}

#[test]
fn a_wrapper_compiles() {
    assert_eq!(compiles("struct Cursor(String)"), ().wrap_ok());
}

#[test]
fn a_record_compiles() {
    assert_eq!(
        compiles("struct Range { from: Number, to: Number }"),
        ().wrap_ok()
    );
}

#[test]
fn a_record_without_keys_compiles() {
    assert_eq!(compiles("struct Empty {}"), ().wrap_ok());
}

#[test]
fn a_generic_wrapper_compiles() {
    assert_eq!(compiles("struct Box<T>(T)"), ().wrap_ok());
}

#[test]
fn a_generic_record_compiles() {
    assert_eq!(
        compiles("struct Cursor(String)\nstruct Page<T> { items: Array<T>, next: Option<Cursor> }"),
        ().wrap_ok()
    );
}

#[test]
fn a_struct_with_an_unused_type_parameter_compiles() {
    assert_eq!(compiles("struct Id<T>(String)"), ().wrap_ok());
}

#[test]
fn an_enum_of_unit_variants_compiles() {
    assert_eq!(compiles("enum Size { Compact, Full }"), ().wrap_ok());
}

#[test]
fn an_enum_with_unit_and_wrapper_variants_compiles() {
    assert_eq!(
        compiles("struct Range { from: Number, to: Number }\nenum Filter { All, Between(Range) }"),
        ().wrap_ok()
    );
}

#[test]
fn a_generic_enum_compiles() {
    assert_eq!(
        compiles("enum Either<A, B> { Left(A), Right(B) }"),
        ().wrap_ok()
    );
}

#[test]
fn an_enum_with_an_unused_type_parameter_compiles() {
    assert_eq!(compiles("enum Tagged<T> { Only }"), ().wrap_ok());
}

#[test]
fn an_enum_of_one_variant_compiles() {
    assert_eq!(compiles("enum Single { Only }"), ().wrap_ok());
}

#[test]
fn an_enum_without_variants_compiles() {
    assert_eq!(compiles("enum Void {}"), ().wrap_ok());
}

#[test]
fn every_built_in_type_compiles_as_a_record_key() {
    assert_eq!(
        compiles(
            "struct All { a: String, b: Boolean, c: Number, d: Array<Number>, e: Option<Number>, f: Result<Number, String>, g: Never }"
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_record_that_reaches_itself_compiles() {
    assert_eq!(
        compiles("struct Path { parent: Option<Path> }"),
        ().wrap_ok()
    );
}

#[test]
fn an_enum_that_reaches_itself_through_a_record_compiles() {
    assert_eq!(
        compiles(
            "enum Expr { Lit(Number), Neg(Expr), Add(Sum) }\nstruct Sum { left: Expr, right: Expr }"
        ),
        ().wrap_ok()
    );
}

#[test]
fn a_generic_enum_that_reaches_itself_with_another_type_argument_compiles() {
    assert_eq!(
        compiles("enum Nested<T> { Leaf(T), Deeper(Nested<Array<T>>) }"),
        ().wrap_ok()
    );
}

#[test]
fn nested_built_in_types_compile() {
    assert_eq!(
        compiles("struct Lookup<T> { found: Result<Option<T>, String> }"),
        ().wrap_ok()
    );
}

#[test]
fn a_declaration_may_refer_to_a_later_declaration() {
    assert_eq!(compiles("struct A(B)\nstruct B(Number)"), ().wrap_ok());
}

#[test]
fn two_enums_may_declare_variants_of_the_same_name() {
    assert_eq!(
        compiles("enum Size { Compact, Full }\nenum Density { Compact, Sparse }"),
        ().wrap_ok()
    );
}

#[test]
fn a_variant_may_have_the_name_of_an_entity() {
    assert_eq!(
        compiles("enum Size { Compact, Full }\nstruct Compact(Number)"),
        ().wrap_ok()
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
