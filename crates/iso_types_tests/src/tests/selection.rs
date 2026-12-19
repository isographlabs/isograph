use iso_types::{
    ArgumentError, ArgumentListError, EntityName, FieldName, LiteralMismatch, NameMismatch,
    Parameter, ParentMismatch, ResolvedSelection, Selection, SelectionArgumentCountMismatch,
    SelectionError, TypeArgumentCountMismatch, ValueError, ValueProblem, VariableMismatch,
    VariableName,
};
use prelude::Postfix;

use super::*;

const PRESIDENT: usize = 0;
const PRINT_ID: usize = 1;
const CONTAINS: usize = 2;
const SUM: usize = 3;
const DESCRIBE: usize = 4;
const AS_OK: usize = 5;
const IS_OK: usize = 6;
const VALUE: usize = 7;
const FIRST: usize = 8;
const IS_SOME: usize = 9;
const IDENTITY: usize = 10;
const AFTER: usize = 11;
const EITHER: usize = 12;
const FIRST_PAGE: usize = 13;
const GALLERY: usize = 14;
const SUMMARY: usize = 15;
const PAIRS: usize = 16;
const AFTER_RANGE: usize = 17;
const OPTIONAL: usize = 18;
const INTS: usize = 19;
const UPPERCASE: usize = 25;

/// The fields of the selection examples. A field that a test names is at the
/// index of its constant.
const FIELDS: &[&str] = &[
    "field Root.president(number: Number) to President",
    "field Root.printId<T>(id: Id<T>)",
    "field<T> Page<T>.contains(item: T)",
    "field Page<Number>.sum",
    "field<T> T.describe",
    "field<T> T.asOk<E> to Result<T, E>",
    "field<T, E> Result<T, E>.isOk",
    "field<T> Result<T, Never>.value to T",
    "field<T> Page<T>.first to Option<T>",
    "field<T> Option<T>.isSome",
    "field<T> T.identity to T",
    "field Option<Cursor>.after",
    "field<T> Result<T, T>.either",
    "field Root.firstPage to Page<Number>",
    "field Root.Gallery(user: Id<User>, post: Id<Post>)",
    "field<T> Page<T>.Summary(item: T)",
    "field<A, B> Result<A, B>.Pairs",
    "field Option<Range>.after",
    "field<A> Option<A>.F",
    "field Root.ints to Page<Number>",
    "field Root.names to Page<String>",
    "field Root.maybe to Option<Cursor>",
    "field Root.ranged to Option<Range>",
    "field Root.pairs to Result<Number, Number>",
    "field Root.mixed to Result<Number, String>",
    "field String.uppercase to String",
    "field Root.greeting to String",
];

/// Calls `test` with the declarations, the fields and the scope of the
/// field at `enclosing`.
fn in_field<T>(enclosing: usize, test: impl FnOnce(&Declarations, &Fields, &Scope) -> T) -> T {
    let declarations = compiled(DECLARATIONS);
    let fields = valid_fields(declarations.reference(), FIELDS);
    let scope = fields
        .field(enclosing)
        .expect("each constant is the index of a field")
        .scope();
    test(
        declarations.reference(),
        fields.reference(),
        scope.reference(),
    )
}

fn selection(name: &str, type_arguments: &[&str], arguments: &[&str]) -> Selection {
    Selection {
        field: FieldName(name.to_string()),
        type_arguments: type_arguments.iter().copied().map(written).collect(),
        arguments: arguments.iter().copied().map(value).collect(),
    }
}

/// The resolution of a selection, and the errors of its arguments when it
/// resolves.
type Selected = (
    Result<ResolvedSelection, NonEmpty<SelectionError>>,
    Vec<ArgumentListError>,
);

/// The resolution of `selection` on a record of type `record`, and the
/// errors of its arguments against the parameters of that resolution.
fn resolve_and_check(
    declarations: &Declarations,
    fields: &Fields,
    scope: &Scope,
    record: &IsoType,
    selection: &Selection,
) -> Selected {
    let resolution = fields.resolve_selection(declarations, scope, record, selection);
    let argument_errors = resolution
        .as_ref()
        .map(|resolved| {
            declarations.check_arguments(
                scope,
                resolved.parameters.as_slice(),
                selection.arguments.as_slice(),
            )
        })
        .unwrap_or_default();
    (resolution, argument_errors)
}

