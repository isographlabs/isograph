//! The tests of the parser of the iso syntax: a type is parsed as the type of a
//! parameter, a value as the argument of a selection, and a declaration as
//! the whole literal.

use intern::{Lookup, string_key::Intern};
use prelude::Postfix;

use span::{Span, WithSpan};

use crate::assert_semantic_tokens::assert_semantic_tokens;
use crate::parsed_items::{as_parsed, span_of};
use resolve_position::PositionResolutionPath;

use crate::{
    AstError, Boolean, BooleanValue, BracketKind, ConstructorPayload, DECLARATION_KEYWORD,
    DeclarationOrReference, EntityBody, EntityDeclaration, EntityNameWrapperParent, EntityValue,
    Expectation, FloatValue, Found, IntegerValue, IsoLiteralItem, IsographResolutionNode,
    IsographSemanticToken, ListLiteral, NonBracketTokenKind, NonConstantValue, OpenBracket,
    ParseError, RecordDeclaration, RecordKeyDeclaration, SelectableDeclaration, Slot,
    StringLiteralValueWrapper, TypeAnnotation, TypeAnnotationParent, TypeArgumentList,
    TypeParameterList, TypeParameterListParent, UnparsedChunkItems, ValueKeyNameWrapperParent,
    VariableNameWrapper, VariantDeclaration, VariantList, VariantNameWrapperParent, VariantValue,
    WrappedType, WrappedValue, format_recorded, parse_iso_literal, resolve_offset,
};

/// Each error of a literal: its message and the text that its span covers.
type Errors = Vec<(String, String)>;

type ParsedSlot<T> = WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>;

fn errors<T>(expected: &[(String, &str)]) -> Result<T, Errors> {
    expected
        .iter()
        .map(|(message, text)| (message.clone(), text.to_string()))
        .collect::<Vec<_>>()
        .wrap_err()
}

fn expected(expected: Expectation, found: Found) -> String {
    ParseError::Ast(AstError::expected(expected, found)).to_string()
}

fn comma() -> String {
    "A comma with no item before it.".to_owned()
}

/// The item of `literal`, or its errors.
fn parsed(literal: &str) -> Result<IsoLiteralItem, Errors> {
    let parsed = parse_iso_literal(literal);
    if !parsed.errors.is_empty() {
        return errors_of(literal).wrap_err();
    }
    parsed
        .item
        .expect("a literal without errors parses")
        .item
        .item
        .item
        .wrap_ok()
}

fn parse_field(literal: &str) -> Result<SelectableDeclaration, Errors> {
    match parsed(literal)? {
        IsoLiteralItem::Selectable(declaration) => declaration.wrap_ok(),
        item => panic!("expected a field, got {item:?}"),
    }
}

/// The arguments of the selection in `field Root.t { t({arguments}) }`.
fn parse_arguments(arguments: &str) -> Result<Vec<NonConstantValue>, Errors> {
    let declaration = parse_field(format!("field Root.t {{ t({arguments}) }}").as_str())?;
    let selection_set = declaration
        .selection_set
        .expect("the literal writes a selection set");
    parsed_item(selection_set.item.0[0].reference())
        .arguments
        .iter()
        .flat_map(|list| list.item.slots.iter())
        .map(|slot| parsed_item(slot).0.item.clone())
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The type of the parameter in `field Root.t(x: {type_})`.
fn parse_type(type_: &str) -> Result<TypeAnnotation, Errors> {
    let declaration = parse_field(format!("field Root.t(x: {type_})").as_str())?;
    let parameters = declaration
        .variable_definitions
        .expect("the literal writes a parameter");
    parsed_item(parameters.item.slots[0].reference())
        .type_
        .item
        .clone()
        .wrap_ok()
}

/// The argument of the selection in `field Root.t { t({value}) }`.
fn parse_value(value: &str) -> Result<NonConstantValue, Errors> {
    parse_arguments(value).map(|mut arguments| arguments.remove(0))
}

fn parse_declaration(literal: &str) -> Result<EntityDeclaration, Errors> {
    match parsed(literal)? {
        IsoLiteralItem::Entity(declaration) => declaration.wrap_ok(),
        item => panic!("expected an entity declaration, got {item:?}"),
    }
}

/// The item of `slot`, which parsed.
fn parsed_item<T>(slot: &ParsedSlot<T>) -> &T {
    as_parsed(slot.item.reference()).item.item.reference()
}

/// The types of an angle group, and none when the group is absent.
fn type_arguments(arguments: Option<&WithSpan<Box<TypeArgumentList>>>) -> Vec<&TypeAnnotation> {
    arguments
        .iter()
        .flat_map(|list| list.item.slots.iter())
        .map(parsed_item)
        .collect()
}

fn names<'a>(types: impl IntoIterator<Item = &'a TypeAnnotation>) -> Vec<&'static str> {
    types
        .into_iter()
        .map(|type_| type_.name.item.0.lookup())
        .collect()
}

/// The names of the type parameters, and none when the list is absent.
fn type_parameters(parameters: Option<&WithSpan<TypeParameterList>>) -> Vec<&'static str> {
    parameters
        .iter()
        .flat_map(|list| list.item.slots.iter())
        .map(|slot| parsed_item(slot).0.lookup())
        .collect()
}

fn wrapped_type(wrapped: &WrappedType) -> &TypeAnnotation {
    parsed_item(wrapped.item.reference()).0.item.reference()
}

fn body_of(declaration: &EntityDeclaration) -> Option<&EntityBody> {
    declaration.body.as_ref().map(|body| body.item.reference())
}

fn as_wrapper_declaration(declaration: &EntityDeclaration) -> &WrappedType {
    match body_of(declaration) {
        Some(EntityBody::Wrapper(wrapped)) => wrapped,
        body => panic!("expected a wrapper declaration, got {body:?}"),
    }
}

fn as_record_declaration(declaration: &EntityDeclaration) -> &RecordDeclaration {
    match body_of(declaration) {
        Some(EntityBody::Record(record)) => record,
        body => panic!("expected a record declaration, got {body:?}"),
    }
}

fn as_enum_declaration(declaration: &EntityDeclaration) -> &VariantList {
    match body_of(declaration) {
        Some(EntityBody::Enum(variants)) => variants,
        body => panic!("expected an enum declaration, got {body:?}"),
    }
}

fn record_keys(record: &RecordDeclaration) -> Vec<&RecordKeyDeclaration> {
    record.slots.iter().map(parsed_item).collect()
}

fn key_names(keys: &[&RecordKeyDeclaration]) -> Vec<&'static str> {
    keys.iter().map(|key| key.key.item.0.lookup()).collect()
}

fn variants(list: &VariantList) -> Vec<&VariantDeclaration> {
    list.slots.iter().map(parsed_item).collect()
}

fn variant_names(variants: &[&VariantDeclaration]) -> Vec<&'static str> {
    variants
        .iter()
        .map(|variant| variant.name.item.0.lookup())
        .collect()
}

fn variable(name: &str) -> NonConstantValue {
    NonConstantValue::Variable(VariableNameWrapper(name.intern().to()))
}

