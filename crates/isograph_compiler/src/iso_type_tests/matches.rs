use super::{db_with_fixture, error, fixture_errors, related_starts};
use prelude::Postfix;

fn errors(declarations: &str, target: &str, arms: &str) -> Vec<(String, String)> {
    let db = db_with_fixture(format!(
        "{declarations} iso(`field String.choice to {target}`) iso(`field String.page => {{ match choice {{ {arms} }} }}`)"
    ).as_str());
    fixture_errors(db.reference())
}

#[test]
fn each_uncovered_variant_is_reported_at_the_match_body() {
    let problems = errors("iso(`enum Mode { On, Off, Auto }`)", "Mode", "On => {}");
    assert_eq!(problems.len(), 2);
    for missing in ["Auto", "Off"] {
        let message = format!("This match needs an arm for `{missing}`.");
        assert!(problems.contains(&error("{ On => {} }", message.as_str())));
    }
}

#[test]
fn duplicate_and_unknown_arms_are_reported_even_with_a_wildcard() {
    let problems = errors(
        "",
        "Option<String>",
        "Some => {}, Some => {}, Other => {}, _ => {}",
    );
    assert_eq!(
        problems,
        [
            error("Some", "This match already has an arm for `Some`."),
            error("Other", "`Option<String>` declares no variant `Other`."),
        ]
    );
}

#[test]
fn a_wildcard_must_come_last() {
    let not_last = || error("_", "The wildcard must be the last arm of the match.");
    for arms in ["_ => {}, Some => {}", "_ => {}, _ => {}"] {
        assert_eq!(errors("", "Option<String>", arms), [not_last()]);
    }
    assert_eq!(
        errors("", "Option<String>", "_ => {}, _ => {}, Some => {}"),
        [not_last(), not_last()]
    );
    assert_eq!(
        errors("", "Option<String>", "_ => {}, _ => { value }"),
        [
            not_last(),
            error("value", "Field `_.value` is not defined.")
        ]
    );
}

#[test]
fn a_wildcard_that_no_variant_is_left_for_is_an_error() {
    assert_eq!(
        errors("", "Option<String>", "None => {}, Some => {}, _ => {}"),
        [error("_", "No variant is left for this wildcard.")]
    );
}

#[test]
fn the_arm_of_a_variant_without_a_payload_selects_the_fields_of_unit() {
    assert_eq!(
        errors(
            "iso(`field Unit.EmptyState`)",
            "Option<String>",
            "None => { EmptyState, value }, Some => {}"
        ),
        [error("value", "Field `Unit.value` is not defined.")]
    );
}

#[test]
fn a_nested_match_uses_the_substituted_payload_type() {
    let declarations = "iso(`enum Either<T, E> { Ok(T), Err(E) }`) \
                        iso(`field Number.amount`) iso(`field String.message`)";
    let target = "Option<Either<Number, String>>";
    let arms = "Some => match { Ok => { label: amount }, Err => { label: message } }, None => {}";
    assert!(errors(declarations, target, arms).is_empty());
    assert_eq!(
        errors(
            declarations,
            target,
            "Some => match { Ok => { message }, Err => {} }, None => {}"
        ),
        [error("message", "Field `Number.message` is not defined.")]
    );
}

#[test]
fn an_empty_match_covers_an_enum_without_variants() {
    assert!(errors("", "Never", "").is_empty());
}

#[test]
fn a_match_on_a_type_without_variants_is_reported_on_what_it_matches() {
    for (target, arms, reported, message) in [
        (
            "Name",
            "",
            "choice",
            "`choice` has type `Name`, and `Name` is a struct, so it has no variants to match.",
        ),
        (
            "Option<Name>",
            "Some => match {}, None => {}",
            "Some",
            "The payload of `Some` has type `Name`, and `Name` is a struct, so it has no variants to match.",
        ),
        (
            "Option<Name>",
            "Some => {}, None => match {}",
            "None",
            "The payload of `None` has type `Unit`, and `Unit` is an opaque entity, so it has no variants to match.",
        ),
        (
            "Option<Name>",
            "None => {}, _ => match {}",
            "_",
            "The payload of `_` is treated as a type parameter, so it has no variants to match.",
        ),
    ] {
        assert_eq!(
            errors("iso(`struct Name(String)`)", target, arms),
            [error(reported, message)]
        );
    }
}

