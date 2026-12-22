use common_lang_types::EntityName;
use intern::string_key::Intern;
use iso_types::TypeArgumentCountError;
use prelude::Postfix;

use super::{db_with_fixture, fixture_errors, fixture_path};
use crate::test_profile::{CLIENT, db_with};
use crate::{
    FileDiagnostic, FileSpan, iso_literal_parse_errors_in_file,
    iso_literal_validation_errors_in_file,
};
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};
use span::Span;

fn name(text: &str) -> EntityName {
    text.intern().to()
}

fn unknown(text: &str) -> ValidationError {
    ValidationError::UnknownEntity(UnknownEntityError(name(text)))
}

fn invalid(text: &str) -> ValidationError {
    ValidationError::InvalidDeclaration(name(text))
}

#[test]
fn type_and_variant_names_must_start_with_an_uppercase_letter() {
    use ValidationError::{EntityNameInitial, VariantNameInitial};

    let db = db_with_fixture(
        "iso(`entity person`) iso(`struct _Id(String)`) iso(`enum status { _, ready, Done }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("person".to_owned(), EntityNameInitial(name("person"))),
            ("_Id".to_owned(), EntityNameInitial(name("_Id"))),
            ("status".to_owned(), EntityNameInitial(name("status"))),
            ("_".to_owned(), VariantNameInitial("_".intern().to())),
            (
                "ready".to_owned(),
                VariantNameInitial("ready".intern().to())
            ),
        ]
    );
}

#[test]
fn a_standalone_enum_reports_the_variant_name_even_with_a_malformed_sibling() {
    let path = "src/types.iso".intern().to();
    let text = "enum Status { Broken extra, _ }";
    let db = db_with(&[("src/types.iso", text)]);
    let errors = iso_literal_validation_errors_in_file(db.reference(), CLIENT, path)
        .as_ref()
        .expect("the fixture includes src/types.iso");
    assert!(matches!(errors.as_slice(), [error]
        if error.message == ValidationError::VariantNameInitial("_".intern().to())
            && &text[error.location.0.as_usize_range()] == "_"));
}

#[test]
fn lowercase_and_underscore_initials_remain_valid_outside_type_and_variant_names() {
    let db = db_with_fixture(
        "iso(`struct Box<t> { _value: t }`) iso(`field String._format(value: Number)`) \
         iso(`field String.label(_n: Number) { _result: _format(_n) }`)",
    );
    assert_eq!(
        crate::compiler_errors_in_file(db.reference(), CLIENT, fixture_path()).as_deref(),
        [].as_slice().wrap_some(),
    );
}

#[test]
fn wrappers_of_primitives_a_declared_entity_and_an_empty_enum_compile() {
    let db = db_with_fixture(
        "iso(`struct Cursor(String)`) iso(`struct Score(Number)`) \
         iso(`struct Flag(Boolean)`) iso(`struct UserId(Clock)`) iso(`entity Clock`) \
         iso(`struct Empty(Never)`)",
    );
    assert_eq!(fixture_errors(db.reference()), vec![]);
}

#[test]
fn a_bare_generic_type_has_the_wrong_argument_count() {
    let db = db_with_fixture("iso(`struct A(Array)`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        (
            "Array".to_owned(),
            ValidationError::TypeArgumentCount(TypeArgumentCountError {
                entity: name("Array"),
                declared: 1,
                passed: 0
            })
        )
            .wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "Wrong number of type arguments: `Array` takes 1, and this type passes 0."
    );
}

#[test]
fn a_wrapper_with_no_types_reports_the_empty_parentheses() {
    let db = db_with_fixture("iso(`struct Cursor()`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        ("()".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "A payload in parentheses holds exactly one type, as in `(String)`."
    );
}

#[test]
fn a_wrapper_checks_each_type_even_when_the_count_is_wrong() {
    let db = db_with_fixture("iso(`struct Pair(Number, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("Missing".to_owned(), ValidationError::WrappedTypeCount),
            ("Missing".to_owned(), unknown("Missing")),
        ]
    );
}

#[test]
fn an_unparsed_slot_suppresses_the_count_but_other_types_still_resolve() {
    let db = db_with_fixture("iso(`struct Pair(5, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_malformed_payload_defines_an_invalid_entity_without_a_count_error() {
    for source in [
        "iso(`struct Cursor(5)`)",
        "iso(`struct Cursor(String String)`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(fixture_errors(db.reference()), vec![]);
        assert_eq!(
            entity_validity(db.reference(), CLIENT, name("Cursor")),
            NameProblem::InvalidDeclaration(name("Cursor"))
                .wrap_err()
                .reference()
        );
    }
}

#[test]
fn an_error_invalidates_only_the_wrappers_that_reach_it() {
    let db = db_with_fixture(
        "iso(`struct A(Int)`) iso(`struct B(A)`) iso(`struct C(B)`) iso(`struct D(Number)`)",
    );
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        vec![
            ("Int".to_owned(), unknown("Int")),
            ("A".to_owned(), invalid("A")),
            ("B".to_owned(), invalid("B")),
        ]
    );
    assert_eq!(
        errors[1].1.to_string(),
        "The declaration of `A` has an error."
    );
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("C")),
        NameProblem::InvalidDeclaration(name("C"))
            .wrap_err()
            .reference()
    );
    assert!(entity_validity(db.reference(), CLIENT, name("D")).is_ok());
}