fn integer(text: &str) -> NonConstantValue {
    NonConstantValue::Integer(IntegerValue(text.intern().to()))
}

fn float_value(text: &str) -> NonConstantValue {
    NonConstantValue::Float(FloatValue(text.intern().to()))
}

fn string(text: &str) -> NonConstantValue {
    NonConstantValue::String(StringLiteralValueWrapper(text.intern().to()))
}

fn as_list(value: &NonConstantValue) -> &ListLiteral {
    match value {
        NonConstantValue::List(list) => list,
        value => panic!("expected a list, got {value:?}"),
    }
}

fn list_items(list: &ListLiteral) -> Vec<&NonConstantValue> {
    list.items
        .item
        .slots
        .iter()
        .map(|slot| parsed_item(slot).value.item.reference())
        .collect()
}

fn as_entity(value: &NonConstantValue) -> &EntityValue {
    match value {
        NonConstantValue::Entity(entity) => entity,
        value => panic!("expected a wrapper or record value, got {value:?}"),
    }
}

fn as_variant(value: &NonConstantValue) -> &VariantValue {
    match value {
        NonConstantValue::Variant(variant) => variant,
        value => panic!("expected a variant value, got {value:?}"),
    }
}

fn as_wrapped_payload(entity: &EntityValue) -> &WrappedValue {
    match entity.payload.item.reference() {
        ConstructorPayload::Wrapped(wrapped) => wrapped,
        payload => panic!("expected a wrapped payload, got {payload:?}"),
    }
}

fn wrapped_value(wrapped: &WrappedValue) -> &NonConstantValue {
    parsed_item(wrapped.item.reference()).0.item.reference()
}

/// The key and the value of each entry of the record payload of `entity`.
fn record_entries(entity: &EntityValue) -> Vec<(&'static str, &NonConstantValue)> {
    match entity.payload.item.reference() {
        ConstructorPayload::Record(record) => record
            .slots
            .iter()
            .map(parsed_item)
            .map(|entry| (entry.name.item.0.lookup(), entry.value.item.reference()))
            .collect(),
        payload => panic!("expected a record payload, got {payload:?}"),
    }
}

#[test]
fn a_name_parses_as_a_type() {
    let type_ = parse_type("Number").expect("the fixture's type parses");
    assert_eq!(type_.name.item.0, "Number");
    assert_eq!(type_.arguments, None);
}

#[test]
fn type_arguments_parse_in_order() {
    let type_ = parse_type("Result<Number, String>").expect("the fixture's type parses");
    assert_eq!(type_.name.item.0, "Result");
    assert_eq!(
        names(type_arguments(type_.arguments.as_ref())),
        ["Number", "String"]
    );
}

#[test]
fn adjacent_closing_angle_brackets_close_nested_type_arguments() {
    let type_ = parse_type("Option<Option<Number>>").expect("the fixture's type parses");
    assert_eq!(type_.name.item.0, "Option");
    let arguments = type_arguments(type_.arguments.as_ref());
    assert_eq!(names(arguments.iter().copied()), ["Option"]);
    assert_eq!(
        names(type_arguments(arguments[0].arguments.as_ref())),
        ["Number"]
    );
}

#[test]
fn spaces_around_angle_brackets_are_ignored() {
    let type_ = parse_type("Option < Number >").expect("the fixture's type parses");
    assert_eq!(type_.name.item.0, "Option");
    assert_eq!(names(type_arguments(type_.arguments.as_ref())), ["Number"]);
}

#[test]
fn a_trailing_comma_in_type_arguments_parses() {
    let type_ = parse_type("Result<Number, String,>").expect("the fixture's type parses");
    assert_eq!(
        names(type_arguments(type_.arguments.as_ref())),
        ["Number", "String"]
    );
}

#[test]
fn true_parses_as_a_type_name() {
    let type_ = parse_type("true").expect("the fixture's type parses");
    assert_eq!(type_.name.item.0, "true");
}

#[test]
fn empty_type_arguments_are_an_error() {
    assert_eq!(
        parse_type("Array<>"),
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

#[test]
fn type_arguments_without_a_separator_are_an_error() {
    assert_eq!(
        parse_type("Result<Number String>"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Angle),
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "String"
        ),])
    );
}

#[test]
fn unclosed_type_arguments_are_an_error() {
    assert_eq!(
        parse_type("Option<Number"),
        errors(&[("Unclosed '<'".to_owned(), "<"),])
    );
}

#[test]
fn a_doubled_comma_in_type_arguments_is_an_error() {
    assert_eq!(
        parse_type("Result<Number,, String>"),
        errors(&[(comma(), ","),])
    );
}

#[test]
fn an_empty_type_is_an_error() {
    assert_eq!(
        parse_type(""),
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_qualified_variant_is_not_a_type() {
    assert_eq!(
        parse_type("Size.Compact"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::Period)
            ),
            "."
        ),])
    );
}

#[test]
fn a_qualified_variant_after_to_is_not_a_type() {
    assert_eq!(
        parse_field("field User.x to Size.Compact"),
        errors(&[(
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(NonBracketTokenKind::Period)
            ),
            "."
        ),])
    );
}

#[test]
fn a_name_after_a_type_is_an_error() {
    assert_eq!(
        parse_type("Number String"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "String"
        ),])
    );
}

#[test]
fn an_empty_literal_is_an_error() {
    assert_eq!(
        parse_declaration(""),
        errors(&[(AstError::EmptyLiteral.to_string(), ""),])
    );
}

#[test]
fn a_literal_of_line_breaks_is_empty() {
    assert_eq!(
        parse_declaration("\n\n"),
        errors(&[(AstError::EmptyLiteral.to_string(), "\n\n"),])
    );
}

#[test]
fn an_opaque_declaration_parses() {
    let declaration = parse_declaration("entity Clock").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Clock");
    assert_eq!(declaration.type_parameters, None);
    assert_eq!(declaration.body, None);
}

#[test]
fn type_parameters_parse_in_order() {
    let declaration =
        parse_declaration("entity Handle<A, B>").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Handle");
    assert_eq!(
        type_parameters(declaration.type_parameters.as_ref()),
        ["A", "B"]
    );
    assert_eq!(declaration.body, None);
}

#[test]
fn a_wrapper_declaration_parses() {
    let declaration =
        parse_declaration("struct Cursor(String)").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Cursor");
    let payload = wrapped_type(as_wrapper_declaration(declaration.reference()));
    assert_eq!(payload.name.item.0, "String");
    assert_eq!(payload.arguments, None);
}

#[test]
fn a_record_declaration_parses() {
    let declaration = parse_declaration("struct User { name: String, nick: Option<String> }")
        .expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "User");
    let keys = record_keys(as_record_declaration(declaration.reference()));
    assert_eq!(key_names(keys.as_slice()), ["name", "nick"]);
    assert_eq!(
        names(keys.iter().map(|key| key.type_.item.reference())),
        ["String", "Option"]
    );
    assert_eq!(
        names(type_arguments(keys[1].type_.item.arguments.as_ref())),
        ["String"]
    );
}