/// `resolve_and_check` on a record of type `record`, in the selection set of
/// the field at `enclosing`.
fn select(enclosing: usize, record: &str, selection: Selection) -> Selected {
    in_field(enclosing, |declarations, fields, scope| {
        resolve_and_check(
            declarations,
            fields,
            scope,
            resolved_in(declarations, scope, record).reference(),
            selection.reference(),
        )
    })
}

/// `resolve_and_check` in the selection set of `Root.Gallery`, on the record
/// under a selection of `outer` without arguments on `Root`.
fn select_under(outer: &str, inner: Selection) -> Selected {
    in_field(GALLERY, |declarations, fields, scope| {
        let record = fields
            .resolve_selection(
                declarations,
                scope,
                resolved(declarations, "Root").reference(),
                selection(outer, &[], &[]).reference(),
            )
            .expect("each outer selection of a test resolves on Root")
            .record
            .expect("each outer field of a test has a type after to");
        resolve_and_check(
            declarations,
            fields,
            scope,
            record.reference(),
            inner.reference(),
        )
    })
}

/// `select` on the record that the field at `enclosing` is on, its parent.
fn select_on_parent(enclosing: usize, selection: Selection) -> Selected {
    let parent = in_field(enclosing, |_, fields, _| {
        fields
            .field(enclosing)
            .expect("each constant is the index of a field")
            .parent()
            .to_string()
    });
    select(enclosing, parent.as_str(), selection)
}

/// `type_arguments`, the types of `parameters` and `record` are types in
/// the scope of the field at `enclosing`.
fn resolution(
    enclosing: usize,
    field: usize,
    type_arguments: &[&str],
    parameters: &[(&str, &str)],
    record: Option<&str>,
) -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
    in_field(enclosing, |declarations, _, scope| ResolvedSelection {
        field,
        type_arguments: type_arguments
            .iter()
            .map(|source| resolved_in(declarations, scope, source))
            .collect(),
        parameters: parameters
            .iter()
            .map(|(name, source)| Parameter {
                name: VariableName(name.to_string()),
                type_: resolved_in(declarations, scope, source),
            })
            .collect(),
        record: record.map(|source| resolved_in(declarations, scope, source)),
    })
    .wrap_ok()
}

/// A resolution whose arguments fit.
fn fits(
    enclosing: usize,
    field: usize,
    type_arguments: &[&str],
    parameters: &[(&str, &str)],
    record: Option<&str>,
) -> Selected {
    (
        resolution(enclosing, field, type_arguments, parameters, record),
        vec![],
    )
}

/// The resolution of `president` in the selection set of `Root.Gallery`.
fn president() -> Result<ResolvedSelection, NonEmpty<SelectionError>> {
    resolution(
        GALLERY,
        PRESIDENT,
        &[],
        &[("number", "Number")],
        "President".wrap_some(),
    )
}

fn selection_error(error: SelectionError) -> Selected {
    (NonEmpty::new(error).wrap_err(), vec![])
}

/// The error that no field named `field` is on a record of type `record`,
/// a type in the scope of the field at `enclosing`.
fn parent_mismatch(enclosing: usize, field: usize, record: &str) -> Selected {
    in_field(enclosing, |declarations, fields, scope| {
        let selected = fields
            .field(field)
            .expect("each constant is the index of a field");
        SelectionError::ParentMismatch(
            ParentMismatch {
                field: selected.name().clone(),
                parents: NonEmpty::new(selected.parent().clone()),
                record: resolved_in(declarations, scope, record),
            }
            .boxed(),
        )
    })
    .wrap(selection_error)
}

/// The error that the first argument does not fit, with `problem` built
/// from the scope of the field at `enclosing`.
fn first_argument_error(
    enclosing: usize,
    problem: impl FnOnce(&Declarations, &Scope) -> ValueProblem,
) -> ArgumentListError {
    in_field(enclosing, |declarations, _, scope| {
        ArgumentListError::Argument(ArgumentError {
            argument: 0,
            error: ValueError {
                path: vec![],
                problem: problem(declarations, scope),
            },
        })
    })
}

fn type_argument_count(field: &str, expected: usize, written: usize) -> SelectionError {
    SelectionError::TypeArgumentCount(TypeArgumentCountMismatch {
        field: FieldName(field.to_string()),
        expected,
        written,
    })
}

// In field Root.Gallery

#[test]
fn a_selection_with_its_argument_resolves_to_the_type_after_to() {
    assert_eq!(
        select(GALLERY, "Root", selection("president", &[], &["1"])),
        fits(
            GALLERY,
            PRESIDENT,
            &[],
            &[("number", "Number")],
            "President".wrap_some()
        )
    );
}

