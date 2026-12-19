use iso_types::{EntityName, FieldName, RecordKey, Selection, VariableName};
use iso_types_typescript::{
    JavaScriptValue, Kind, TypeScriptAlias, TypeScriptKeyword, TypeScriptMemberKey, TypeScriptType,
    javascript_value, typescript_declaration, typescript_parameters, typescript_type,
};
use prelude::Postfix;

use super::*;

fn typescript_of_type(source: &str) -> String {
    let declarations = compiled(DECLARATIONS);
    typescript_type(
        declarations.reference(),
        resolved(declarations.reference(), source).reference(),
    )
    .to_string()
}

fn typescript_of_declaration(entity: &str) -> Option<String> {
    typescript_declaration(
        compiled(DECLARATIONS).reference(),
        EntityName(entity.to_string()).reference(),
    )
    .map(|declaration| declaration.to_string())
}

/// The conversion of the value `source`.
fn javascript_of_value(source: &str) -> String {
    javascript_value(
        compiled(DECLARATIONS).reference(),
        value(source).reference(),
    )
    .to_string()
}

/// The TypeScript tuple of the parameters of the `field` literal `literal`.
fn typescript_of_parameters(literal: &str) -> String {
    let declarations = compiled(DECLARATIONS);
    typescript_parameters(
        declarations.reference(),
        valid_fields(declarations.reference(), &[literal])
            .field(0)
            .expect("the test declares one field"),
    )
    .to_string()
}