#[test]
fn record_keys_may_be_separated_by_line_breaks() {
    let declaration = parse_declaration("struct User {\n  name: String\n  nick: Option<String>\n}")
        .expect("the fixture's declaration parses");
    let keys = record_keys(as_record_declaration(declaration.reference()));
    assert_eq!(key_names(keys.as_slice()), ["name", "nick"]);
    assert_eq!(
        names(keys.iter().map(|key| key.type_.item.reference())),
        ["String", "Option"]
    );
}

#[test]
fn a_trailing_comma_in_a_record_declaration_parses() {
    let declaration = parse_declaration("struct User { name: String, }")
        .expect("the fixture's declaration parses");
    let keys = record_keys(as_record_declaration(declaration.reference()));
    assert_eq!(key_names(keys.as_slice()), ["name"]);
    assert_eq!(keys[0].type_.item.name.item.0, "String");
}

#[test]
fn an_empty_record_declaration_parses() {
    let declaration = parse_declaration("struct Foo {}").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Foo");
    assert_eq!(
        record_keys(as_record_declaration(declaration.reference())),
        Vec::<&RecordKeyDeclaration>::new()
    );
}

#[test]
fn an_enum_declaration_parses() {
    let declaration =
        parse_declaration("enum Size { Compact, Full }").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Size");
    let variants = variants(as_enum_declaration(declaration.reference()));
    assert_eq!(variant_names(variants.as_slice()), ["Compact", "Full"]);
    assert!(variants.iter().all(|variant| variant.payload.is_none()));
}

#[test]
fn enum_variants_may_be_separated_by_line_breaks() {
    let declaration = parse_declaration("enum Size {\n  Compact\n  Full\n}")
        .expect("the fixture's declaration parses");
    let variants = variants(as_enum_declaration(declaration.reference()));
    assert_eq!(variant_names(variants.as_slice()), ["Compact", "Full"]);
}

#[test]
fn a_trailing_comma_in_an_enum_declaration_parses() {
    let declaration =
        parse_declaration("enum Size { Compact, }").expect("the fixture's declaration parses");
    let variants = variants(as_enum_declaration(declaration.reference()));
    assert_eq!(variant_names(variants.as_slice()), ["Compact"]);
}

#[test]
fn enum_variants_with_payloads_parse() {
    let declaration = parse_declaration("enum Shape { Circle(Number), Rect(Rect), Point }")
        .expect("the fixture's declaration parses");
    let variants = variants(as_enum_declaration(declaration.reference()));
    assert_eq!(
        variant_names(variants.as_slice()),
        ["Circle", "Rect", "Point"]
    );
    assert_eq!(
        names(variants.iter().filter_map(|variant| {
            variant
                .payload
                .as_ref()
                .map(|payload| wrapped_type(payload.item.reference()))
        })),
        ["Number", "Rect"]
    );
    assert_eq!(variants[2].payload, None);
}

#[test]
fn leading_and_trailing_line_breaks_around_a_declaration_are_ignored() {
    let declaration =
        parse_declaration("\nstruct A(Number)\n\n").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "A");
    assert_eq!(
        wrapped_type(as_wrapper_declaration(declaration.reference()))
            .name
            .item
            .0,
        "Number"
    );
}

#[test]
fn an_entity_named_entity_parses() {
    let declaration = parse_declaration("entity entity").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "entity");
    assert_eq!(declaration.body, None);
}

#[test]
fn two_declarations_in_one_literal_are_an_error() {
    assert_eq!(
        parse_declaration("struct A(Number)\nstruct B(Number)"),
        errors(&[(
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "struct"
        ),])
    );
}

#[test]
fn a_declaration_without_the_keyword_is_an_error() {
    assert_eq!(
        parse_declaration("Cursor(String)"),
        errors(&[(
            expected(
                DECLARATION_KEYWORD,
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "Cursor"
        ),])
    );
}

#[test]
fn a_declaration_without_a_name_is_an_error() {
    assert_eq!(
        parse_declaration("entity"),
        errors(&[(
            expected(
                Expectation::Token(NonBracketTokenKind::Identifier),
                Found::EndOfChunk
            ),
            ""
        ),])
    );
}

#[test]
fn an_opaque_declaration_with_a_wrapper_payload_is_an_error() {
    assert_eq!(
        parse_declaration("entity Cursor(String)"),
        errors(&[(
            expected(
                Expectation::EndOfDeclaration,
                Found::Group(OpenBracket(BracketKind::Parenthesis))
            ),
            "(String)"
        ),])
    );
}

#[test]
fn an_opaque_declaration_with_a_record_payload_is_an_error() {
    assert_eq!(
        parse_declaration("entity User { name: String }"),
        errors(&[(
            expected(
                Expectation::EndOfDeclaration,
                Found::Group(OpenBracket(BracketKind::Brace))
            ),
            "{ name: String }"
        ),])
    );
}

#[test]
fn a_struct_without_a_payload_is_an_error() {
    assert_eq!(
        parse_declaration("struct Foo"),
        errors(&[(expected(Expectation::StructPayload, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_struct_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_declaration("struct Foo[Number]"),
        errors(&[(
            expected(
                Expectation::StructPayload,
                Found::Group(OpenBracket(BracketKind::Bracket))
            ),
            "[Number]"
        ),])
    );
}

#[test]
fn an_enum_without_braces_is_an_error() {
    assert_eq!(
        parse_declaration("enum Size"),
        errors(&[(expected(Expectation::EnumVariants, Found::EndOfChunk), ""),])
    );
}

#[test]
fn an_enum_without_variants_parses() {
    let declaration = parse_declaration("enum Void {}").expect("the fixture's declaration parses");
    assert_eq!(declaration.name.item.0, "Void");
    assert_eq!(
        variants(as_enum_declaration(declaration.reference())),
        Vec::<&VariantDeclaration>::new()
    );
}

#[test]
fn variants_without_a_separator_are_an_error() {
    assert_eq!(
        parse_declaration("enum Size { Compact Full }"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Brace),
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "Full"
        ),])
    );
}

#[test]
fn a_record_key_in_an_enum_is_an_error() {
    assert_eq!(
        parse_declaration("enum Size { a: Number }"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Brace),
                Found::Token(NonBracketTokenKind::Colon)
            ),
            ":"
        ),])
    );
}

#[test]
fn a_record_variant_declaration_is_an_error() {
    assert_eq!(
        parse_declaration("enum Shape { Rect { w: Number } }"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Brace),
                Found::Group(OpenBracket(BracketKind::Brace))
            ),
            "{ w: Number }"
        ),])
    );
}

#[test]
fn a_variant_declaration_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_declaration("enum Shape { Circle[Number] }"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Brace),
                Found::Group(OpenBracket(BracketKind::Bracket))
            ),
            "[Number]"
        ),])
    );
}

#[test]
fn a_record_key_without_a_type_is_an_error() {
    assert_eq!(
        parse_declaration("struct User { name }"),
        errors(&[(
            expected(
                Expectation::Token(NonBracketTokenKind::Colon),
                Found::EndOfChunk
            ),
            ""
        ),])
    );
}