#[test]
fn a_selection_without_an_argument_that_the_field_declares_is_an_error() {
    assert_eq!(
        select(GALLERY, "Root", selection("president", &[], &[])),
        (
            president(),
            ArgumentListError::MissingArgument(VariableName("number".to_string())).wrap_vec()
        )
    );
}

#[test]
fn a_selection_with_too_many_arguments_is_an_error() {
    assert_eq!(
        select(GALLERY, "Root", selection("president", &[], &["1", "2"])),
        (
            president(),
            ArgumentListError::ArgumentCount(SelectionArgumentCountMismatch {
                expected: 1,
                written: 2,
            })
            .wrap_vec()
        )
    );
}

#[test]
fn a_type_argument_of_the_selection_replaces_the_type_parameter_in_a_parameter_type() {
    assert_eq!(
        select(GALLERY, "Root", selection("printId", &["User"], &["user"])),
        fits(GALLERY, PRINT_ID, &["User"], &[("id", "Id<User>")], None)
    );
}

#[test]
fn a_variable_does_not_fit_a_parameter_with_another_type_argument() {
    assert_eq!(
        select(GALLERY, "Root", selection("printId", &["User"], &["post"])),
        (
            resolution(GALLERY, PRINT_ID, &["User"], &[("id", "Id<User>")], None),
            first_argument_error(GALLERY, |declarations, scope| {
                ValueProblem::VariableMismatch(VariableMismatch {
                    variable_type: resolved_in(declarations, scope, "Id<Post>"),
                    expected: resolved_in(declarations, scope, "Id<User>"),
                })
            })
            .wrap_vec()
        )
    );
}

#[test]
fn a_selection_without_the_type_argument_of_the_field_is_an_error() {
    assert_eq!(
        select(GALLERY, "Root", selection("printId", &[], &["user"])),
        selection_error(type_argument_count("printId", 1, 0))
    );
}

#[test]
fn a_parent_type_parameter_comes_from_the_record_type() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("contains", &[], &["5"])),
        fits(GALLERY, CONTAINS, &["Number"], &[("item", "Number")], None)
    );
}

#[test]
fn an_argument_is_checked_against_the_parameter_type_with_the_type_parameter_replaced() {
    assert_eq!(
        select(
            GALLERY,
            "Page<Number>",
            selection("contains", &[], &["\"a\""])
        ),
        (
            resolution(GALLERY, CONTAINS, &["Number"], &[("item", "Number")], None),
            first_argument_error(GALLERY, |declarations, scope| {
                ValueProblem::LiteralMismatch(LiteralMismatch {
                    found: resolved_in(declarations, scope, "String"),
                    expected: resolved_in(declarations, scope, "Number"),
                })
            })
            .wrap_vec()
        )
    );
}

#[test]
fn a_selection_does_not_write_the_parent_type_parameters() {
    assert_eq!(
        select(
            GALLERY,
            "Page<Number>",
            selection("contains", &["Number"], &["5"])
        ),
        selection_error(type_argument_count("contains", 0, 1))
    );
}

#[test]
fn a_field_on_one_application_is_on_a_record_of_that_application() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("sum", &[], &[])),
        fits(GALLERY, SUM, &[], &[], None)
    );
}

#[test]
fn a_field_on_every_type_is_on_a_record_of_a_generic_struct() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("describe", &[], &[])),
        fits(GALLERY, DESCRIBE, &["Page<Number>"], &[], None)
    );
}

#[test]
fn a_selection_without_the_type_argument_after_the_name_is_an_error() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("asOk", &[], &[])),
        selection_error(type_argument_count("asOk", 1, 0))
    );
}

#[test]
fn the_record_under_a_selection_replaces_both_lists_of_type_parameters() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("asOk", &["String"], &[])),
        fits(
            GALLERY,
            AS_OK,
            &["Page<Number>", "String"],
            &[],
            "Result<Page<Number>, String>".wrap_some()
        )
    );
}

#[test]
fn two_parent_type_parameters_come_from_the_record_type() {
    assert_eq!(
        select(
            GALLERY,
            "Result<Page<Number>, String>",
            selection("isOk", &[], &[])
        ),
        fits(GALLERY, IS_OK, &["Page<Number>", "String"], &[], None)
    );
}

