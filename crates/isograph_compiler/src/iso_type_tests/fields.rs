use super::{db_with_fixture, fixture_errors};
use crate::test_profile::CLIENT;
use crate::{DuplicateDefinitionError, ValidationError, entrypoint_keys, field_parent};
use iso_types::{CommonRecord, IsoType};
use prelude::Postfix;

#[test]
fn each_match_arm_checks_its_own_aliases_and_directives() {
    let db = db_with_fixture(
        "iso(`field String.page { match missing { A => match { B => { x, x } }, _ => { x @bad } } }`)",
    );
    let errors = fixture_errors(db.reference());
    assert!(
        errors.iter().any(|(span, error)| span == "x"
            && matches!(error, ValidationError::DuplicateResponseName(_)))
    );
    assert!(
        errors.iter().any(
            |(span, error)| span == "@bad" && matches!(error, ValidationError::DirectiveSet(_))
        )
    );
}

#[test]
fn a_variant_requires_an_enum_parent() {
    let db = db_with_fixture("iso(`field String.page { as Some {} }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::ExpectedEnum(_))] if name == "Some"));
}

#[test]
fn an_unknown_variant_is_reported_on_the_name_even_with_an_alias() {
    let db = db_with_fixture("iso(`field Option<String>.page { absent: as Empty {} }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::UnknownVariant(_))] if name == "Empty"));
}

#[test]
fn an_incomplete_enum_cannot_rule_out_a_variant() {
    let db = db_with_fixture("iso(`enum Mode { 5 }`) iso(`field Mode.page { as Off {} }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(_, ValidationError::InvalidDeclaration(_)), (name, ValidationError::InvalidDeclaration(_))]
            if name == "Off"));
}

#[test]
fn result_ok_rejects_a_field_of_the_error_type() {
    let db = db_with_fixture(
        "iso(`entity User`) iso(`entity Error`) iso(`field Error.message`) \
         iso(`field Result<User, Error>.page { as Ok { message } }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::ParentMismatch(child))]
            if name == "message" && child.record.to_string() == "User"));
}

#[test]
fn a_unit_variant_rejects_children_at_the_selection_set() {
    let db = db_with_fixture("iso(`field Option<String>.page { as None { name } }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(nested, ValidationError::UnitVariantSelection(_))] if nested == "{ name }"));
}

#[test]
fn a_variant_and_a_field_share_the_response_namespace() {
    let db = db_with_fixture(
        "iso(`field Option<String>.name`) iso(`field Option<String>.page { Some: name, as Some {} }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::DuplicateResponseName(_))] if name == "Some"));
}

#[test]
fn each_set_reports_its_duplicates_before_checks_on_its_selections() {
    let db = db_with_fixture(
        "iso(`field String.name`) iso(`field Option<String>.page {
            outer: as Some @first { outer: name, inner: name, 1, inner: name @second }
            outer: as None {}
        }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(), [
        (outer, ValidationError::DuplicateResponseName(_)),
        (first, ValidationError::DirectiveSet(_)),
        (inner, ValidationError::DuplicateResponseName(_)),
        (second, ValidationError::DirectiveSet(_)),
    ] if outer == "outer" && first == "@first" && inner == "inner" && second == "@second"));
}

#[test]
fn a_distinct_variant_alias_frees_the_variant_name_for_a_field() {
    let db = db_with_fixture(
        "iso(`field Option<String>.name`) iso(`field Option<String>.page { Some: name, item: as Some {} }`)",
    );
    assert_eq!(fixture_errors(db.reference()), vec![]);
}

#[test]
fn only_a_partial_overlap_reports_a_common_record() {
    let db = db_with_fixture(
        "iso(`field<T> Result<T, String>.value`) \
         iso(`field<U> Result<U, String>.value`) \
         iso(`field<U> Result<Number, U>.value`)",
    );
    let errors = fixture_errors(db.reference());
    let [
        (_, ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(duplicate))),
        (_, ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(overlap))),
    ] = errors.as_slice()
    else {
        panic!("expected one duplicate and one overlap, got {errors:?}");
    };
    assert_eq!(duplicate.record, None);
    assert!(matches!(
        overlap.record.as_ref(),
        Some(CommonRecord::Exact(record)) if record.to_string() == "Result<Number, String>"
    ));
}

