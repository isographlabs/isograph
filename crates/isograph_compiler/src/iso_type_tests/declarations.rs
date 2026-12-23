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

/// The text at the span of each error of the project.
fn mistakes(text: &str) -> Vec<&str> {
    crate::compiler_errors_in_file(db_with_fixture(text).reference(), CLIENT, fixture_path())
        .as_ref()
        .expect("the fixture supplies a source file")
        .iter()
        .map(|error| &text[error.location.0.as_usize_range()])
        .collect()
}

#[test]
fn a_mistake_in_a_declaration_is_reported_only_where_it_is_written() {
    for (declaration, mistake) in [
        ("enum TermEnd { Elected, 5 }", "5"),
        ("enum TermEnd { Elected, Elected }", "Elected"),
        ("enum TermEnd { Elected, Died(Missing) }", "Missing"),
        ("enum TermEnd<T, T> { Elected }", "T"),
        ("enum TermEnd {} Elected", "Elected"),
        ("entity TermEnd { Elected }", "{ Elected }"),
    ] {
        let text = format!(
            "iso(`{declaration}`) iso(`struct Term {{ end: TermEnd }}`) \
             iso(`field TermEnd.label`) iso(`field Root.term to Term`) \
             iso(`field Root.end(end: TermEnd) to TermEnd`) \
             iso(`field Root.page {{ term, end(TermEnd.Elected) {{ as Elected {{}} }} }}`) \
             iso(`loadable Root.page`)"
        );
        assert_eq!(mistakes(text.as_str()), [mistake], "{declaration}");
    }
}

#[test]
fn a_use_of_a_type_is_not_checked_against_a_header_with_a_mistake() {
    for (declaration, mistake) in [
        ("struct Box<T, T>(T)", "T"),
        ("struct Box<5>(Number)", "5"),
        ("struct Box(Number)<T>", "<T>"),
        ("struct Box with<T>(T)", "with"),
        ("struct Box(Number", "("),
    ] {
        let text = format!("iso(`{declaration}`) iso(`field String.p to Box<String>`)");
        assert_eq!(mistakes(text.as_str()), [mistake], "{declaration}");
    }
}

#[test]
fn a_selection_is_not_checked_against_a_header_with_a_mistake() {
    for (field, selection, mistake) in [
        ("e(a: Number, a: String)", "e(1, \"a\")", "a"),
        (
            "e(a: Number b: Boolean, c: String)",
            "e(1, true, \"c\")",
            "b",
        ),
        ("e(a: Number,, b: String)", "e(1, true, \"c\")", ","),
        ("e(5, b: String)", "e(1, \"b\")", "5"),
        ("e(true: Number)", "e", "true"),
        ("e extra(a: Number)", "e(1)", "extra"),
        ("e<T(a: T) to T", "e<String>(\"a\") { e }", "<"),
        ("e to String { ", "e(1)", "{"),
        ("e extra to String", "e { e }", "extra"),
        ("e<T>(a: Number)", "e(1)", "T"),
        ("e<T, T>(a: T)", "e<String>(\"a\")", "T"),
        ("e<5>(a: Number)", "e<String>(1)", "5"),
        ("e<Number>(a: Number)", "e<String>(1)", "Number"),
        ("e<Root>(a: Root)", "e<String>(1)", "Root"),
        (
            "e<Number>(a: Number) to Number",
            "e<String>(1) { n }",
            "Number",
        ),
    ] {
        let text = format!(
            "iso(`field Number.n`) iso(`field String.{field}`) iso(`field String.page {{ {selection} }}`)"
        );
        assert_eq!(mistakes(text.as_str()), [mistake], "{field}");
    }
}

#[test]
fn a_payload_that_did_not_parse_is_not_reported_at_a_selection_of_its_variant() {
    for body in [
        "{ end { as Died { n } } }",
        "{ match end { Died => { n } } }",
    ] {
        let text = format!(
            "iso(`enum TermEnd {{ Died of(Number) }}`) iso(`field Number.n`) \
             iso(`field String.end to TermEnd`) iso(`field String.page {body}`)"
        );
        assert_eq!(mistakes(text.as_str()), ["of"], "{body}");
    }
}

#[test]
fn a_variant_with_two_definitions_is_not_checked_against_the_second() {
    let text = "iso(`enum E { Off of(Number), Off }`) iso(`field String.e(value: E)`) \
                iso(`field String.page { e(E.Off(1)) }`)";
    assert_eq!(mistakes(text), ["of", "Off"]);
}