#[test]
fn a_field_on_a_result_that_cannot_be_an_err_is_not_on_a_result_with_another_error_type() {
    assert_eq!(
        select(
            GALLERY,
            "Result<Page<Number>, String>",
            selection("value", &[], &[])
        ),
        parent_mismatch(GALLERY, VALUE, "Result<Page<Number>, String>")
    );
}

#[test]
fn never_as_the_type_argument_of_a_selection_replaces_the_type_parameter_after_to() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("asOk", &["Never"], &[])),
        fits(
            GALLERY,
            AS_OK,
            &["Page<Number>", "Never"],
            &[],
            "Result<Page<Number>, Never>".wrap_some()
        )
    );
}

#[test]
fn a_field_on_a_result_that_cannot_be_an_err_is_on_such_a_result() {
    assert_eq!(
        select(
            GALLERY,
            "Result<Page<Number>, Never>",
            selection("value", &[], &[])
        ),
        fits(
            GALLERY,
            VALUE,
            &["Page<Number>"],
            &[],
            "Page<Number>".wrap_some()
        )
    );
}

#[test]
fn a_parent_type_parameter_after_to_is_replaced() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("first", &[], &[])),
        fits(
            GALLERY,
            FIRST,
            &["Number"],
            &[],
            "Option<Number>".wrap_some()
        )
    );
}

#[test]
fn a_field_on_every_option_is_on_an_option() {
    assert_eq!(
        select(GALLERY, "Option<Number>", selection("isSome", &[], &[])),
        fits(GALLERY, IS_SOME, &["Number"], &[], None)
    );
}

#[test]
fn a_field_on_one_application_is_not_on_another_entity() {
    assert_eq!(
        select(GALLERY, "Option<Number>", selection("sum", &[], &[])),
        parent_mismatch(GALLERY, SUM, "Option<Number>")
    );
}

#[test]
fn a_type_parameter_alone_after_to_is_the_record_type() {
    assert_eq!(
        select(GALLERY, "Page<Number>", selection("identity", &[], &[])),
        fits(
            GALLERY,
            IDENTITY,
            &["Page<Number>"],
            &[],
            "Page<Number>".wrap_some()
        )
    );
}

#[test]
fn a_parent_type_parameter_comes_from_another_record_type() {
    assert_eq!(
        select_under("names", selection("contains", &[], &["\"a\""])),
        fits(GALLERY, CONTAINS, &["String"], &[("item", "String")], None)
    );
}

#[test]
fn a_field_on_one_application_is_not_on_another_application() {
    assert_eq!(
        select_under("names", selection("sum", &[], &[])),
        parent_mismatch(GALLERY, SUM, "Page<String>")
    );
}

#[test]
fn a_field_on_one_application_of_a_built_in_enum_is_on_that_application() {
    assert_eq!(
        select_under("maybe", selection("after", &[], &[])),
        fits(GALLERY, AFTER, &[], &[], None)
    );
}

#[test]
fn a_repeated_parent_type_parameter_matches_equal_type_arguments() {
    assert_eq!(
        select_under("pairs", selection("either", &[], &[])),
        fits(GALLERY, EITHER, &["Number"], &[], None)
    );
}

#[test]
fn a_repeated_parent_type_parameter_does_not_match_different_type_arguments() {
    assert_eq!(
        select_under("mixed", selection("either", &[], &[])),
        parent_mismatch(GALLERY, EITHER, "Result<Number, String>")
    );
}

#[test]
fn a_generic_type_applied_after_to_is_the_record_type() {
    assert_eq!(
        select(GALLERY, "Root", selection("firstPage", &[], &[])),
        fits(GALLERY, FIRST_PAGE, &[], &[], "Page<Number>".wrap_some())
    );
}

#[test]
fn a_record_selects_the_field_of_the_name_whose_parent_it_matches() {
    assert_eq!(
        select_under("ranged", selection("after", &[], &[])),
        fits(GALLERY, AFTER_RANGE, &[], &[], None)
    );
}

#[test]
fn a_field_on_a_built_in_type_is_on_a_record_of_that_type() {
    assert_eq!(
        select_under("greeting", selection("uppercase", &[], &[])),
        fits(GALLERY, UPPERCASE, &[], &[], "String".wrap_some())
    );
}

#[test]
fn a_field_with_to_gives_the_record_of_a_nested_selection_set() {
    assert_eq!(
        select(GALLERY, "Root", selection("ints", &[], &[])),
        fits(GALLERY, INTS, &[], &[], "Page<Number>".wrap_some())
    );
}

// In field Page<T>.Summary

