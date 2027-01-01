use common_lang_types::{Diagnostic, EntityName};
use intern::string_key::Intern;
use prelude::Postfix;

use super::{db_with_fixture, error, fixture_errors, fixture_path};
use crate::entity_host_shape;
use crate::test_profile::{CLIENT, db_with, source_path};
use crate::{FileSpan, iso_literal_parse_errors_in_file, iso_literal_validation_errors_in_file};
use span::Span;

fn name(text: &str) -> EntityName {
    text.intern().to()
}

fn unknown(text: &str) -> (String, String) {
    error(text, format!("Entity `{text}` is not defined.").as_str())
}

fn wrong_payload_length(span: &str) -> (String, String) {
    error(
        span,
        "A payload in parentheses holds exactly one type, as in `(String)`.",
    )
}

fn mistakes(text: &str) -> Vec<&str> {
    crate::compiler_errors_in_file(db_with_fixture(text).reference(), CLIENT, fixture_path())
        .as_ref()
        .expect("the fixture supplies a source file")
        .as_ref()
        .expect("the file has a text")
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
    ] {
        let text = format!(
            "iso(`{declaration}`) iso(`struct Term {{ end: TermEnd }}`) \
             iso(`field TermEnd.label`) iso(`field Root.term to Term`) \
             iso(`field Root.end(end: TermEnd) to TermEnd`) \
             iso(`field Root.page => {{ term, end(TermEnd.Elected) {{ when Elected {{}} }} }}`) \
             iso(`fn() => page`)"
        );
        assert_eq!(mistakes(text.as_str()), [mistake], "{declaration}");
    }
}

#[test]
fn each_rule_of_unwrappable_has_an_error() {
    for (declaration, span, message) in [
        (
            "enum Access<T, E> @unwrappable { Denied(String), Granted(T) }",
            "@unwrappable",
            "Expected one type parameter, found 2.",
        ),
        (
            "enum Access<T> @unwrappable { Denied, Expired, Granted(T) }",
            "@unwrappable",
            "Expected two variants, found 3.",
        ),
        (
            "enum Access<T> @unwrappable { Denied, Granted(String) }",
            "@unwrappable",
            "Expected one variant with the payload `T`, found 0.",
        ),
        (
            "enum Access<T> @unwrappable { Denied(T), Granted(T) }",
            "@unwrappable",
            "Expected one variant with the payload `T`, found 2.",
        ),
        (
            "enum Access<T> @unwrappable { Denied(Option<T>), Granted(T) }",
            "Denied",
            "Expected a type without `T`, found `Option<T>`.",
        ),
    ] {
        let db = db_with_fixture(format!("iso(`{declaration}`)").as_str());
        assert_eq!(fixture_errors(db.reference()), [error(span, message)]);
    }
}

#[test]
fn a_declaration_with_another_error_has_no_error_of_unwrappable() {
    assert_eq!(
        mistakes("iso(`enum Access<T> @unwrappable { Denied, Granted(U) }`)"),
        ["U"]
    );
}

#[test]
fn the_rules_of_unwrappable_do_not_count_a_variant_that_did_not_parse() {
    assert_eq!(
        mistakes("iso(`enum Access<T> @unwrappable { 5, Granted(T) }`)"),
        ["5"]
    );
}

#[test]
fn a_key_after_an_unclosed_bracket_is_not_reported_as_undeclared() {
    assert_eq!(
        mistakes(
            "iso(`struct Range { from: Array<Number\n until: Number }`) \
             iso(`field Root.set(range: Range)`) \
             iso(`field Root.page => { set(Range { until: 1 }) }`)"
        ),
        ["<"]
    );
}