#[test]
fn a_record_key_with_a_colon_and_no_type_is_an_error() {
    assert_eq!(
        parse_declaration("struct User { name: }"),
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

#[test]
fn an_empty_payload_is_an_error() {
    assert_eq!(
        parse_declaration("struct Cursor()"),
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_payload_of_two_types_is_an_error() {
    assert_eq!(
        parse_declaration("struct Cursor(Number, String)"),
        errors(&[(
            expected(
                Expectation::EndOfGroup(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "String"
        ),])
    );
}

#[test]
fn an_unclosed_parenthesis_is_an_error() {
    assert_eq!(
        parse_declaration("struct Cursor(String"),
        errors(&[
            ("Unclosed '('".to_owned(), "("),
            (expected(Expectation::StructPayload, Found::EndOfChunk), ""),
        ])
    );
}

#[test]
fn an_extra_closing_parenthesis_is_an_error() {
    assert_eq!(
        parse_declaration("struct Cursor(String))"),
        errors(&[("Unexpected ')'".to_owned(), ")"),])
    );
}

#[test]
fn a_doubled_comma_in_a_record_declaration_is_an_error() {
    assert_eq!(
        parse_declaration("struct User { name: String,, nick: String }"),
        errors(&[(comma(), ","),])
    );
}

#[test]
fn a_comma_before_the_first_record_key_is_an_error() {
    assert_eq!(
        parse_declaration("struct User { , name: String }"),
        errors(&[(comma(), ","),])
    );
}

#[test]
fn a_name_parses_as_a_variable() {
    assert_eq!(parse_value("x"), variable("x").wrap_ok());
}

#[test]
fn true_and_false_parse_as_booleans_and_not_as_variables() {
    assert_eq!(
        parse_value("true"),
        NonConstantValue::Boolean(BooleanValue(Boolean::True)).wrap_ok()
    );
    assert_eq!(
        parse_value("false"),
        NonConstantValue::Boolean(BooleanValue(Boolean::False)).wrap_ok()
    );
}

#[test]
fn a_string_parses_as_its_characters() {
    assert_eq!(parse_value("\"abc\""), string("abc").wrap_ok());
}

#[test]
fn an_empty_string_parses() {
    assert_eq!(parse_value("\"\""), string("").wrap_ok());
}

#[test]
fn brackets_inside_a_string_are_not_structural() {
    assert_eq!(parse_value("\"(]\""), string("(]").wrap_ok());
}

#[test]
fn an_escaped_quote_does_not_end_a_string() {
    assert_eq!(parse_value("\"a\\\"b\""), string("a\\\"b").wrap_ok());
}

#[test]
fn an_integer_parses_as_written() {
    assert_eq!(parse_value("42"), integer("42").wrap_ok());
}

#[test]
fn a_negative_integer_parses_as_written() {
    assert_eq!(parse_value("-42"), integer("-42").wrap_ok());
}

#[test]
fn minus_zero_keeps_its_sign() {
    assert_eq!(parse_value("-0"), integer("-0").wrap_ok());
}

#[test]
fn a_float_parses_as_written() {
    assert_eq!(parse_value("-1.50"), float_value("-1.50").wrap_ok());
}

#[test]
fn a_float_with_an_exponent_parses_as_written() {
    assert_eq!(parse_value("1e10"), float_value("1e10").wrap_ok());
}

#[test]
fn a_float_with_a_signed_exponent_parses_as_written() {
    assert_eq!(parse_value("-2E+4"), float_value("-2E+4").wrap_ok());
}

#[test]
fn a_float_with_a_fraction_and_an_exponent_parses_as_written() {
    assert_eq!(parse_value("1.5e-3"), float_value("1.5e-3").wrap_ok());
}

#[test]
fn a_leading_zero_is_an_error() {
    assert_eq!(
        parse_value("01"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorNumberLiteralLeadingZero)
            ),
            "01"
        ),])
    );
}

#[test]
fn a_negative_leading_zero_is_an_error() {
    assert_eq!(
        parse_value("-01"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorNumberLiteralLeadingZero)
            ),
            "-01"
        ),])
    );
}

#[test]
fn a_float_without_an_integer_part_is_an_error() {
    assert_eq!(
        parse_value(".5"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorFloatLiteralMissingZero)
            ),
            ".5"
        ),])
    );
}

#[test]
fn a_letter_after_a_number_is_an_error() {
    assert_eq!(
        parse_value("1a"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorNumberLiteralTrailingInvalid)
            ),
            "1a"
        ),])
    );
}

#[test]
fn a_period_after_a_number_is_an_error() {
    assert_eq!(
        parse_value("1."),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorNumberLiteralTrailingInvalid)
            ),
            "1."
        ),])
    );
}

#[test]
fn a_minus_sign_apart_from_its_number_is_an_error() {
    assert_eq!(
        parse_value("- 1"),
        errors(&[(
            expected(Expectation::Value, Found::Token(NonBracketTokenKind::Error)),
            "-"
        ),])
    );
}

#[test]
fn a_dollar_sign_is_an_error() {
    assert_eq!(
        parse_value("$x"),
        errors(&[(
            expected(Expectation::Value, Found::Token(NonBracketTokenKind::Error)),
            "$"
        ),])
    );
}

#[test]
fn an_unterminated_string_is_an_error() {
    assert_eq!(
        parse_value("\n\"abc\n"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::ErrorUnterminatedString)
            ),
            "\"abc"
        ),])
    );
}

#[test]
fn an_empty_argument_list_has_no_arguments() {
    assert_eq!(
        parse_arguments(""),
        Vec::<NonConstantValue>::new().wrap_ok()
    );
}

#[test]
fn a_second_value_is_an_error() {
    assert_eq!(
        parse_value("1 2"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::IntegerLiteral)
            ),
            "2"
        ),])
    );
}

#[test]
fn a_parenthesized_value_is_an_error() {
    assert_eq!(
        parse_value("(1)"),
        errors(&[(
            expected(
                Expectation::Value,
                Found::Group(OpenBracket(BracketKind::Parenthesis))
            ),
            "(1)"
        ),])
    );
}

#[test]
fn a_list_with_its_type_parses_in_order() {
    let value = parse_value("Array<Number>[1, 2]").expect("the fixture's value parses");
    let list = as_list(value.reference());
    let type_ = list
        .type_
        .as_ref()
        .expect("the fixture writes the list's type");
    assert_eq!(type_.item.name.item.0, "Array");
    assert_eq!(
        names(type_arguments(type_.item.arguments.as_ref())),
        ["Number"]
    );
    assert_eq!(list_items(list), [&integer("1"), &integer("2")]);
}

#[test]
fn a_list_without_its_type_parses() {
    let value = parse_value("[1, 2]").expect("the fixture's value parses");
    let list = as_list(value.reference());
    assert_eq!(list.type_, None);
    assert_eq!(list_items(list), [&integer("1"), &integer("2")]);
}