#[test]
fn a_variable_of_a_type_parameter_fits_that_type_parameter() {
    assert_eq!(
        select(SUMMARY, "Page<T>", selection("contains", &[], &["item"])),
        fits(SUMMARY, CONTAINS, &["T"], &[("item", "T")], None)
    );
}

#[test]
fn no_literal_is_a_type_parameter() {
    assert_eq!(
        select(SUMMARY, "Page<T>", selection("contains", &[], &["5"])),
        (
            resolution(SUMMARY, CONTAINS, &["T"], &[("item", "T")], None),
            first_argument_error(SUMMARY, |declarations, scope| {
                ValueProblem::LiteralMismatch(LiteralMismatch {
                    found: resolved_in(declarations, scope, "Number"),
                    expected: resolved_in(declarations, scope, "T"),
                })
            })
            .wrap_vec()
        )
    );
}

#[test]
fn an_option_of_a_type_parameter_is_not_that_type_parameter() {
    assert_eq!(
        select(
            SUMMARY,
            "Page<T>",
            selection("contains", &[], &["Option<T>.Some(item)"])
        ),
        (
            resolution(SUMMARY, CONTAINS, &["T"], &[("item", "T")], None),
            first_argument_error(SUMMARY, |declarations, scope| {
                ValueProblem::LiteralMismatch(LiteralMismatch {
                    found: resolved_in(declarations, scope, "Option<T>"),
                    expected: resolved_in(declarations, scope, "T"),
                })
            })
            .wrap_vec()
        )
    );
}

#[test]
fn an_option_without_its_type_argument_is_not_a_type_parameter() {
    assert_eq!(
        select(
            SUMMARY,
            "Page<T>",
            selection("contains", &[], &["Option.Some(item)"])
        ),
        (
            resolution(SUMMARY, CONTAINS, &["T"], &[("item", "T")], None),
            first_argument_error(SUMMARY, |declarations, scope| {
                ValueProblem::NameMismatch(NameMismatch {
                    found: EntityName("Option".to_string()),
                    expected: resolved_in(declarations, scope, "T"),
                })
            })
            .wrap_vec()
        )
    );
}

#[test]
fn a_field_on_every_type_is_on_a_record_of_a_type_parameter_application() {
    assert_eq!(
        select(SUMMARY, "Page<T>", selection("describe", &[], &[])),
        fits(SUMMARY, DESCRIBE, &["Page<T>"], &[], None)
    );
}

#[test]
fn a_field_on_one_application_is_not_on_an_application_to_a_type_parameter() {
    assert_eq!(
        select(SUMMARY, "Page<T>", selection("sum", &[], &[])),
        parent_mismatch(SUMMARY, SUM, "Page<T>")
    );
}

#[test]
fn a_type_parameter_of_the_enclosing_field_replaces_a_parent_type_parameter_after_to() {
    assert_eq!(
        select(SUMMARY, "Page<T>", selection("first", &[], &[])),
        fits(SUMMARY, FIRST, &["T"], &[], "Option<T>".wrap_some())
    );
}

#[test]
fn a_field_on_every_option_is_on_an_option_of_a_type_parameter() {
    assert_eq!(
        select(SUMMARY, "Option<T>", selection("isSome", &[], &[])),
        fits(SUMMARY, IS_SOME, &["T"], &[], None)
    );
}

// In field Result<A, B>.Pairs

#[test]
fn a_repeated_parent_type_parameter_does_not_match_two_type_parameters() {
    assert_eq!(
        select_on_parent(PAIRS, selection("either", &[], &[])),
        parent_mismatch(PAIRS, EITHER, "Result<A, B>")
    );
}

// In field Option<A>.F

#[test]
fn a_record_of_a_type_parameter_application_matches_no_field_on_one_application() {
    assert_eq!(
        select_on_parent(OPTIONAL, selection("after", &[], &[])),
        in_field(OPTIONAL, |declarations, fields, scope| {
            let parent = |index| {
                fields
                    .field(index)
                    .expect("each constant is the index of a field")
                    .parent()
                    .clone()
            };
            SelectionError::ParentMismatch(
                ParentMismatch {
                    field: FieldName("after".to_string()),
                    parents: NonEmpty {
                        head: parent(AFTER),
                        tail: parent(AFTER_RANGE).wrap_vec(),
                    },
                    record: resolved_in(declarations, scope, "Option<A>"),
                }
                .boxed(),
            )
        })
        .wrap(selection_error)
    );
}