#[test]
fn a_name_that_can_be_in_text_that_did_not_parse_is_not_reported_as_missing() {
    for (text, mistake) in [
        (
            "iso(`struct P { a: Number b: Number }`) iso(`field Root.set(p: P)`) \
             iso(`field Root.page => { set(P { a: 1, b: 2 }) }`)",
            "b",
        ),
        (
            "iso(`struct P { a: Number, b: Number }`) iso(`field Root.set(p: P)`) \
             iso(`field Root.page => { set(P { a: 1 b: 2 }) }`)",
            "b",
        ),
        (
            "iso(`enum E { A B }`) iso(`field Root.set(e: E)`) \
             iso(`field Root.page => { set(E.B) }`)",
            "B",
        ),
        (
            "iso(`enum E { A, B }`) iso(`field Root.e to E`) \
             iso(`field Root.page => { match e { A => {} B => {} } }`)",
            "B",
        ),
        (
            "iso(`field Root.take(n: Number, m: Number)`) iso(`field Root.page => { take(1 2) }`)",
            "2",
        ),
        (
            "iso(`field Root.take(n: Number)`) \
             iso(`field Root.page(n: Number m: Number) => { take(n), other: take(m) }`)",
            "m",
        ),
    ] {
        assert_eq!(mistakes(text), [mistake], "{text}");
    }
}

#[test]
fn an_argument_for_a_parameter_that_did_not_parse_is_not_one_too_many() {
    assert_eq!(
        mistakes(
            "iso(`field Root.take(n: Number m: Number)`) iso(`field Root.page => { take(1, 2) }`)"
        ),
        ["m"]
    );
}

#[test]
fn the_number_of_arguments_in_an_unclosed_bracket_is_not_reported_as_wrong() {
    for arguments in ["(1", "(1\n 2\n 3"] {
        let text = format!(
            "iso(`field Root.take(n: Number, m: Number)`) \
             iso(`field Root.page => {{ take{arguments} }}`)"
        );
        assert_eq!(mistakes(text.as_str()), ["("], "{arguments}");
    }
}

#[test]
fn a_parameter_that_did_not_parse_does_not_hide_the_others() {
    for (text, expected) in [
        (
            "iso(`field Root.f(a: String, 5, c: String)`) iso(`field Root.page => { f }`)",
            ["5", "f"],
        ),
        (
            "iso(`field Root.f(a: String, 5, c: String)`) iso(`field Root.page => { f(1, 2, 3) }`)",
            ["5", "1"],
        ),
        (
            "iso(`field Root.f(s: String)`) iso(`field Root.page(5, a: Number) => { f(a) }`)",
            ["5", "a"],
        ),
        (
            "iso(`field Root.f(5)`) iso(`field Root.page => { f(Missing { }) }`)",
            ["5", "Missing"],
        ),
    ] {
        assert_eq!(mistakes(text), expected, "{text}");
    }
}

#[test]
fn an_argument_after_text_that_did_not_parse_is_not_compared_with_a_parameter() {
    assert_eq!(
        mistakes(
            "iso(`field Root.f(a: String, b: Number, c: String)`) \
             iso(`field Root.page => { f(\"a\" 1, \"x\") }`)"
        ),
        ["1"]
    );
}

#[test]
fn a_type_argument_that_can_be_in_text_that_did_not_parse_is_not_counted() {
    for (text, expected) in [
        (
            "iso(`struct Pair<A 5>(A)`) iso(`field Root.p to Pair<String, Number>`)",
            ["5"].as_slice(),
        ),
        (
            "iso(`struct Pair<A, B>(A)`) iso(`field Root.p to Pair<String 5>`)",
            &["5"],
        ),
        (
            "iso(`struct Pair<A, B 5>(A)`) iso(`field Root.p to Pair<String>`)",
            &["5", "Pair<String>"],
        ),
        (
            "iso(`field Root.f<A 5>(a: A)`) iso(`field Root.p => { f<String, Number>(\"a\") }`)",
            &["5"],
        ),
        (
            "iso(`field Root.f<A, B>(a: A, b: B)`) iso(`field Root.p => { f<String 5>(\"a\", 1) }`)",
            &["5"],
        ),
    ] {
        assert_eq!(mistakes(text), expected, "{text}");
    }
}