#[test]
fn a_rejected_overlap_does_not_hide_a_later_disjoint_field() {
    let db = db_with_fixture(
        "iso(`field Array<Number>.first`) \
         iso(`field<T> Array<T>.first`) \
         iso(`field Array<String>.first`) \
         iso(`entrypoint Array<String>.first`)",
    );
    let errors = fixture_errors(db.reference());
    assert!(matches!(
        errors.as_slice(),
        [(
            _,
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(_))
        )]
    ));
    let entry = entrypoint_keys(db.reference(), CLIENT)
        .checked()
        .expect("the entrypoint has no errors")
        .first()
        .expect("the fixture declares an entrypoint");
    assert_eq!(
        field_parent(db.reference(), CLIENT, entry.field),
        IsoType::Entity(entry.record.clone()).wrap_ok().reference()
    );
}

#[test]
fn a_field_parameter_is_out_of_scope_in_the_parent() {
    let db = db_with_fixture("iso(`field Array<Option<T>>.use<T>(value: T)`)");
    assert!(matches!(
        fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::UnknownEntity(_))] if name == "T"
    ));
}

#[test]
fn a_field_parameter_cannot_shadow_a_parent_parameter() {
    let db = db_with_fixture("iso(`field<T> Array<T>.use<T>(value: T)`)");
    assert!(matches!(
        fixture_errors(db.reference()).as_slice(),
        [(_, ValidationError::DuplicateTypeParameter(_))]
    ));
}

#[test]
fn a_selection_checks_its_argument_and_resolves_children_with_the_substituted_target() {
    let db = db_with_fixture(
        "iso(`field<T> Array<T>.get<U>(key: U) to T`) \
         iso(`field Array<Number>.page { get<String>(1) { missing } }`)",
    );
    let errors = fixture_errors(db.reference());
    assert!(matches!(
        errors.as_slice(),
        [(text, ValidationError::LiteralMismatch(argument)), (_, ValidationError::UnknownSelectable(child))]
            if text == "1" && argument.expected.to_string() == "String" && child.record.to_string() == "Number"
    ));
}

#[test]
fn entrypoint_type_arguments_put_the_inferred_types_first() {
    let db = db_with_fixture(
        "iso(`field<T> Array<T>.get<U>(key: U) to T`) \
         iso(`entrypoint Array<Number>.get<String>`)",
    );
    let entries = entrypoint_keys(db.reference(), CLIENT)
        .checked()
        .expect("the entrypoint supplies both type arguments");
    let entry = entries.first().expect("the fixture contains an entrypoint");
    assert_eq!(entry.record.to_string(), "Array<Number>");
    assert!(
        entry
            .type_arguments
            .iter()
            .map(IsoType::to_string)
            .eq(["Number", "String"])
    );
}

#[test]
fn a_selection_does_not_infer_type_arguments_from_values() {
    let db =
        db_with_fixture("iso(`field String.use<T>(value: T)`) iso(`field String.page { use(1) }`)");
    assert!(matches!(
        fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::SelectionTypeArgumentCount(error))]
            if name == "use" && error.declared == 1 && error.passed == 0
    ));
}

#[test]
fn a_duplicate_argument_reports_its_own_type_error_without_changing_the_first_definition() {
    let db = db_with_fixture(
        "iso(`field String.use(n: Number, n: Missing)`) iso(`field String.page { use(1) }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(), [
        (name, ValidationError::DuplicateArgumentDefinition(_)),
        (ty, ValidationError::UnknownEntity(_)),
    ] if name == "n" && ty == "Missing"));
}