#[test]
fn recursive_wrappers_are_valid() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A)`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_validity(db.reference(), CLIENT, name("A")).is_ok());
}

#[test]
fn an_error_in_a_cycle_is_not_reported_back_to_its_source() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A, Number)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("B".to_owned(), invalid("B")),
            ("Number".to_owned(), ValidationError::WrappedTypeCount),
        ]
    );
}

#[test]
fn a_field_can_target_never() {
    let db = db_with_fixture("iso(`field String.empty to Never`)");
    assert!(fixture_errors(db.reference()).is_empty());
}

#[test]
fn a_field_on_an_array_needs_the_element_type() {
    let db = db_with_fixture("iso(`field<T> Array<T>.size`) iso(`field Array.size`)");
    let error = ValidationError::TypeArgumentCount(TypeArgumentCountError {
        entity: name("Array"),
        declared: 1,
        passed: 0,
    });
    assert_eq!(
        fixture_errors(db.reference()),
        ("Array".to_owned(), error).wrap_vec()
    );
}

#[test]
fn every_later_occurrence_of_a_record_key_is_a_duplicate() {
    let text = "iso(`struct User { kind: String extra, kind: Number, kind: Boolean }`)";
    let db = db_with_fixture(text);
    let duplicate = |member: &str| {
        let start = text.find(member).expect("the fixture includes this member");
        FileDiagnostic::new(
            ValidationError::DuplicateRecordKey("kind".intern().to()),
            FileSpan(Span::from_usize(start, start + "kind".len())),
        )
    };
    assert_eq!(
        iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path()).as_deref(),
        [duplicate("kind: Number"), duplicate("kind: Boolean")]
            .as_slice()
            .wrap_some()
    );
}

#[test]
fn a_malformed_key_leaves_later_types_available_for_validation() {
    let db = db_with_fixture("iso(`struct User { name, age: Missing }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_failed_record_slot_invalidates_its_dependents() {
    let db =
        db_with_fixture("iso(`struct User { name, age: Number }`) iso(`struct Account(User)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("User".to_owned(), invalid("User")).wrap_vec()
    );
}

#[test]
fn trailing_syntax_does_not_invalidate_an_entity_used_by_another_declaration() {
    let db = db_with_fixture("iso(`entity User extra`) iso(`struct Account(User)`)");
    assert_eq!(
        iso_literal_parse_errors_in_file(db.reference(), CLIENT, fixture_path())
            .as_ref()
            .expect("the fixture supplies a source file")
            .len(),
        1
    );
    assert!(fixture_errors(db.reference()).is_empty());
}

#[test]
fn a_record_depends_on_the_declarations_of_its_member_types() {
    let db = db_with_fixture("iso(`struct Age(Missing)`) iso(`struct User { age: Age }`)");
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("User")).dereference(),
        NameProblem::InvalidDeclaration(name("User")).wrap_err()
    );
}

#[test]
fn a_recursive_variant_may_name_its_own_enum() {
    let db = db_with_fixture("iso(`enum Expr { Lit(Number), Neg(Expr) }`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_validity(db.reference(), CLIENT, name("Expr")).is_ok());
}

#[test]
fn a_variant_payload_needs_exactly_one_type() {
    let db = db_with_fixture("iso(`enum Shape { Pair(Number, String), Empty() }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("String".to_owned(), ValidationError::WrappedTypeCount),
            ("()".to_owned(), ValidationError::WrappedTypeCount)
        ]
    );
}

#[test]
fn a_failed_payload_leaves_other_variants_available_for_validation() {
    let db = db_with_fixture("iso(`enum Shape { Pair(5), Other(Missing) }`)");
    assert_eq!(
        iso_literal_parse_errors_in_file(db.reference(), CLIENT, fixture_path())
            .as_ref()
            .expect("the fixture supplies a source file")
            .len(),
        1
    );
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_malformed_variant_or_payload_invalidates_the_enum() {
    let validity = [
        "iso(`enum Size { 5 }`)",
        "iso(`enum Size { Compact Full }`)",
        "iso(`enum Size { Pair(5) }`)",
    ]
    .map(|source| {
        let db = db_with_fixture(source);
        entity_validity(db.reference(), CLIENT, name("Size")).dereference()
    });
    assert_eq!(
        validity,
        [NameProblem::InvalidDeclaration(name("Size")).wrap_err(); 3]
    );
}

#[test]
fn an_enum_depends_on_the_declarations_of_its_payload_types() {
    let db = db_with_fixture("iso(`struct Age(Missing)`) iso(`enum Filter { Older(Age) }`)");
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("Filter")),
        NameProblem::InvalidDeclaration(name("Filter"))
            .wrap_err()
            .reference()
    );
}

#[test]
fn a_bare_option_in_a_variant_needs_a_type_argument() {
    let db = db_with_fixture("iso(`enum Shape { Some(Option) }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        (
            "Option".to_owned(),
            ValidationError::TypeArgumentCount(TypeArgumentCountError {
                entity: name("Option"),
                declared: 1,
                passed: 0,
            })
        )
            .wrap_vec()
    );
}

#[test]
fn an_unparsed_type_argument_list_still_leaves_the_name_to_check() {
    for source in [
        "iso(`struct Box(Missing<>)`)",
        "iso(`struct Box(Array<Missing<> extra, 5>)`)",
        "iso(`field String.x(a: Missing<> extra)`)",
        "iso(`field String.use<T> to T`) iso(`field String.page { use<Missing<> extra, 5> }`)",
        "iso(`field String.x(a: Missing<>)`)",
        "iso(`field String.x<T>(a: T<>, b: Missing<5>)`)",
        "iso(`field Missing<>.x`)",
        "iso(`field String.x to Array<Missing<>>`)",
        "iso(`entrypoint Missing<>.x`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(
            fixture_errors(db.reference()),
            ("Missing".to_owned(), unknown("Missing")).wrap_vec(),
            "{source}"
        );
    }
}
