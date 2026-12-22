use super::{db_with_fixture, fixture_errors};
use crate::ValidationError;
use prelude::Postfix;

fn errors(declarations: &str, target: &str, arms: &str) -> Vec<(String, ValidationError)> {
    let db = db_with_fixture(format!(
        "{declarations} iso(`field String.choice to {target}`) iso(`field String.page {{ match choice {{ {arms} }} }}`)"
    ).as_str());
    fixture_errors(db.reference())
        .into_iter()
        .filter(|(_, error)| !matches!(error, ValidationError::UnsupportedMatch))
        .collect()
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
fn an_empty_match_still_needs_an_enum_target() {
    assert!(errors("", "Never", "").is_empty());
    assert!(matches!(
        errors("", "Number", "").as_slice(),
        [(_, ValidationError::ExpectedEnum(_))]
    ));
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
