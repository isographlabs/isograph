use super::{FIXTURE, db_with, error, fixture_errors};
use prelude::Postfix;

fn literal_errors(literal: &str) -> Vec<(String, String)> {
    let source = format!("iso(`{literal}`)");
    let db = db_with(&[
        (
            "src/fields.ts",
            "iso(`struct Id(String)`) iso(`field Root.e(n: Number)`)",
        ),
        (FIXTURE, source.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn an_undeclared_variable_is_an_error_where_the_selection_has_another_error() {
    let undeclared = || error("x", "Undeclared variable `x` in `Root.page`.");
    let unknown_field = || error("missing", "Field `Root.missing` is not defined.");
    for (selection, expected) in [
        ("missing(x)", vec![undeclared(), unknown_field()]),
        ("missing { e(x) }", vec![undeclared(), unknown_field()]),
        (
            "match missing { A => { e(x) } }",
            vec![undeclared(), unknown_field()],
        ),
        (
            "e(Id(x))",
            vec![
                undeclared(),
                error("Id", "A value of `Id` does not fit `Number`."),
            ],
        ),
        (
            "e([x])",
            vec![
                undeclared(),
                error("[x]", "A value of type `Array` does not fit `Number`."),
            ],
        ),
        (
            "e(1, x)",
            vec![
                undeclared(),
                error("x", "Too many arguments for `Root.e`. Expected 1, got 2."),
            ],
        ),
    ] {
        assert_eq!(
            literal_errors(format!("field Root.page {{ {selection} }}").as_str()),
            expected,
            "{selection}"
        );
    }
}

#[test]
fn an_undeclared_variable_is_an_error_where_the_parent_type_is_unknown() {
    assert_eq!(
        literal_errors("field Missing.page { e(x) }"),
        [
            error("Missing", "Entity `Missing` is not defined."),
            error("x", "Undeclared variable `x` in `Missing.page`."),
        ]
    );
}

#[test]
fn a_variable_can_name_a_parameter_of_each_declaration_around_it() {
    assert_eq!(
        literal_errors("field Root.page(a: Number) { missing { f: fn(b: Number) => e(a, b, c) } }"),
        [
            error("c", "Undeclared variable `c` in `Root.page`."),
            error("missing", "Field `Root.missing` is not defined."),
        ]
    );
}

#[test]
fn a_parameter_that_did_not_parse_can_have_the_name_of_any_variable() {
    assert_eq!(literal_errors("field Root.page(a) { e(x) }"), []);
}

#[test]
fn a_parameter_next_to_one_that_did_not_parse_has_its_type() {
    assert_eq!(
        literal_errors("field Root.page(b, a: String) { e(a) }"),
        [error(
            "a",
            "`Root.e` expects `Number`, but `Root.page` declares `a` as `String`."
        )]
    );
}

#[test]
fn a_use_below_an_unknown_field_is_a_use_of_the_parameter() {
    assert_eq!(
        literal_errors("fn(a: Number, b: Number) => missing(a) { e(b) }"),
        [error("missing", "Field `Root.missing` is not defined.")]
    );
}

#[test]
fn a_variable_in_an_argument_of_a_directive_has_only_the_error_of_the_directive() {
    assert_eq!(
        literal_errors("field Root.page @disposable(x)"),
        [error(
            "x",
            "Too many arguments for `@disposable`. Expected 0, got 1."
        )]
    );
}
