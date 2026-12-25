use super::{db_with_fixture, error, fixture_errors};
use prelude::Postfix;

fn errors(declarations: &str, target: &str, arms: &str) -> Vec<(String, String)> {
    let db = db_with_fixture(format!(
        "{declarations} iso(`field String.choice to {target}`) iso(`field String.page {{ match choice {{ {arms} }} }}`)"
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
            error(
                "{ value }",
                "`None` has no payload. Its selection set must be empty."
            )
        ]
    );
}

#[test]
fn a_unit_arm_accepts_only_an_empty_selection() {
    for (arms, selected) in [
        ("None => { value }, Some => {}", "{ value }"),
        ("None => match {}, Some => {}", "{}"),
        ("_ => { value }", "{ value }"),
    ] {
        assert_eq!(
            errors("", "Option<String>", arms),
            [error(
                selected,
                "`None` has no payload. Its selection set must be empty."
            )]
        );
    }
}

#[test]
fn a_nested_match_uses_the_substituted_payload_type() {
    let declarations = "iso(`field Number.amount`) iso(`field String.message`)";
    let target = "Option<Result<Number, String>>";
    let arms = "Some => match { Ok => { label: amount }, Err => { label: message } }, None => {}";
    assert!(errors(declarations, target, arms).is_empty());
    assert_eq!(
        errors(
            declarations,
            target,
            "Some => match { Ok => { message }, Err => {} }, None => {}"
        ),
        [error(
            "message",
            "`message` is on `String`, and this record's type is `Number`."
        )]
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
        [error(
            "amount",
            "`amount` is on `Number`, and this record's type is `String`."
        )]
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
        [error(
            "amount",
            "`amount` is on `Number`, and this record's type is `String`."
        )]
    );
}

#[test]
fn a_wildcard_requires_a_field_declared_on_every_type() {
    assert!(
        errors(
            "iso(`field<T> T.describe`)",
            "Result<String, Number>",
            "_ => { describe }"
        )
        .is_empty()
    );
    assert_eq!(
        errors(
            "iso(`field String.describe`) iso(`field Number.describe`)",
            "Result<String, Number>",
            "_ => { describe }",
        ),
        [error(
            "describe",
            "`describe` is on `String` and `Number`, and this record's type is `the wildcard payload`."
        )]
    );
}

#[test]
fn an_explicit_unit_arm_leaves_only_payloads_for_the_wildcard() {
    assert!(
        errors(
            "iso(`field<T> T.describe`)",
            "Option<String>",
            "None => {}, _ => { describe }",
        )
        .is_empty()
    );
}

#[test]
fn wildcard_payloads_do_not_shadow_declared_parameters() {
    let db = db_with_fixture(
        "iso(`field<T> T.accept(value: T)`) \
         iso(`field<T> T.wrap to Option<T>`) \
         iso(`field<T> T.page<T1>(first: T, second: T1) { \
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
                "`T.accept` expects `the wildcard payload`, but `T.page` declares `first` as `T`."
            ),
            error(
                "second",
                "`T.accept` expects `the wildcard payload`, but `T.page` declares `second` as `T1`."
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
        let page = format!("iso(`field Root.page {{ match pet {{ {arms} }} }}`)");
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
        let page = format!("iso(`field Root.page {{ match {field} {{ A => {{}}, A => {{}} }} }}`)");
        let db = db_with_fixture(format!("{definitions} {page}").as_str());
        let repeated = error("A", "This match already has an arm for `A`.");
        let errors = fixture_errors(db.reference());
        assert!(errors.contains(&repeated), "{field}: {errors:?}");
    }
}