#[test]
fn a_type_parameter_that_can_be_in_text_that_did_not_parse_is_not_reported_as_unused() {
    for (field, mistake) in [
        ("field Root.a<T>(x T)", "T"),
        ("field Root.a<T>(x: Number y: T)", "y"),
        ("field Root.a<T>(x: Array<: T>)", ":"),
        ("field Root.a<T> to : T", ":"),
        ("field Root.a<T> to Array<: T>", ":"),
        ("field<T> Array<: T>.a", ":"),
    ] {
        assert_eq!(
            mistakes(format!("iso(`{field}`)").as_str()),
            [mistake],
            "{field}"
        );
    }
}

#[test]
fn a_parameter_or_an_argument_after_a_stray_comma_has_no_known_position() {
    for (parameters, arguments) in [
        ("(, b: Number)", "(\"a\", 1)"),
        ("(a: String, b: Number)", "(\"a\",, \"b\", 1)"),
    ] {
        let text =
            format!("iso(`field Root.f{parameters}`) iso(`field Root.page => {{ f{arguments} }}`)");
        assert_eq!(mistakes(text.as_str()), [","], "{parameters} {arguments}");
    }
}

#[test]
fn a_second_definition_of_an_entity_is_checked_and_a_use_of_the_entity_has_no_error() {
    let db = db_with_fixture(
        "iso(`struct User { a: Number }`) iso(`struct User { b: Missing }`) \
         iso(`field Root.user to User`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("User", "Entity `User` is defined more than once."),
            unknown("Missing"),
        ]
    );
}

#[test]
fn a_use_of_a_type_is_not_checked_against_type_parameters_that_did_not_parse() {
    assert_eq!(
        mistakes("iso(`struct Box<5>(Number)`) iso(`field String.p to Box<String>`)"),
        ["5"]
    );
}

#[test]
fn a_selection_is_not_checked_against_a_part_of_a_header_that_did_not_parse() {
    for (field, selection, mistake) in [
        ("e(5, b: String)", "e(1, \"b\")", "5"),
        ("e<T(a: T) to T", "e<String>(\"a\") { e }", "<"),
        ("e<5>(a: Number)", "e<String>(1)", "5"),
        ("e(a: Number extra)", "e(\"x\")", "extra"),
    ] {
        let text =
            format!("iso(`field String.{field}`) iso(`field String.page => {{ {selection} }}`)");
        assert_eq!(mistakes(text.as_str()), [mistake], "{field}");
    }
}

#[test]
fn a_mistake_in_a_header_does_not_hide_an_independent_mistake_in_a_selection() {
    for (field, selection, expected) in [
        (
            "e(a: Number, a: String)",
            "e(x, \"b\")",
            ["a", "x"].as_slice(),
        ),
        (
            "e(a: Missing, b: Number)",
            "e(x, true, 1)",
            &["Missing", "x", "1", "true"],
        ),
        ("e<T>(a: Number) to String", "e(1) { x }", &["T", "e"]),
        (
            "e<T>(a: T, a: T) to T",
            "e<String>(\"a\", \"b\") { x }",
            &["a", "x"],
        ),
        ("e extra(a: Number)", "e(1)", &["extra", "1"]),
        ("e extra to String", "e { e }", &["extra", "{ e }"]),
    ] {
        let text =
            format!("iso(`field String.{field}`) iso(`field String.page => {{ {selection} }}`)");
        assert_eq!(mistakes(text.as_str()), expected, "{field}");
    }
}

#[test]
fn a_type_parameter_after_field_is_in_the_parent() {
    assert_eq!(
        fixture_errors(db_with_fixture("iso(`field<T> Root.a`)").reference()),
        [error(
            "T",
            "The type parameter `T` is declared after `field` and is not in the parent."
        )]
    );
}

