use super::{FIXTURE, db_with, db_with_fixture, fixture_errors};
use crate::test_profile::CLIENT;
use crate::{
    DuplicateDefinitionError, ReaderSelectionItem, ValidationError, anonymous_field, loadable_text,
};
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
    assert!(errors.iter().any(
        |(span, error)| span == "@bad" && matches!(error, ValidationError::UnknownDirective(_))
    ));
}

#[test]
fn an_unknown_directive_names_what_it_stands_on() {
    for (literal, target) in [
        ("entity User @bad", "`entity` declarations"),
        ("field String.page @bad", "`field` declarations"),
        ("fn() => name @bad", "`fn` declarations"),
        ("field String.page { name @bad }", "Selections"),
    ] {
        let fields = "iso(`field String.name`) iso(`field Root.name`)";
        let db = db_with_fixture(format!("{fields} iso(`{literal}`)").as_str());
        let errors = fixture_errors(db.reference())
            .into_iter()
            .map(|(text, error)| (text, error.to_string()))
            .collect::<Vec<_>>();
        let message = format!("{target} do not accept the directive `@bad`.");
        assert_eq!(errors, [("@bad".to_owned(), message)]);
    }
}

#[test]
fn a_variant_requires_an_enum_parent() {
    for (declaration, field, message) in [
        (
            "struct Name(String)",
            "field Name",
            "`Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "struct Range { from: Number }",
            "field Range",
            "`Range` is a struct, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field User",
            "`User` is an opaque entity, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field Array<User>",
            "`Array<User>` is a list, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field<T> T",
            "`T` is a type parameter, so it has no variant `Some`.",
        ),
    ] {
        let db = db_with_fixture(
            format!("iso(`{declaration}`) iso(`{field}.page {{ when Some {{}} }}`)").as_str(),
        );
        let problems = fixture_errors(db.reference())
            .into_iter()
            .map(|(span, error)| (span, error.to_string()))
            .collect::<Vec<_>>();
        assert_eq!(problems, [("Some".to_owned(), message.to_owned())]);
    }
}

#[test]
fn an_enum_error_says_which_field_or_payload_has_the_type() {
    for (target, body, message) in [
        (
            "Name",
            "renamed: choice { when Some {} }",
            "`choice` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "User",
            "choice { when Some {} }",
            "`choice` has type `User`, and `User` is an opaque entity, so it has no variant `Some`.",
        ),
        (
            "Array<User>",
            "choice { when Some {} }",
            "`choice` has type `Array<User>`, and `Array<User>` is a list, so it has no variant `Some`.",
        ),
        (
            "T",
            "choice { when Some {} }",
            "`choice` has type `T`, and `T` is a type parameter, so it has no variant `Some`.",
        ),
        (
            "Result<Name, T>",
            "choice { when Ok { when Some {} } }",
            "The payload of `Ok` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "Result<Name, T>",
            "match choice { Ok => { when Some {} }, Err => {} }",
            "The payload of `Ok` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "Result<Name, T>",
            "match choice { _ => { when Some {} } }",
            "The payload of `_` is treated as a type parameter, so it has no variant `Some`.",
        ),
        (
            "Result<Name, T>",
            "match choice { _ => { itself { when Some {} } } }",
            "`itself` has the type of the payload of `_`, which is treated as a type parameter, so it has no variant `Some`.",
        ),
    ] {
        let db = db_with_fixture(
            format!(
                "iso(`struct Name(String)`) iso(`entity User`) iso(`field<T> T.itself to T`) \
                 iso(`field<T> T.choice to {target}`) iso(`field<T> T.page {{ {body} }}`)"
            )
            .as_str(),
        );
        let problems = fixture_errors(db.reference())
            .into_iter()
            .map(|(span, error)| (span, error.to_string()))
            .collect::<Vec<_>>();
        assert_eq!(problems, [("Some".to_owned(), message.to_owned())]);
    }
}

#[test]
fn an_unknown_variant_is_reported_on_the_name_even_with_an_alias() {
    let db = db_with_fixture("iso(`field Option<String>.page { absent: when Empty {} }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::UnknownVariant(_))] if name == "Empty"));
}

#[test]
fn an_incomplete_enum_cannot_rule_out_a_variant() {
    let db = db_with_fixture("iso(`enum Mode { 5 }`) iso(`field Mode.page { when Off {} }`)");
    assert!(fixture_errors(db.reference()).is_empty());
}

#[test]
fn result_ok_rejects_a_field_of_the_error_type() {
    let db = db_with_fixture(
        "iso(`entity User`) iso(`entity Error`) iso(`field Error.message`) \
         iso(`field Result<User, Error>.page { when Ok { message } }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::ParentMismatch(child))]
            if name == "message" && child.record.to_string() == "User"));
}

