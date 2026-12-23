use super::{db_with_fixture, fixture_errors};
use crate::ValidationError;
use prelude::Postfix;

fn errors(declarations: &str, target: &str, arms: &str) -> Vec<(String, ValidationError)> {
    let db = db_with_fixture(format!(
        "{declarations} iso(`field String.choice to {target}`) iso(`field String.page {{ match choice {{ {arms} }} }}`)"
    ).as_str());
    fixture_errors(db.reference())
}

#[test]
fn each_uncovered_variant_is_reported_at_the_match_body() {
    let problems = errors("iso(`enum Mode { On, Off, Auto }`)", "Mode", "On => {}");
    assert_eq!(problems.len(), 2);
    for expected in ["Auto", "Off"] {
        assert!(problems.iter().any(|(span, error)| span == "{ On => {} }"
            && matches!(error, ValidationError::MissingMatchArm(name) if *name == expected)));
    }
}

#[test]
fn duplicate_and_unknown_arms_are_reported_even_with_a_wildcard() {
    let problems = errors(
        "",
        "Option<String>",
        "Some => {}, Some => {}, Other => {}, _ => {}",
    );
    assert!(matches!(problems.as_slice(), [
        (duplicate, ValidationError::DuplicateMatchArm(_)),
        (unknown, ValidationError::UnknownVariant(_))
    ] if duplicate == "Some" && unknown == "Other"));
}

#[test]
fn a_wildcard_must_come_last() {
    for arms in ["_ => {}, Some => {}", "_ => {}, _ => {}"] {
        assert!(matches!(errors("", "Option<String>", arms).as_slice(),
            [(span, ValidationError::WildcardMustBeLast)] if span == "_"));
    }
    assert!(matches!(
        errors("", "Option<String>", "_ => {}, _ => {}, Some => {}").as_slice(),
        [
            (_, ValidationError::WildcardMustBeLast),
            (_, ValidationError::WildcardMustBeLast)
        ]
    ));
    assert!(
        matches!(errors("", "Option<String>", "_ => {}, _ => { value }").as_slice(),
        [(_, ValidationError::WildcardMustBeLast), (span, ValidationError::UnitVariantSelection(_))] if span == "{ value }")
    );
}

#[test]
fn a_unit_arm_accepts_only_an_empty_selection() {
    for arms in [
        "None => { value }, Some => {}",
        "None => match {}, Some => {}",
        "_ => { value }",
    ] {
        assert!(matches!(errors("", "Option<String>", arms).as_slice(),
            [(_, ValidationError::UnitVariantSelection(variant))] if *variant == "None"));
    }
}

#[test]
fn a_nested_match_uses_the_substituted_payload_type() {
    let declarations = "iso(`field Number.amount`) iso(`field String.message`)";
    let target = "Option<Result<Number, String>>";
    let arms = "Some => match { Ok => { label: amount }, Err => { label: message } }, None => {}";
    assert!(errors(declarations, target, arms).is_empty());
    assert!(
        matches!(errors(declarations, target, "Some => match { Ok => { message }, Err => {} }, None => {}").as_slice(),
        [(span, ValidationError::ParentMismatch(mismatch))] if span == "message" && mismatch.record.to_string() == "Number")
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
        let problems = errors("iso(`struct Name(String)`)", target, arms)
            .into_iter()
            .map(|(span, error)| (span, error.to_string()))
            .collect::<Vec<_>>();
        assert_eq!(problems, [(reported.to_owned(), message.to_owned())]);
    }
}

#[test]
fn a_broken_arm_skips_coverage_but_leaves_other_arms_checkable() {
    assert!(
        matches!(errors("iso(`field Number.amount`)", "Option<String>", "5, Some => { amount }").as_slice(),
        [(span, ValidationError::ParentMismatch(_))] if span == "amount")
    );
}

#[test]
fn a_broken_variant_name_prevents_coverage_checks_but_preserves_known_payloads() {
    let problems = errors(
        "iso(`enum Mode { One(String), Two, 5 }`) iso(`field Number.amount`)",
        "Mode",
        "One => { amount }",
    );
    assert!(
        !problems
            .iter()
            .any(|(_, error)| matches!(error, ValidationError::MissingMatchArm(_)))
    );
    assert!(problems.iter().any(
        |(span, error)| span == "amount" && matches!(error, ValidationError::ParentMismatch(_))
    ));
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
    assert!(matches!(errors(
        "iso(`field String.describe`) iso(`field Number.describe`)",
        "Result<String, Number>",
        "_ => { describe }",
    ).as_slice(), [(name, ValidationError::ParentMismatch(_))] if name == "describe"));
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
    let wrong_types = fixture_errors(db.reference())
        .into_iter()
        .filter_map(|(span, error)| match error {
            ValidationError::VariableTypeMismatch(mismatch) => {
                assert_ne!(mismatch.variable_type, mismatch.expected);
                span.wrap_some()
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(wrong_types, ["first", "second"]);
}
