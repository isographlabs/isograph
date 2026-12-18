use iso_types::{EntityName, Field, FieldName, Selection};
use iso_types_typescript::{
    typescript_declaration, typescript_parameters, typescript_type, typescript_value,
};
use prelude::Postfix;

use super::*;

fn typescript_of_type(source: &str) -> String {
    let declarations = compiled(DECLARATIONS);
    typescript_type(
        declarations.reference(),
        resolved(declarations.reference(), source).reference(),
    )
}

fn typescript_of_declaration(entity: &str) -> Option<String> {
    typescript_declaration(
        compiled(DECLARATIONS).reference(),
        EntityName(entity.to_string()).reference(),
    )
}

/// The conversion of the value `source`, which fits the type `expected`.
fn typescript_of_value(expected: &str, source: &str) -> String {
    let declarations = compiled(DECLARATIONS);
    typescript_value(
        declarations.reference(),
        value(source).reference(),
        resolved(declarations.reference(), expected).reference(),
    )
}

/// Calls `test` with the declarations and the field that `declaration`
/// declares.
fn with_field<T>(
    declaration: FieldDeclaration,
    test: impl FnOnce(&Declarations, &Field) -> T,
) -> T {
    let declarations = compiled(DECLARATIONS);
    let fields = declarations
        .validate_fields(declaration.wrap_vec().as_slice())
        .expect("the field of each test is valid");
    test(
        declarations.reference(),
        fields.field(0).expect("the test declares one field"),
    )
}

// Types

#[test]
fn string_is_string() {
    assert_eq!(typescript_of_type("String"), "string");
}

#[test]
fn boolean_is_boolean() {
    assert_eq!(typescript_of_type("Boolean"), "boolean");
}

#[test]
fn number_is_number() {
    assert_eq!(typescript_of_type("Number"), "number");
}

#[test]
fn array_is_readonly_array() {
    assert_eq!(
        with_field(
            field(&["T"], "Array<T>", "length", &[], &[], None),
            |declarations, field| typescript_type(declarations, field.parent())
        ),
        "ReadonlyArray<T>"
    );
}

// Declarations

#[test]
fn an_opaque_entity_is_the_type_of_its_export() {
    assert_eq!(
        typescript_of_declaration("Clock"),
        "type Clock = typeof Clock__entity".to_string().wrap_some()
    );
}