#[test]
fn a_unit_variant_rejects_children_at_the_selection_set() {
    let db = db_with_fixture("iso(`field Option<String>.page { when None { name } }`)");
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(nested, ValidationError::UnitVariantSelection(_))] if nested == "{ name }"));
}

#[test]
fn a_variant_and_a_field_share_the_response_namespace() {
    let db = db_with_fixture(
        "iso(`field Option<String>.name`) iso(`field Option<String>.page { Some: name, when Some {} }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(),
        [(name, ValidationError::DuplicateResponseName(_))] if name == "Some"));
}

#[test]
fn each_set_reports_its_duplicates_before_checks_on_its_selections() {
    let db = db_with_fixture(
        "iso(`field String.name`) iso(`field Option<String>.page {
            outer: when Some @first { outer: name, inner: name, 1, inner: name @second }
            outer: when None {}
        }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(), [
        (outer, ValidationError::DuplicateResponseName(_)),
        (first, ValidationError::UnknownDirective(_)),
        (inner, ValidationError::DuplicateResponseName(_)),
        (second, ValidationError::UnknownDirective(_)),
    ] if outer == "outer" && first == "@first" && inner == "inner" && second == "@second"));
}

#[test]
fn a_distinct_variant_alias_frees_the_variant_name_for_a_field() {
    let db = db_with_fixture(
        "iso(`field Option<String>.name`) iso(`field Option<String>.page { Some: name, item: when Some {} }`)",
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
         iso(`field Array<String>.first to String`) \
         iso(`field String.length`) \
         iso(`field Root.strings to Array<String>`) \
         iso(`field Root.page { strings { first { length } } }`)",
    );
    assert!(matches!(
        fixture_errors(db.reference()).as_slice(),
        [(
            _,
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(_))
        )]
    ));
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
fn loadable_type_arguments_put_the_inferred_types_first() {
    let literal = r#"fn() => get<String>("key")"#;
    let db = db_with_fixture(format!("iso(`field<T> T.get<U>(key: U)`) iso(`{literal}`)").as_str());
    let field = anonymous_field(db.reference(), CLIENT, loadable_text(literal))
        .as_ref()
        .expect("the loadable supplies both type arguments");
    let ReaderSelectionItem::Field(selection) = field.selection.as_ref() else {
        panic!("the fixture selects a field")
    };
    assert!(
        selection
            .type_arguments
            .iter()
            .map(IsoType::to_string)
            .eq(["Root", "String"])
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
fn a_duplicate_argument_reports_its_own_type_error_and_takes_a_value() {
    let db = db_with_fixture(
        "iso(`field String.use(n: Number, n: Missing)`) iso(`field String.page { use(1, 2) }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(), [
        (name, ValidationError::DuplicateArgumentDefinition(_)),
        (ty, ValidationError::UnknownEntity(_)),
    ] if name == "n" && ty == "Missing"));
}

#[test]
fn a_field_that_is_defined_again_checks_its_selections_with_its_own_arguments() {
    let db = db_with_fixture(
        "iso(`field Root.take(n: Number)`) iso(`field Root.page(x: Number)`) iso(`field Root.page(y: Number) { a: take(y), b: take(x) }`)",
    );
    assert!(matches!(fixture_errors(db.reference()).as_slice(), [
        (name, ValidationError::DuplicateDefinition(_)),
        (variable, ValidationError::UndeclaredVariable(_)),
    ] if name == "page" && variable == "x"));
}

#[test]
fn a_selection_is_an_error_unless_a_field_with_a_broken_parent_can_match_the_record() {
    for (fields, expected) in [
        (
            "iso(`field Missing.name`)",
            "Field `Pet<String>.name` is not defined."
                .to_owned()
                .wrap_some(),
        ),
        (
            "iso(`field Missing.name`) iso(`field User.name`)",
            "`name` is on `User`, and this record's type is `Pet<String>`."
                .to_owned()
                .wrap_some(),
        ),
        (
            "iso(`field User.name`) iso(`field<T> Pet<T, Strin>.name`)",
            None,
        ),
        (
            "iso(`field User.name`) iso(`field<T> T<String>.name`)",
            None,
        ),
    ] {
        let declarations = format!("iso(`entity Pet<T>`) iso(`entity User`) {fields}");
        let page = "iso(`field Pet<String>.page { name }`)";
        let db = db_with(&[("src/fields.ts", declarations.as_str()), (FIXTURE, page)]);
        assert_eq!(
            fixture_errors(db.reference())
                .into_iter()
                .map(|(_, error)| error.to_string())
                .collect::<Vec<_>>(),
            expected.into_iter().collect::<Vec<_>>(),
            "{fields}"
        );
    }
}