#[test]
fn type_and_variant_names_must_start_with_an_uppercase_letter() {
    let invalid = |kind: &str, name: &str| {
        let message = format!("The {kind} name `{name}` must start with an uppercase letter.");
        error(name, message.as_str())
    };
    let db = db_with_fixture(
        "iso(`entity person`) iso(`struct _Id(String)`) iso(`enum status { _, ready, Done }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            invalid("type", "person"),
            invalid("type", "_Id"),
            invalid("type", "status"),
            invalid("variant", "_"),
            invalid("variant", "ready"),
        ]
    );
}

#[test]
fn type_parameter_names_must_start_with_an_uppercase_letter() {
    for (name, declaration) in [
        ("_", "entity A<_>"),
        ("item", "entity A<item>"),
        ("item", "field<item> item.b"),
        ("item", "field Root.b<item>(x: item) => { a<item>(x) }"),
        ("item", "fn<item>(x: item) => a<item>(x)"),
    ] {
        let db =
            db_with_fixture(format!("iso(`field<T> T.a<U>(x: U)`) iso(`{declaration}`)").as_str());
        let message =
            format!("The type parameter name `{name}` must start with an uppercase letter.");
        assert_eq!(
            fixture_errors(db.reference()),
            [error(name, message.as_str())],
            "{declaration}"
        );
    }
}

#[test]
fn a_standalone_enum_reports_the_variant_name_even_with_a_malformed_sibling() {
    let path = source_path("src/types.iso");
    let text = "enum Status { Broken extra, _ }";
    let db = db_with(&[("src/types.iso", text)]);
    let errors = iso_literal_validation_errors_in_file(db.reference(), CLIENT, path)
        .as_ref()
        .expect("the fixture includes src/types.iso");
    assert!(matches!(errors.as_slice(), [error]
        if error.message == "The variant name `_` must start with an uppercase letter."
            && &text[error.location.0.as_usize_range()] == "_"));
}

#[test]
fn names_of_keys_fields_and_variables_may_start_with_a_lowercase_letter_or_an_underscore() {
    let db = db_with_fixture(
        "iso(`struct Box<T> { _value: T }`) iso(`field String._format(value: Number)`) \
         iso(`field String.label(_n: Number) => { _result: _format(_n) }`)",
    );
    assert_eq!(
        crate::compiler_errors_in_file(db.reference(), CLIENT, fixture_path()),
        &Vec::new().wrap_ok().wrap_some(),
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
fn a_wrapper_checks_each_type_even_when_the_count_is_wrong() {
    let db = db_with_fixture("iso(`struct Pair(Number, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![wrong_payload_length("Missing"), unknown("Missing"),]
    );
}

#[test]
fn an_unparsed_slot_suppresses_the_count_but_other_types_still_resolve() {
    let db = db_with_fixture("iso(`struct Pair(5, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        unknown("Missing").wrap_vec()
    );
}

#[test]
fn a_malformed_payload_defines_an_invalid_entity_without_a_count_error() {
    let db = db_with_fixture("iso(`struct Cursor(5)`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert_eq!(
        entity_host_shape(db.reference(), CLIENT, name("Cursor")),
        Diagnostic::new("The declaration of `Cursor` has an error.", None).wrap_err()
    );
}

#[test]
fn a_mistake_in_a_type_leaves_the_types_that_name_it_available() {
    let db = db_with_fixture("iso(`struct A(Int)`) iso(`struct B(A)`)");
    assert_eq!(fixture_errors(db.reference()), unknown("Int").wrap_vec());
    assert!(entity_host_shape(db.reference(), CLIENT, name("A")).is_err());
    assert!(entity_host_shape(db.reference(), CLIENT, name("B")).is_ok());
}

#[test]
fn an_error_in_a_cycle_is_reported_once() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A, Number)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        wrong_payload_length("Number").wrap_vec()
    );
}