#[test]
fn a_broken_arm_skips_coverage_but_leaves_other_arms_checkable() {
    assert_eq!(
        errors(
            "iso(`field Number.amount`)",
            "Option<String>",
            "5, Some => { amount }"
        ),
        [error("amount", "Field `String.amount` is not defined.")]
    );
}

#[test]
fn a_broken_variant_name_prevents_coverage_checks_but_preserves_known_payloads() {
    let problems = errors(
        "iso(`enum Mode { One(String), Two, 5 }`) iso(`field Number.amount`)",
        "Mode",
        "One => { amount }",
    );
    assert_eq!(
        problems,
        [error("amount", "Field `String.amount` is not defined.")]
    );
}

#[test]
fn a_wildcard_requires_a_field_declared_on_every_type() {
    let either = "iso(`enum Either<T, E> { Ok(T), Err(E) }`)";
    for target in ["Either<String, Number>", "Option<String>"] {
        let declarations = format!("{either} iso(`field<T> T.describe`)");
        assert!(errors(declarations.as_str(), target, "_ => { describe }").is_empty());
    }
    assert_eq!(
        errors(
            format!("{either} iso(`field String.describe`) iso(`field Number.describe`)").as_str(),
            "Either<String, Number>",
            "_ => { describe }",
        ),
        [error("describe", "Field `_.describe` is not defined.")]
    );
}

#[test]
fn a_mistake_elsewhere_in_the_match_does_not_hide_one_in_the_wildcard() {
    let not_defined = error("nope", "Field `_.nope` is not defined.");
    for (declarations, target, arms) in [
        ("", "Option<String>", "5, _ => { nope }"),
        ("", "Option<String>", "_ => { nope }, Some => {}"),
        ("iso(`enum Broken { A, 5 }`)", "Broken", "_ => { nope }"),
    ] {
        assert!(errors(declarations, target, arms).contains(not_defined.reference()));
    }
}

#[test]
fn wildcard_payloads_do_not_shadow_declared_parameters() {
    let db = db_with_fixture(
        "iso(`field<T> T.accept(value: T)`) \
         iso(`field<T> T.wrap to Option<T>`) \
         iso(`field<T> T.page<T1>(first: T, second: T1) => { \
            match wrap { None => {}, _ => { \
              accept(first), match wrap { None => {}, _ => { accept(second) } } \
            } } \
         }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error(
                "first",
                "`T.accept` expects `_`, but `T.page` declares `first` as `T`."
            ),
            error(
                "second",
                "`T.accept` expects `_`, but `T.page` declares `second` as `T1`."
            )
        ]
    );
}

#[test]
fn a_field_that_is_not_an_enum_does_not_hide_a_mistake_in_the_arms() {
    let not_an_enum = error(
        "pet",
        "`pet` has type `Pet`, and `Pet` is an opaque entity, so it has no variants to match.",
    );
    for (arms, mistake) in [
        (
            "A => {}, A => {}",
            error("A", "This match already has an arm for `A`."),
        ),
        (
            "_ => {}, A => {}",
            error("_", "The wildcard must be the last arm of the match."),
        ),
    ] {
        let page = format!("iso(`field Root.page => {{ match pet {{ {arms} }} }}`)");
        let db = db_with_fixture(
            format!("iso(`entity Pet`) iso(`field Root.pet to Pet`) {page}").as_str(),
        );
        assert_eq!(
            fixture_errors(db.reference()),
            [mistake, not_an_enum.clone()]
        );
    }
}

#[test]
fn a_repeated_arm_is_an_error_below_each_field_that_is_defined() {
    let definitions = "iso(`field Root.n`) iso(`field Root.broken to Missing`) \
        iso(`field Root.g<T>(a: T) to Option<T>`)";
    for field in ["n", "broken", "g<Missing>(1)"] {
        let page =
            format!("iso(`field Root.page => {{ match {field} {{ A => {{}}, A => {{}} }} }}`)");
        let source = format!("{definitions} {page}");
        let db = db_with_fixture(source.as_str());
        let repeated = error("A", "This match already has an arm for `A`.");
        let errors = fixture_errors(db.reference());
        assert!(errors.contains(&repeated), "{field}: {errors:?}");
        let first = source.find("A =>").expect("the match has an arm for `A`");
        assert_eq!(related_starts(db.reference()), [first], "{field}");
    }
}