/// The TypeScript type after `to` of the `field` literal `literal`.
fn typescript_of_to(literal: &str) -> Option<String> {
    let declarations = compiled(DECLARATIONS);
    valid_fields(declarations.reference(), &[literal])
        .field(0)
        .expect("the test declares one field")
        .to()
        .map(|to| typescript_type(declarations.reference(), to).to_string())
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
    assert_eq!(typescript_of_type("Array<Number>"), "ReadonlyArray<number>");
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
fn a_wrapper_of_number_is_a_branded_number() {
    assert_eq!(
        typescript_of_declaration("Score"),
        "type Score = number & { readonly [nominal]: ['Score'] }"
            .to_string()
            .wrap_some()
    );
}

#[test]
fn a_wrapper_of_boolean_is_a_branded_boolean() {
    assert_eq!(
        typescript_of_declaration("Flag"),
        "type Flag = boolean & { readonly [nominal]: ['Flag'] }"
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
        "type Id<T> = string & { readonly [nominal]: ['Id', (value: T) => T] }"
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
        "type Box<T> = { readonly kind: 'Box'; readonly value: T } & { readonly [nominal]: ['Box', (value: T) => T] }"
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
        "type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: ['Option', (value: T) => T] }"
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
fn a_generic_enum_without_variants_carries_its_type_arguments() {
    assert_eq!(
        typescript_of_declaration("NoValue"),
        "type NoValue<T> = { readonly kind: 'NoValue'; readonly value: never } & { readonly [nominal]: ['NoValue', (value: T) => T] }"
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
fn a_wrapper_of_string_is_its_payload() {
    assert_eq!(javascript_of_value("Cursor(\"abc\")"), "'abc'");
}

#[test]
fn a_wrapper_of_number_is_its_payload() {
    assert_eq!(javascript_of_value("Score(1)"), "1");
}

#[test]
fn a_wrapper_of_boolean_is_its_payload() {
    assert_eq!(javascript_of_value("Flag(true)"), "true");
}

#[test]
fn a_unit_variant_of_an_enum_that_is_not_generic_is_a_plain_object() {
    assert_eq!(
        javascript_of_value("Size.Compact"),
        "{ kind: 'Size.Compact' }"
    );
}

#[test]
fn a_record_in_a_wrapper_variant_is_its_kind_and_its_keys() {
    assert_eq!(
        javascript_of_value("Filter.Between(Range { from: 1, to: 16 })"),
        "{ kind: 'Filter.Between', value: { kind: 'Range', from: 1, to: 16 } }"
    );
}

#[test]
fn a_wrapper_of_a_type_parameter_is_its_kind_and_its_payload() {
    assert_eq!(
        javascript_of_value("Box<Number>(1)"),
        "{ kind: 'Box', value: 1 }"
    );
}

#[test]
fn a_record_value_has_its_keys_next_to_its_kind() {
    assert_eq!(
        javascript_of_value("User { name: \"x\" }"),
        "{ kind: 'User', name: 'x' }"
    );
}

#[test]
fn a_variant_of_a_generic_enum_is_its_kind_and_its_payload() {
    assert_eq!(
        javascript_of_value("Option<Number>.Some(5)"),
        "{ kind: 'Option.Some', value: 5 }"
    );
}

#[test]
fn a_variant_without_its_type_arguments_is_its_kind() {
    assert_eq!(
        javascript_of_value("Option.None"),
        "{ kind: 'Option.None' }"
    );
}

#[test]
fn a_payload_without_its_type_arguments_is_an_object_of_its_kind() {
    assert_eq!(
        javascript_of_value("Option.Some(Option.None)"),
        "{ kind: 'Option.Some', value: { kind: 'Option.None' } }"
    );
}

#[test]
fn a_wrapper_of_string_without_its_unused_type_argument_is_its_payload() {
    assert_eq!(javascript_of_value("Id(\"u1\")"), "'u1'");
}

#[test]
fn result_ok_is_its_kind_and_its_payload() {
    assert_eq!(
        javascript_of_value("Result<Number, Never>.Ok(1)"),
        "{ kind: 'Result.Ok', value: 1 }"
    );
}

#[test]
fn the_keys_of_a_record_value_are_in_declaration_order() {
    assert_eq!(
        javascript_of_value("Range { to: 16, from: 1 }"),
        "{ kind: 'Range', from: 1, to: 16 }"
    );
}

#[test]
fn a_list_is_an_array() {
    assert_eq!(javascript_of_value("Array<Number>[1, 2]"), "[1, 2]");
}

// Fields

#[test]
fn the_parameters_of_a_field_are_a_labeled_tuple() {
    assert_eq!(
        typescript_of_parameters("field Root.president(number: Number)"),
        "readonly [number: number]"
    );
}

#[test]
fn the_parameters_of_a_generic_field_name_its_type_parameters() {
    assert_eq!(
        typescript_of_parameters("field<T> Page<T>.contains(item: T)"),
        "readonly [item: T]"
    );
}

#[test]
fn the_type_arguments_of_a_selection_are_the_types_of_the_parent_type_parameters() {
    let declarations = compiled(DECLARATIONS);
    let fields = valid_fields(
        declarations.reference(),
        &["field<T> Page<T>.contains(item: T)"],
    );
    let resolution = fields
        .resolve_selection(
            declarations.reference(),
            Scope::default().reference(),
            resolved(declarations.reference(), "Page<Number>").reference(),
            Selection {
                field: FieldName("contains".to_string()),
                type_arguments: vec![],
                arguments: vec![],
            }
            .reference(),
        )
        .expect("contains resolves on a Page<Number>");
    assert_eq!(
        resolution
            .type_arguments
            .iter()
            .map(|type_| typescript_type(declarations.reference(), type_).to_string())
            .collect::<Vec<_>>(),
        "number".to_string().wrap_vec()
    );
}

#[test]
fn an_opaque_entity_after_to_is_the_type_of_its_export() {
    assert_eq!(
        typescript_of_to("field Root.president(number: Number) to President"),
        "typeof President__entity".to_string().wrap_some()
    );
}

#[test]
fn a_type_after_to_names_the_type_parameters_of_both_lists() {
    assert_eq!(
        typescript_of_to("field<T> T.asOk<E> to Result<T, E>"),
        "Result<T, E>".to_string().wrap_some()
    );
}

// Structure

#[test]
fn an_enum_type_is_an_alias_with_its_converted_type_arguments() {
    let declarations = compiled(DECLARATIONS);
    assert_eq!(
        typescript_type(
            declarations.reference(),
            resolved(declarations.reference(), "Option<Number>").reference()
        ),
        TypeScriptType::Alias(TypeScriptAlias {
            name: EntityName("Option".to_string()),
            arguments: TypeScriptType::Keyword(TypeScriptKeyword::Number).wrap_vec(),
        })
    );
}

#[test]
fn an_opaque_entity_type_is_its_export() {
    let declarations = compiled(DECLARATIONS);
    assert_eq!(
        typescript_type(
            declarations.reference(),
            resolved(declarations.reference(), "Clock").reference()
        ),
        TypeScriptType::EntityExport(TypeScriptAlias {
            name: EntityName("Clock".to_string()),
            arguments: vec![],
        })
    );
}

#[test]
fn a_record_value_is_data_with_each_variable_in_place() {
    assert_eq!(
        javascript_value(
            compiled(DECLARATIONS).reference(),
            value("Range { from: n, to: 2 }").reference(),
        ),
        JavaScriptValue::Object(vec![
            (
                TypeScriptMemberKey::Kind,
                JavaScriptValue::Kind(Kind {
                    entity: EntityName("Range".to_string()),
                    variant: None,
                })
            ),
            (
                TypeScriptMemberKey::Named(RecordKey("from".to_string())),
                JavaScriptValue::Variable(VariableName("n".to_string()))
            ),
            (
                TypeScriptMemberKey::Named(RecordKey("to".to_string())),
                JavaScriptValue::Number("2".to_string())
            ),
        ])
    );
}

#[test]
fn map_variables_replaces_each_variable_at_any_depth_and_keeps_the_rest() {
    assert_eq!(
        javascript_value(
            compiled(DECLARATIONS).reference(),
            value("Array[n, Option.Some(item), 3]").reference(),
        )
        .map_variables(&mut |name| name.0.len())
        .to_string(),
        "[1, { kind: 'Option.Some', value: 4 }, 3]"
    );
}