#[test]
fn an_empty_list_parses() {
    let value = parse_value("Array<Number>[]").expect("the fixture's value parses");
    let list = as_list(value.reference());
    let type_ = list
        .type_
        .as_ref()
        .expect("the fixture writes the list's type");
    assert_eq!(type_.item.name.item.0, "Array");
    assert_eq!(
        names(type_arguments(type_.item.arguments.as_ref())),
        ["Number"]
    );
    assert_eq!(list_items(list), Vec::<&NonConstantValue>::new());
}

#[test]
fn a_list_of_only_a_line_break_is_empty() {
    let value = parse_value("[\n]").expect("the fixture's value parses");
    let list = as_list(value.reference());
    assert_eq!(list.type_, None);
    assert_eq!(list_items(list), Vec::<&NonConstantValue>::new());
}

#[test]
fn nested_lists_parse() {
    let value = parse_value("[[1], []]").expect("the fixture's value parses");
    let items = list_items(as_list(value.reference()));
    assert_eq!(items.len(), 2);
    assert_eq!(list_items(as_list(items[0])), [&integer("1")]);
    assert_eq!(
        list_items(as_list(items[1])),
        Vec::<&NonConstantValue>::new()
    );
}

#[test]
fn a_trailing_comma_in_a_list_parses() {
    let value = parse_value("[1, 2,]").expect("the fixture's value parses");
    assert_eq!(
        list_items(as_list(value.reference())),
        [&integer("1"), &integer("2")]
    );
}

#[test]
fn list_items_may_be_separated_by_line_breaks() {
    let value = parse_value("[\n  1\n  2\n]").expect("the fixture's value parses");
    assert_eq!(
        list_items(as_list(value.reference())),
        [&integer("1"), &integer("2")]
    );
}

#[test]
fn a_comma_and_a_line_break_between_list_items_are_one_separator() {
    let value = parse_value("[1,\n2]").expect("the fixture's value parses");
    assert_eq!(
        list_items(as_list(value.reference())),
        [&integer("1"), &integer("2")]
    );
}

#[test]
fn a_doubled_comma_in_a_list_is_an_error() {
    assert_eq!(parse_value("[1,,2]"), errors(&[(comma(), ","),]));
}

#[test]
fn a_comma_before_the_first_list_item_is_an_error() {
    assert_eq!(parse_value("[,1]"), errors(&[(comma(), ","),]));
}

#[test]
fn list_items_without_a_separator_are_an_error() {
    assert_eq!(
        parse_value("[1 2]"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Bracket),
                Found::Token(NonBracketTokenKind::IntegerLiteral)
            ),
            "2"
        ),])
    );
}

#[test]
fn an_unclosed_list_is_an_error() {
    assert_eq!(
        parse_value("[1"),
        errors(&[("Unclosed '['".to_owned(), "["),])
    );
}

#[test]
fn a_closing_square_bracket_without_an_opening_one_is_an_error() {
    assert_eq!(
        parse_value("1]"),
        errors(&[("Unexpected ']'".to_owned(), "]"),])
    );
}

#[test]
fn a_list_closed_by_a_parenthesis_is_an_error() {
    assert_eq!(
        parse_value("[1)"),
        errors(&[
            ("Unclosed '['".to_owned(), "["),
            ("Unexpected ')'".to_owned(), ")"),
        ])
    );
}

#[test]
fn a_wrapper_value_parses() {
    let value = parse_value("Cursor(\"a\")").expect("the fixture's value parses");
    let entity = as_entity(value.reference());
    assert_eq!(entity.entity.item.name.item.0, "Cursor");
    assert_eq!(entity.entity.item.arguments, None);
    assert_eq!(
        wrapped_value(as_wrapped_payload(entity)),
        string("a").reference()
    );
}

#[test]
fn a_wrapper_value_with_type_arguments_parses() {
    let value = parse_value("Box<Number>(1)").expect("the fixture's value parses");
    let entity = as_entity(value.reference());
    assert_eq!(entity.entity.item.name.item.0, "Box");
    assert_eq!(
        names(type_arguments(entity.entity.item.arguments.as_ref())),
        ["Number"]
    );
    assert_eq!(
        wrapped_value(as_wrapped_payload(entity)),
        integer("1").reference()
    );
}

#[test]
fn an_empty_record_value_parses() {
    let value = parse_value("Empty {}").expect("the fixture's value parses");
    let entity = as_entity(value.reference());
    assert_eq!(entity.entity.item.name.item.0, "Empty");
    assert_eq!(record_entries(entity), vec![]);
}

#[test]
fn a_record_value_parses_in_source_order() {
    let value = parse_value("Range { to: 16, from: 1 }").expect("the fixture's value parses");
    let entity = as_entity(value.reference());
    assert_eq!(entity.entity.item.name.item.0, "Range");
    assert_eq!(entity.entity.item.arguments, None);
    assert_eq!(
        record_entries(entity),
        [("to", &integer("16")), ("from", &integer("1"))]
    );
}

#[test]
fn a_record_value_with_type_arguments_parses() {
    let value = parse_value("Lookup<Number> { found: x }").expect("the fixture's value parses");
    let entity = as_entity(value.reference());
    assert_eq!(entity.entity.item.name.item.0, "Lookup");
    assert_eq!(
        names(type_arguments(entity.entity.item.arguments.as_ref())),
        ["Number"]
    );
    assert_eq!(record_entries(entity), [("found", &variable("x"))]);
}

#[test]
fn record_value_entries_may_be_separated_by_line_breaks() {
    let value =
        parse_value("Range {\n  from: 1,\n  to: 16,\n}").expect("the fixture's value parses");
    assert_eq!(
        record_entries(as_entity(value.reference())),
        [("from", &integer("1")), ("to", &integer("16"))]
    );
}

#[test]
fn a_record_value_with_a_duplicate_key_parses() {
    let value = parse_value("Range { from: 1, from: 2 }").expect("the fixture's value parses");
    assert_eq!(
        record_entries(as_entity(value.reference())),
        [("from", &integer("1")), ("from", &integer("2"))]
    );
}

#[test]
fn a_record_entry_without_a_value_is_an_error() {
    assert_eq!(
        parse_value("Range { from }"),
        errors(&[(
            expected(
                Expectation::Token(NonBracketTokenKind::Colon),
                Found::EndOfChunk
            ),
            ""
        ),])
    );
}

#[test]
fn a_record_entry_with_a_colon_and_no_value_is_an_error() {
    assert_eq!(
        parse_value("Range { from: }"),
        errors(&[(expected(Expectation::Value, Found::EndOfChunk), ""),])
    );
}