#[test]
fn text_that_cannot_be_a_part_of_a_type_does_not_hide_a_mistake_at_a_use() {
    for (text, expected) in [
        (
            "iso(`enum E { On 5 }`) iso(`field String.e(value: E)`) \
             iso(`field String.page { e(E.On(1)) }`)",
            ["5", "E.On(1)"],
        ),
        (
            "iso(`struct R { a: Number b: Number }`) iso(`field String.e(value: R)`) \
             iso(`field String.page { e(R { a: true }) }`)",
            ["b", "true"],
        ),
        (
            "iso(`entity Mode, extra`) iso(`field String.e(value: Mode)`) \
             iso(`field String.page { e(Mode.On) }`)",
            [",", "Mode.On"],
        ),
    ] {
        assert_eq!(mistakes(text), expected, "{text}");
    }
}

#[test]
fn a_type_is_not_known_when_the_text_after_it_did_not_parse() {
    let text = "iso(`struct R { a: Number extra }`) iso(`field String.r(value: R)`) \
                iso(`field String.page { r(R { a: \"text\" }) }`)";
    assert_eq!(mistakes(text), ["extra"]);
}

#[test]
fn a_body_is_checked_against_the_arguments_that_are_known() {
    for (declaration, expected) in [
        (
            "String.page(a: Number b: Boolean) { e(b) }",
            ["b"].as_slice(),
        ),
        ("String.page(b Number) { e(b) }", &["Number"]),
        ("String.page(a: Array<Number, b: Boolean) { e(b) }", &["<"]),
        (
            "String.page(a: Number b: Boolean, c: Number) { e(b) }",
            &["b"],
        ),
        ("String.page(a: Number b: Boolean) { e(x) }", &["b", "x"]),
        ("String.page(a: Number 5) { e(x) }", &["5", "x"]),
        ("String.page(a: Array<Number) { e(x) }", &["<", "x"]),
        ("String.page(5, a: Boolean) { e(x) }", &["5", "x"]),
        (
            "String.page(a: Number, b: Boolean c: String) { e(a) }",
            &["c", "a"],
        ),
        ("String.page(a: Number, a: Boolean) { e(a) }", &["a", "a"]),
        (
            "String.page(a: Boolean) { e(a) }`) iso(`field String.page { e(a) }",
            &["page", "a"],
        ),
    ] {
        let text = format!("iso(`field String.e(value: Boolean)`) iso(`field {declaration}`)");
        assert_eq!(mistakes(text.as_str()), expected, "{declaration}");
    }
}

#[test]
fn a_mistake_in_a_declaration_does_not_hide_a_field_that_selects_itself() {
    for (page, mistake) in [
        (
            "page(mode: Mode) { card }`) iso(`entity Mode { On }",
            "{ On }",
        ),
        ("page(a: Number, a: Number) { card }", "a"),
        ("page(a: Boolean, a: Number) { e(a), card }", "a"),
    ] {
        let text = format!(
            "iso(`field Root.{page}`) iso(`field Root.e(value: Boolean)`) \
             iso(`field Root.card {{ card }}`) iso(`loadable Root.page`)"
        );
        assert_eq!(mistakes(text.as_str()), [mistake, "card"], "{page}");
    }
}

#[test]
fn a_mistake_in_a_header_does_not_hide_an_independent_mistake_in_a_selection() {
    for (field, selection, expected) in [
        (
            "e(a: Number, a: String)",
            "e(x, y)",
            ["a", "x", "y"].as_slice(),
        ),
        (
            "e(a: Missing, b: Number)",
            "e(x, true, 1)",
            &["Missing", "1", "x", "true"],
        ),
        (
            "e(a: Number, a: Number) to String",
            "e(1, 2) { x }",
            &["a", "x"],
        ),
        ("e<T>(a: Number) to String", "e(1) { x }", &["T", "x"]),
        (
            "e<T>(a: T, a: T) to T",
            "e<String>(1, 2) { x }",
            &["a", "x"],
        ),
    ] {
        let text =
            format!("iso(`field String.{field}`) iso(`field String.page {{ {selection} }}`)");
        assert_eq!(mistakes(text.as_str()), expected, "{field}");
    }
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
    assert_eq!(
        fixture_errors(db.reference()),
        ("Int".to_owned(), unknown("Int")).wrap_vec()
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
fn an_error_in_a_cycle_is_reported_once() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A, Number)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Number".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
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
        entity_validity(db.reference(), CLIENT, name("Account")).dereference(),
        NameProblem::InvalidDeclaration(name("Account")).wrap_err()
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
        "iso(`loadable Missing<>.x`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(
            fixture_errors(db.reference()),
            ("Missing".to_owned(), unknown("Missing")).wrap_vec(),
            "{source}"
        );
    }
}