#[test]
fn every_later_occurrence_of_a_record_key_is_a_duplicate() {
    let text = "iso(`struct User { kind: String extra, kind: Number, kind: Boolean }`)";
    let db = db_with_fixture(text);
    let duplicate = |member: &str| {
        let start = text.find(member).expect("the fixture includes this member");
        (
            "This record declares the key `kind` more than once.".to_owned(),
            FileSpan(Span::from_usize(start, start + "kind".len())),
        )
    };
    assert_eq!(
        iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path())
            .as_ref()
            .expect("the fixture supplies a source file")
            .iter()
            .map(|error| (error.message.to_string(), error.location))
            .collect::<Vec<_>>(),
        [duplicate("kind: Number"), duplicate("kind: Boolean")]
    );
}

#[test]
fn a_malformed_key_leaves_later_types_available_for_validation() {
    let db = db_with_fixture("iso(`struct User { name, age: Missing }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        unknown("Missing").wrap_vec()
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
fn a_recursive_variant_may_name_its_own_enum() {
    let db = db_with_fixture("iso(`enum Expr { Lit(Number), Neg(Expr) }`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_host_shape(db.reference(), CLIENT, name("Expr")).is_ok());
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
        unknown("Missing").wrap_vec()
    );
}

#[test]
fn a_malformed_variant_or_payload_invalidates_the_enum() {
    for source in ["iso(`enum Size { 5 }`)", "iso(`enum Size { Pair(5) }`)"] {
        let db = db_with_fixture(source);
        assert_eq!(
            entity_host_shape(db.reference(), CLIENT, name("Size")),
            Diagnostic::new("The declaration of `Size` has an error.", None).wrap_err()
        );
    }
}

#[test]
fn an_unparsed_type_argument_list_still_leaves_the_name_to_check() {
    for source in [
        "iso(`struct Box(Missing<>)`)",
        "iso(`struct Box(Array<Missing<> extra, 5>)`)",
        "iso(`field String.x(a: Missing<> extra)`)",
        "iso(`field String.use<T> to T`) iso(`field String.page => { use<Missing<> extra, 5> }`)",
        "iso(`field String.x(a: Missing<>)`)",
        "iso(`field String.x<T>(a: T<>, b: Missing<5>)`)",
        "iso(`field Missing<>.x`)",
        "iso(`field String.x to Array<Missing<>>`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(
            fixture_errors(db.reference()),
            unknown("Missing").wrap_vec(),
            "{source}"
        );
    }
}

#[test]
fn only_a_record_key_accepts_an_id() {
    for (source, target) in [
        ("iso(`entity User @id`)", "`entity` declarations"),
        ("iso(`struct Name(String) @id`)", "`struct` declarations"),
        ("iso(`struct User @id {}`)", "`struct` declarations"),
        ("iso(`enum Size @id {}`)", "`enum` declarations"),
        ("iso(`field Root.user @id`)", "`field` declarations"),
        (
            "iso(`field Root.a`) iso(`field Root.b => { a @id }`)",
            "Selections",
        ),
        (
            "iso(`field Root.a`) iso(`fn() => a @id`)",
            "`fn` declarations",
        ),
    ] {
        let db = db_with_fixture(source);
        assert_eq!(
            fixture_errors(db.reference()),
            error(
                "@id",
                format!("{target} do not accept the directive `@id`.").as_str()
            )
            .wrap_vec(),
            "{source}"
        );
    }
}

#[test]
fn a_mistake_in_the_directives_of_a_key_leaves_the_struct_its_shape() {
    let shape_of = |directives: &str| {
        let source =
            format!("iso(`struct User {{ id: String {directives}, name: String {directives} }}`)");
        let db = db_with_fixture(source.as_str());
        entity_host_shape(db.reference(), CLIENT, name("User"))
    };
    let plain = shape_of("");
    assert!(plain.is_ok());
    for directives in ["@id", "@id(1)", "@id @id", "@foo", "@"] {
        assert_eq!(shape_of(directives), plain, "{directives}");
    }
}