#[test]
fn a_generic_opaque_entity_is_the_return_type_of_its_export() {
    assert_eq!(
        typescript_of_declaration("Handle"),
        "type Handle<T> = ReturnType<typeof Handle__entity<T>>"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_wrapper_of_string_is_a_branded_string() {
    assert_eq!(
        typescript_of_declaration("Cursor"),
        "type Cursor = string & { readonly [nominal]: ['Cursor'] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_record_is_its_kind_and_its_keys_with_its_brand() {
    assert_eq!(
        typescript_of_declaration("Range"),
        "type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: ['Range'] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_record_without_keys_is_its_kind_with_its_brand() {
    assert_eq!(
        typescript_of_declaration("Empty"),
        "type Empty = { readonly kind: 'Empty' } & { readonly [nominal]: ['Empty'] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_generic_wrapper_of_string_carries_its_type_arguments_in_its_brand() {
    assert_eq!(
        typescript_of_declaration("Id"),
        "type Id<T> = string & { readonly [nominal]: ['Id', T] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn an_enum_that_is_not_generic_is_a_union_of_kinds_without_a_brand() {
    assert_eq!(
        typescript_of_declaration("Size"),
        "type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_wrapper_of_a_type_parameter_is_its_kind_and_its_payload_with_its_brand() {
    assert_eq!(
        typescript_of_declaration("Box"),
        "type Box<T> = { readonly kind: 'Box'; readonly value: T } & { readonly [nominal]: ['Box', T] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_wrapper_variant_has_a_value() {
    assert_eq!(
        typescript_of_declaration("Filter"),
        "type Filter = { readonly kind: 'Filter.All' } | { readonly kind: 'Filter.Between'; readonly value: Range }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_generic_enum_carries_its_type_arguments() {
    assert_eq!(
        typescript_of_declaration("Option"),
        "type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: ['Option', T] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn never_is_its_kind_and_a_value_of_type_never() {
    assert_eq!(
        typescript_of_declaration("Never"),
        "type Never = { readonly kind: 'Never'; readonly value: never }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn an_enum_without_variants_is_its_kind_and_a_value_of_type_never() {
    assert_eq!(
        typescript_of_declaration("Void"),
        "type Void = { readonly kind: 'Void'; readonly value: never }"
            .to_string()
            .wrap_some()
    );
}

// Values

#[test]
fn a_wrapper_of_string_is_made_of_its_payload() {
    assert_eq!(
        typescript_of_value("Cursor", "Cursor(\"abc\")"),
        "make<Cursor>('abc')"
    );
}

#[test]
fn a_unit_variant_of_an_enum_that_is_not_generic_is_a_plain_object() {
    assert_eq!(
        typescript_of_value("Size", "Size.Compact"),
        "{ kind: 'Size.Compact' }"
    );
}

#[test]
fn a_record_in_a_wrapper_variant_is_made_of_its_kind_and_its_keys() {
    assert_eq!(
        typescript_of_value("Filter", "Filter.Between(Range { from: 1, to: 16 })"),
        "{ kind: 'Filter.Between', value: make<Range>({ kind: 'Range', from: 1, to: 16 }) }"
    );
}

#[test]
fn a_wrapper_of_a_type_parameter_is_made_of_its_kind_and_its_payload() {
    assert_eq!(
        typescript_of_value("Box<Number>", "Box<Number>(1)"),
        "make<Box<number>>({ kind: 'Box', value: 1 })"
    );
}

#[test]
fn a_record_value_has_its_keys_next_to_its_kind() {
    assert_eq!(
        typescript_of_value("User", "User { name: \"x\" }"),
        "make<User>({ kind: 'User', name: 'x' })"
    );
}

#[test]
fn a_variant_of_a_generic_enum_is_made_of_its_type() {
    assert_eq!(
        typescript_of_value("Option<Number>", "Option<Number>.Some(5)"),
        "make<Option<number>>({ kind: 'Option.Some', value: 5 })"
    );
}

#[test]
fn a_value_without_its_type_arguments_is_made_of_the_expected_type() {
    assert_eq!(
        typescript_of_value("Option<Number>", "Option.None"),
        "make<Option<number>>({ kind: 'Option.None' })"
    );
}

#[test]
fn a_payload_without_its_type_arguments_is_made_of_the_payload_type() {
    assert_eq!(
        typescript_of_value("Option<Option<Number>>", "Option.Some(Option.None)"),
        "make<Option<Option<number>>>({ kind: 'Option.Some', value: make<Option<number>>({ kind: 'Option.None' }) })"
    );
}

#[test]
fn a_wrapper_of_string_without_its_unused_type_argument_is_made_of_the_expected_type() {
    assert_eq!(
        typescript_of_value("Id<User>", "Id(\"u1\")"),
        "make<Id<User>>('u1')"
    );
}

#[test]
fn result_ok_is_made_of_its_type() {
    assert_eq!(
        typescript_of_value("Result<Number, Never>", "Result<Number, Never>.Ok(1)"),
        "make<Result<number, Never>>({ kind: 'Result.Ok', value: 1 })"
    );
}

#[test]
fn a_list_is_an_array() {
    assert_eq!(
        typescript_of_value("Array<Number>", "Array<Number>[1, 2]"),
        "[1, 2]"
    );
}

// Fields

#[test]
fn the_parameters_of_a_field_are_a_labeled_tuple() {
    assert_eq!(
        with_field(
            field(&[], "Root", "president", &[], &[("number", "Number")], None),
            typescript_parameters
        ),
        "readonly [number: number]"
    );
}

#[test]
fn the_parameters_of_a_generic_field_are_generic_over_its_type_parameters() {
    assert_eq!(
        with_field(
            field(&["T"], "Page<T>", "contains", &[], &[("item", "T")], None),
            |declarations, field| (
                typescript_parameters(declarations, field),
                field.parent_type_parameters().to_vec(),
                field.type_parameters().to_vec()
            )
        ),
        (
            "readonly [item: T]".to_string(),
            type_parameters(&["T"]),
            vec![]
        )
    );
}

#[test]
fn the_type_arguments_of_a_selection_are_the_types_of_the_parent_type_parameters() {
    let declarations = compiled(DECLARATIONS);
    let fields = declarations
        .validate_fields(
            field(&["T"], "Page<T>", "contains", &[], &[("item", "T")], None)
                .wrap_vec()
                .as_slice(),
        )
        .expect("the field of the test is valid");
    let resolution = fields
        .resolve_selection(
            Scope::default().reference(),
            resolved(declarations.reference(), "Page<Number>").reference(),
            Selection {
                field: FieldName("contains".to_string()),
                type_arguments: vec![],
                arguments: value("5").wrap_vec(),
            }
            .reference(),
        )
        .expect("contains resolves on a Page<Number>");
    assert_eq!(
        resolution
            .type_arguments
            .iter()
            .map(|type_| typescript_type(declarations.reference(), type_))
            .collect::<Vec<_>>(),
        "number".to_string().wrap_vec()
    );
}

#[test]
fn an_opaque_entity_after_to_is_the_type_of_its_export() {
    assert_eq!(
        with_field(
            field(
                &[],
                "Root",
                "president",
                &[],
                &[("number", "Number")],
                "President".wrap_some()
            ),
            |declarations, field| field.to().map(|to| typescript_type(declarations, to))
        ),
        "typeof President__entity".to_string().wrap_some()
    );
}

#[test]
fn a_type_after_to_is_generic_over_both_lists_of_type_parameters() {
    assert_eq!(
        with_field(
            field(&["T"], "T", "asOk", &["E"], &[], "Result<T, E>".wrap_some()),
            |declarations, field| (
                field.to().map(|to| typescript_type(declarations, to)),
                field.parent_type_parameters().to_vec(),
                field.type_parameters().to_vec()
            )
        ),
        (
            "Result<T, E>".to_string().wrap_some(),
            type_parameters(&["T"]),
            type_parameters(&["E"])
        )
    );
}