#[test]
fn an_empty_payload_value_is_an_error() {
    assert_eq!(
        parse_value("Cursor()"),
        errors(&[(expected(Expectation::Value, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_payload_of_two_values_is_an_error() {
    assert_eq!(
        parse_value("Cursor(1, 2)"),
        errors(&[(
            expected(
                Expectation::EndOfGroup(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::IntegerLiteral)
            ),
            "2"
        ),])
    );
}

#[test]
fn a_type_without_a_constructor_is_an_error() {
    assert_eq!(
        parse_value("Option<Number>"),
        errors(&[(expected(Expectation::Constructor, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_qualified_unit_variant_parses() {
    let value = parse_value("Size.Compact").expect("the fixture's value parses");
    let variant = as_variant(value.reference());
    assert_eq!(variant.entity.item.name.item.0, "Size");
    assert_eq!(variant.entity.item.arguments, None);
    assert_eq!(variant.variant.item.0, "Compact");
    assert_eq!(variant.payload, None);
}

#[test]
fn spaces_inside_a_qualified_variant_are_ignored() {
    let value = parse_value("Size . Compact").expect("the fixture's value parses");
    let variant = as_variant(value.reference());
    assert_eq!(variant.entity.item.name.item.0, "Size");
    assert_eq!(variant.variant.item.0, "Compact");
    assert_eq!(variant.payload, None);
}

#[test]
fn a_wrapper_variant_parses() {
    let value = parse_value("Filter.Between(x)").expect("the fixture's value parses");
    let variant = as_variant(value.reference());
    assert_eq!(variant.entity.item.name.item.0, "Filter");
    assert_eq!(variant.variant.item.0, "Between");
    let payload = variant
        .payload
        .as_ref()
        .expect("the fixture writes a payload");
    assert_eq!(
        wrapped_value(payload.item.reference()),
        variable("x").reference()
    );
}

#[test]
fn a_value_may_start_with_a_type() {
    let value = parse_value("Option<Number>.Some(5)").expect("the fixture's value parses");
    let variant = as_variant(value.reference());
    assert_eq!(variant.entity.item.name.item.0, "Option");
    assert_eq!(
        names(type_arguments(variant.entity.item.arguments.as_ref())),
        ["Number"]
    );
    assert_eq!(variant.variant.item.0, "Some");
    let payload = variant
        .payload
        .as_ref()
        .expect("the fixture writes a payload");
    assert_eq!(
        wrapped_value(payload.item.reference()),
        integer("5").reference()
    );
}

#[test]
fn a_variant_value_with_its_payload_in_braces_is_an_error() {
    assert_eq!(
        parse_value("Option.Some { value: 5 }"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Group(OpenBracket(BracketKind::Brace))
            ),
            "{ value: 5 }"
        ),])
    );
}

#[test]
fn a_line_break_after_the_period_of_a_variant_is_an_error() {
    assert_eq!(
        parse_value("Size.\nCompact"),
        errors(&[(expected(Expectation::Variant, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_period_without_a_variant_name_is_an_error() {
    assert_eq!(
        parse_value("Size."),
        errors(&[(expected(Expectation::Variant, Found::EndOfChunk), ""),])
    );
}

#[test]
fn a_second_period_after_a_variant_is_an_error() {
    assert_eq!(
        parse_value("Size.Compact.Full"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::Period)
            ),
            "."
        ),])
    );
}

#[test]
fn a_variant_value_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_value("Option.Some[5]"),
        errors(&[(
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Group(OpenBracket(BracketKind::Bracket))
            ),
            "[5]"
        ),])
    );
}

#[test]
fn a_value_that_leaves_its_type_arguments_out_has_no_type_argument_list() {
    let value = parse_value("Option.Some(5)").expect("the fixture's value parses");
    let variant = as_variant(value.reference());
    assert_eq!(variant.entity.item.name.item.0, "Option");
    assert_eq!(variant.entity.item.arguments, None);
    assert_eq!(variant.variant.item.0, "Some");
    let payload = variant
        .payload
        .as_ref()
        .expect("the fixture writes a payload");
    assert_eq!(
        wrapped_value(payload.item.reference()),
        integer("5").reference()
    );
}

#[test]
fn a_list_after_its_type_name_parses_without_type_arguments() {
    let value = parse_value("Array[1]").expect("the fixture's value parses");
    let list = as_list(value.reference());
    let type_ = list
        .type_
        .as_ref()
        .expect("the fixture writes the list's type");
    assert_eq!(type_.item.name.item.0, "Array");
    assert_eq!(type_.item.arguments, None);
    assert_eq!(list_items(list), [&integer("1")]);
}

#[test]
fn empty_type_arguments_of_a_value_are_an_error() {
    assert_eq!(
        parse_value("Option<>.None"),
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

// Every list allows a trailing comma.

#[test]
fn a_trailing_comma_parses_in_each_type_parameter_list() {
    let declaration =
        parse_declaration("entity Pair<A, B,>").expect("the fixture's declaration parses");
    assert_eq!(
        type_parameters(declaration.type_parameters.as_ref()),
        ["A", "B"]
    );
    let field = parse_field("field<T,> Page<T>.first<U,>(item: U,) to T")
        .expect("the fixture's field parses");
    assert_eq!(
        type_parameters(field.parent_type_parameters.as_ref()),
        ["T"]
    );
    assert_eq!(type_parameters(field.type_parameters.as_ref()), ["U"]);
    assert_eq!(
        field
            .variable_definitions
            .as_ref()
            .map(|parameters| parameters.item.slots.len()),
        1.wrap_some()
    );
}

#[test]
fn a_trailing_comma_parses_in_a_record_value_and_an_argument_list() {
    let arguments =
        parse_arguments("Range { from: 1, }, 2,").expect("the fixture's arguments parse");
    assert_eq!(arguments.len(), 2);
    let entity = as_entity(arguments[0].reference());
    assert_eq!(entity.entity.item.name.item.0, "Range");
    assert_eq!(record_entries(entity), [("from", &integer("1"))]);
    assert_eq!(arguments[1], integer("2"));
}

#[test]
fn a_trailing_comma_parses_in_a_selection_set_and_in_type_arguments_of_a_selection() {
    let parsed = parse_iso_literal("field Root.t { a<Number,>, b, }");
    assert_eq!(parsed.errors, vec![]);
}

#[test]
fn a_trailing_comma_parses_in_a_directive_argument_list() {
    let parsed = parse_iso_literal("field Root.t @loadable(1,) { a }");
    assert_eq!(parsed.errors, vec![]);
}

#[test]
fn a_trailing_comma_parses_in_the_type_arguments_of_an_entrypoint() {
    let parsed = parse_iso_literal("entrypoint Page<Number,>.sum<String,>");
    assert_eq!(parsed.errors, vec![]);
}

// A malformed item of a list leaves the other items parsed.

#[test]
fn a_malformed_parameter_leaves_the_next_parameter_parsed() {
    let literal = "field Root.t(a: Option<>, b: Cursor)";
    let parsed = parse_iso_literal(literal);
    let parameters = selectable_of(parsed.reference())
        .variable_definitions
        .as_ref()
        .expect("the field writes parameters");
    assert!(parameters.item.slots[0].item.is_err());
    assert!(parameters.item.slots[1].item.is_ok());
    assert_eq!(
        errors_of(literal),
        (
            expected(Expectation::TypeAnnotation, Found::EndOfChunk),
            String::new()
        )
            .wrap_vec()
    );
}

#[test]
fn a_variant_with_leftover_leaves_the_next_variant_parsed() {
    let literal = "enum Size { Compact Full, Large }";
    let parsed = parse_iso_literal(literal);
    let Some(EntityBody::Enum(variants)) = entity_of(parsed.reference())
        .body
        .as_ref()
        .map(|body| &body.item)
    else {
        panic!("the declaration is an enum")
    };
    let first = variants.slots[0].item.as_ref().expect("Compact parses");
    assert!(first.extra.is_some());
    assert!(variants.slots[1].item.is_ok());
    assert_eq!(
        errors_of(literal),
        (
            expected(
                Expectation::Separator(BracketKind::Brace),
                Found::Token(NonBracketTokenKind::Identifier)
            ),
            "Full".to_owned()
        )
            .wrap_vec()
    );
}

#[test]
fn a_malformed_argument_leaves_the_next_argument_parsed() {
    let literal = "field Root.t { t(Size., 2) }";
    let parsed = parse_iso_literal(literal);
    let arguments = selection_of(parsed.reference())
        .arguments
        .as_ref()
        .expect("the selection passes arguments");
    assert!(arguments.item.slots[0].item.is_err());
    let second = arguments.item.slots[1]
        .item
        .as_ref()
        .expect("the second argument parses");
    assert_eq!(second.extra, None);
    assert_eq!(&literal[second.item.location.as_usize_range()], "2");
    assert_eq!(
        errors_of(literal),
        (
            expected(Expectation::Variant, Found::EndOfChunk),
            String::new()
        )
            .wrap_vec()
    );
}

// Each name of the iso syntax is a node.

/// The node of the name `name` in `literal`, which writes it once.
fn node_of<'a>(
    parsed: &'a crate::ParsedIsoLiteral,
    literal: &str,
    name: &str,
) -> IsographResolutionNode<'a> {
    let start = literal.find(name).expect("the literal writes the name") as u32;
    resolve_offset(parsed, Span::new(start, start + name.len() as u32)).expect("the literal parses")
}

#[test]
fn a_type_argument_name_resolves_to_its_type_in_the_argument_slot() {
    let literal = "field Root.t(x: Option<Page<Number>>)";
    let parsed = parse_iso_literal(literal);
    assert!(matches!(
        node_of(parsed.reference(), literal, "Number"),
        IsographResolutionNode::EntityNameWrapper(PositionResolutionPath {
            parent: EntityNameWrapperParent::TypeAnnotation(PositionResolutionPath {
                parent: TypeAnnotationParent::TypeArgumentSlot(_),
                ..
            }),
            ..
        })
    ));
}

#[test]
fn a_type_parameter_name_resolves_to_the_parameter_list_of_its_declaration() {
    let literal = "entity Pair<T, E>";
    let parsed = parse_iso_literal(literal);
    assert!(matches!(
        node_of(parsed.reference(), literal, "E"),
        IsographResolutionNode::TypeParameterNameWrapper(PositionResolutionPath {
            parent: PositionResolutionPath {
                parent: PositionResolutionPath {
                    parent: TypeParameterListParent::EntityDeclaration(_),
                    ..
                },
                ..
            },
            ..
        })
    ));
}

#[test]
fn a_variant_name_in_a_value_resolves_to_the_variant_value() {
    let literal = "field Root.t { t(Size.Compact) }";
    let parsed = parse_iso_literal(literal);
    assert!(matches!(
        node_of(parsed.reference(), literal, "Compact"),
        IsographResolutionNode::VariantNameWrapper(PositionResolutionPath {
            parent: VariantNameWrapperParent::Value(_),
            ..
        })
    ));
}

#[test]
fn a_key_of_a_record_value_resolves_to_its_entry() {
    let literal = "field Root.t { t(Range { from: 1 }) }";
    let parsed = parse_iso_literal(literal);
    assert!(matches!(
        node_of(parsed.reference(), literal, "from"),
        IsographResolutionNode::ValueKeyNameWrapper(PositionResolutionPath {
            parent: ValueKeyNameWrapperParent::ObjectEntry(_),
            ..
        })
    ));
}

#[test]
fn a_variant_name_in_an_enum_resolves_to_the_variant_declaration() {
    let literal = "enum Size { Compact }";
    let parsed = parse_iso_literal(literal);
    assert!(matches!(
        node_of(parsed.reference(), literal, "Compact"),
        IsographResolutionNode::VariantNameWrapper(PositionResolutionPath {
            parent: VariantNameWrapperParent::Declaration(_),
            ..
        })
    ));
}

// The parser records a semantic token for each part of the iso syntax.

#[test]
fn the_tokens_of_a_generic_declaration() {
    let literal = "enum Option<T> { Some(T), None }";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "enum"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                "Option",
            ),
            (IsographSemanticToken::AngleBracket, "<"),
            (IsographSemanticToken::TypeParameter, "T"),
            (IsographSemanticToken::AngleBracket, ">"),
            (IsographSemanticToken::Brace, "{"),
            (
                IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
                "Some",
            ),
            (IsographSemanticToken::Parenthesis, "("),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "T",
            ),
            (IsographSemanticToken::Parenthesis, ")"),
            (
                IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
                "None",
            ),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}

#[test]
fn the_tokens_of_a_record_declaration() {
    let literal = "struct Range<T> { from: T }";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "struct"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                "Range",
            ),
            (IsographSemanticToken::AngleBracket, "<"),
            (IsographSemanticToken::TypeParameter, "T"),
            (IsographSemanticToken::AngleBracket, ">"),
            (IsographSemanticToken::Brace, "{"),
            (IsographSemanticToken::ObjectKey, "from"),
            (IsographSemanticToken::Colon, ":"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "T",
            ),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}

#[test]
fn the_tokens_of_a_variant_value_and_a_float() {
    let literal = "field Root.t { t(Size.Compact, 1.5) }";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "field"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "Root",
            ),
            (IsographSemanticToken::Period, "."),
            (
                IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                "t",
            ),
            (IsographSemanticToken::Brace, "{"),
            (
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "t",
            ),
            (IsographSemanticToken::Parenthesis, "("),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "Size",
            ),
            (IsographSemanticToken::Period, "."),
            (
                IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
                "Compact",
            ),
            (IsographSemanticToken::Float, "1.5"),
            (IsographSemanticToken::Parenthesis, ")"),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}

// The formatter writes a type on one line.

#[test]
fn the_formatter_writes_angle_groups_on_one_line() {
    let literal = "field<T>  Page< T >.contains< U , V >( item : Result< T , U > )";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        format_recorded(literal, parsed.tokens.as_slice()),
        "\n  field<T> Page<T>.contains<U, V>(\n    item: Result<T, U>,\n  )\n"
    );
}

// A list records a malformed item, leftover, an extra item of a wrapped
// payload and a comma without an item, and the other items parse.

#[test]
fn a_malformed_variant_leaves_the_next_variant_parsed() {
    let literal = "enum Size { 1, Full }";
    let parsed = parse_iso_literal(literal);
    let Some(EntityBody::Enum(variants)) = entity_of(parsed.reference())
        .body
        .as_ref()
        .map(|body| &body.item)
    else {
        panic!("the declaration is an enum")
    };
    assert!(variants.slots[0].item.is_err());
    assert_eq!(
        parsed_item(variants.slots[1].reference()).name.item.0,
        "Full"
    );
    assert_eq!(
        errors_of(literal),
        (
            expected(
                Expectation::VariantDeclaration,
                Found::Token(NonBracketTokenKind::IntegerLiteral)
            ),
            "1".to_owned()
        )
            .wrap_vec()
    );
}

#[test]
fn a_second_type_in_a_wrapped_payload_is_recorded_as_extra() {
    let literal = "struct Cursor(String, Number)";
    let parsed = parse_iso_literal(literal);
    let Some(EntityBody::Wrapper(wrapped)) = entity_of(parsed.reference())
        .body
        .as_ref()
        .map(|body| &body.item)
    else {
        panic!("the declaration is a wrapper struct")
    };
    assert_eq!(wrapped_type(wrapped).name.item.0, "String");
    assert_eq!(
        wrapped
            .extra
            .iter()
            .map(|extra| extra.location)
            .collect::<Vec<_>>(),
        span_of(literal, "Number").wrap_vec()
    );
}

#[test]
fn a_doubled_comma_in_an_enum_declaration_is_recorded_and_both_variants_parse() {
    let literal = "enum Size { Compact,, Full }";
    let parsed = parse_iso_literal(literal);
    let Some(EntityBody::Enum(variants_list)) = entity_of(parsed.reference())
        .body
        .as_ref()
        .map(|body| &body.item)
    else {
        panic!("the declaration is an enum")
    };
    assert_eq!(
        variant_names(variants(variants_list).as_slice()),
        ["Compact", "Full"]
    );
    assert_eq!(
        variants_list
            .commas_without_item
            .iter()
            .map(|comma| &literal[comma.0.as_usize_range()])
            .collect::<Vec<_>>(),
        [","]
    );
}

#[test]
fn a_name_after_the_type_of_a_parameter_is_leftover_of_its_slot() {
    let literal = "field Root.t(a: Number String)";
    let parsed = parse_iso_literal(literal);
    let parameters = selectable_of(parsed.reference())
        .variable_definitions
        .as_ref()
        .expect("the field writes parameters");
    let slot = parameters.item.slots[0]
        .item
        .as_ref()
        .expect("the parameter parses");
    assert_eq!(slot.item.item.type_.item.name.item.0, "Number");
    assert_eq!(
        slot.extra.as_ref().map(|extra| extra.location),
        span_of(literal, "String").wrap_some()
    );
}

#[test]
fn a_doubled_comma_in_parameters_is_recorded_and_both_parameters_parse() {
    let literal = "field Root.t(a: Number,, b: Number)";
    let parsed = parse_iso_literal(literal);
    let parameters = selectable_of(parsed.reference())
        .variable_definitions
        .as_ref()
        .expect("the field writes parameters");
    assert_eq!(
        parameters
            .item
            .slots
            .iter()
            .map(|slot| parsed_item(slot).name.item.0.lookup())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
    assert_eq!(
        parameters
            .item
            .commas_without_item
            .iter()
            .map(|comma| &literal[comma.0.as_usize_range()])
            .collect::<Vec<_>>(),
        [","]
    );
}

#[test]
fn a_second_value_in_an_argument_is_leftover_of_its_slot() {
    let literal = "field Root.t { t(1 2) }";
    let parsed = parse_iso_literal(literal);
    let arguments = selection_of(parsed.reference())
        .arguments
        .as_ref()
        .expect("the selection passes arguments");
    let slot = arguments.item.slots[0]
        .item
        .as_ref()
        .expect("the argument parses");
    assert_eq!(slot.item.item.0.item, integer("1"));
    assert_eq!(
        slot.extra.as_ref().map(|extra| extra.location),
        span_of(literal, "2").wrap_some()
    );
}

#[test]
fn a_second_value_in_a_wrapped_value_is_recorded_as_extra() {
    let literal = "field Root.t { t(Cursor(1, 2)) }";
    let parsed = parse_iso_literal(literal);
    let arguments = selection_of(parsed.reference())
        .arguments
        .as_ref()
        .expect("the selection passes arguments");
    let entity = as_entity(&parsed_item(arguments.item.slots[0].reference()).0.item);
    let wrapped = as_wrapped_payload(entity);
    assert_eq!(wrapped_value(wrapped), integer("1").reference());
    assert_eq!(
        wrapped
            .extra
            .iter()
            .map(|extra| extra.location)
            .collect::<Vec<_>>(),
        span_of(literal, "2").wrap_vec()
    );
}

#[test]
fn a_doubled_comma_in_arguments_is_recorded_and_both_arguments_parse() {
    let literal = "field Root.t { t(1,, 2) }";
    let parsed = parse_iso_literal(literal);
    let arguments = selection_of(parsed.reference())
        .arguments
        .as_ref()
        .expect("the selection passes arguments");
    assert_eq!(
        arguments
            .item
            .slots
            .iter()
            .map(|slot| parsed_item(slot).0.item.reference())
            .collect::<Vec<_>>(),
        [&integer("1"), &integer("2")]
    );
    assert_eq!(
        arguments
            .item
            .commas_without_item
            .iter()
            .map(|comma| &literal[comma.0.as_usize_range()])
            .collect::<Vec<_>>(),
        [","]
    );
}

/// The errors of `literal`, each with the text that its span covers.
fn errors_of(literal: &str) -> Errors {
    parse_iso_literal(literal)
        .errors
        .iter()
        .map(|error| {
            (
                error.item.to_string(),
                literal[error.location.as_usize_range()].to_string(),
            )
        })
        .collect()
}

/// The item of `parsed`, whose literal's declaration parses.
fn item_of(parsed: &crate::ParsedIsoLiteral) -> &IsoLiteralItem {
    parsed
        .item
        .as_ref()
        .expect("the literal's declaration parses")
        .item
        .item
        .item
        .reference()
}

/// The declaration of `parsed`, whose literal is an entity, struct or enum
/// declaration.
fn entity_of(parsed: &crate::ParsedIsoLiteral) -> &crate::EntityDeclaration {
    match item_of(parsed) {
        IsoLiteralItem::Entity(declaration) => declaration,
        item => panic!("expected a declaration, got {item:?}"),
    }
}

/// The declaration of `parsed`, whose literal is a field.
fn selectable_of(parsed: &crate::ParsedIsoLiteral) -> &crate::SelectableDeclaration {
    match item_of(parsed) {
        IsoLiteralItem::Selectable(declaration) => declaration,
        item => panic!("expected a field, got {item:?}"),
    }
}

/// The first selection of `parsed`, whose literal is a field with a
/// selection set whose first selection parses.
fn selection_of(parsed: &crate::ParsedIsoLiteral) -> &crate::Selection {
    selectable_of(parsed)
        .selection_set
        .as_ref()
        .expect("the field writes a selection set")
        .item
        .0[0]
        .item
        .as_ref()
        .expect("the first selection parses")
        .item
        .item
        .reference()
}
