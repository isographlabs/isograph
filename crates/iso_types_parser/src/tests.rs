use std::ops::Range;

use iso_types::{
    BooleanLiteral, ConstructorPayload, DeclarationBody, EntityDeclaration, EntityName,
    EntityValue, FloatLiteral, IntegerLiteral, ListValue, PayloadDeclaration, QualifiedVariant,
    RecordEntry, RecordKey, StringLiteral, TypeParameterName, Value, ValueEntry, VariableName,
    VariantDeclaration, VariantName, VariantValue, WrittenType, WrittenValueType,
};
use nonempty::NonEmpty;
use prelude::Postfix;

use crate::{
    Bracket, Expectation, ExpectedFound, Found, ParseError, ParseProblem, TokenKind,
    parse_declarations, parse_type, parse_value,
};

fn parse_error<T>(span: Range<usize>, problem: ParseProblem) -> Result<T, ParseError> {
    ParseError { span, problem }.wrap_err()
}

fn expected(expected: Expectation, found: Found) -> ParseProblem {
    ParseProblem::Expected(ExpectedFound { expected, found })
}

fn written(name: &str, arguments: Vec<WrittenType>) -> WrittenType {
    WrittenType {
        name: EntityName(name.to_string()),
        arguments,
    }
}

fn named(name: &str) -> WrittenType {
    written(name, vec![])
}

fn declaration(name: &str, type_parameters: Vec<&str>, body: DeclarationBody) -> EntityDeclaration {
    EntityDeclaration {
        name: EntityName(name.to_string()),
        type_parameters: type_parameters
            .into_iter()
            .map(|parameter| TypeParameterName(parameter.to_string()))
            .collect(),
        body,
    }
}

fn wrapper(payload: WrittenType) -> DeclarationBody {
    DeclarationBody::Payload(PayloadDeclaration::Wrapper(payload))
}

fn record(entries: Vec<(&str, WrittenType)>) -> DeclarationBody {
    DeclarationBody::Payload(PayloadDeclaration::Record(
        entries
            .into_iter()
            .map(|(key, type_)| RecordEntry {
                key: RecordKey(key.to_string()),
                type_,
            })
            .collect(),
    ))
}

fn enumeration(variants: Vec<VariantDeclaration>) -> DeclarationBody {
    DeclarationBody::Enum(variants)
}

fn unit_variant(name: &str) -> VariantDeclaration {
    VariantDeclaration {
        name: VariantName(name.to_string()),
        payload: None,
    }
}

fn payload_variant(name: &str, payload: WrittenType) -> VariantDeclaration {
    VariantDeclaration {
        name: VariantName(name.to_string()),
        payload: payload.wrap_some(),
    }
}

fn variable(name: &str) -> Value {
    Value::Variable(VariableName(name.to_string()))
}

fn integer(text: &str) -> Value {
    Value::Integer(IntegerLiteral(text.to_string()))
}

fn string(text: &str) -> Value {
    Value::String(StringLiteral(text.to_string()))
}

/// The type of a value that leaves its type arguments out, or that takes
/// none.
fn named_value_type(name: &str) -> WrittenValueType {
    WrittenValueType {
        name: EntityName(name.to_string()),
        arguments: None,
    }
}

fn applied_value_type(name: &str, arguments: NonEmpty<WrittenType>) -> WrittenValueType {
    WrittenValueType {
        name: EntityName(name.to_string()),
        arguments: arguments.wrap_some(),
    }
}

fn list(type_: Option<WrittenValueType>, items: Vec<Value>) -> Value {
    Value::List(ListValue { type_, items })
}

fn float_value(text: &str) -> Value {
    Value::Float(FloatLiteral(text.to_string()))
}

fn entries(entries: Vec<(&str, Value)>) -> ConstructorPayload {
    ConstructorPayload::Record(
        entries
            .into_iter()
            .map(|(key, value)| ValueEntry {
                key: RecordKey(key.to_string()),
                value,
            })
            .collect(),
    )
}

fn wrapped(entity: WrittenValueType, payload: Value) -> Value {
    Value::Entity(EntityValue {
        entity,
        payload: ConstructorPayload::Wrapped(payload.boxed()),
    })
}

fn record_value(entity: WrittenValueType, record_entries: Vec<(&str, Value)>) -> Value {
    Value::Entity(EntityValue {
        entity,
        payload: entries(record_entries),
    })
}

fn qualified(entity: WrittenValueType, variant: &str) -> QualifiedVariant {
    QualifiedVariant {
        entity,
        variant: VariantName(variant.to_string()),
    }
}

fn unit_variant_value(entity: WrittenValueType, variant: &str) -> Value {
    Value::Variant(VariantValue {
        variant: qualified(entity, variant),
        payload: None,
    })
}

fn wrapped_variant_value(entity: WrittenValueType, variant: &str, payload: Value) -> Value {
    Value::Variant(VariantValue {
        variant: qualified(entity, variant),
        payload: payload.boxed().wrap_some(),
    })
}

// Types

#[test]
fn a_name_parses_as_a_type() {
    assert_eq!(parse_type("Number"), named("Number").wrap_ok());
}

#[test]
fn type_arguments_parse_in_order() {
    assert_eq!(
        parse_type("Result<Number, String>"),
        written("Result", vec![named("Number"), named("String")]).wrap_ok()
    );
}

#[test]
fn adjacent_closing_angle_brackets_close_nested_type_arguments() {
    assert_eq!(
        parse_type("Option<Option<Number>>"),
        written(
            "Option",
            written("Option", named("Number").wrap_vec()).wrap_vec()
        )
        .wrap_ok()
    );
}

#[test]
fn spaces_around_angle_brackets_are_ignored() {
    assert_eq!(
        parse_type("Option < Number >"),
        written("Option", named("Number").wrap_vec()).wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_type_arguments_parses() {
    assert_eq!(
        parse_type("Result<Number, String,>"),
        written("Result", vec![named("Number"), named("String")]).wrap_ok()
    );
}

#[test]
fn true_parses_as_a_type_name() {
    assert_eq!(parse_type("true"), named("true").wrap_ok());
}

#[test]
fn empty_type_arguments_are_an_error() {
    assert_eq!(
        parse_type("Array<>"),
        parse_error(
            6..7,
            expected(Expectation::Type, Found::Token(TokenKind::GreaterThan))
        )
    );
}

#[test]
fn type_arguments_without_a_separator_are_an_error() {
    assert_eq!(
        parse_type("Result<Number String>"),
        parse_error(
            14..20,
            expected(
                Expectation::TypeArgumentSeparator,
                Found::Token(TokenKind::Identifier)
            )
        )
    );
}

#[test]
fn unclosed_type_arguments_are_an_error() {
    assert_eq!(
        parse_type("Option<Number"),
        parse_error(
            13..13,
            expected(Expectation::TypeArgumentSeparator, Found::EndOfInput)
        )
    );
}

#[test]
fn a_doubled_comma_in_type_arguments_is_an_error() {
    assert_eq!(
        parse_type("Result<Number,, String>"),
        parse_error(14..15, ParseProblem::CommaWithoutItem)
    );
}

#[test]
fn an_empty_type_is_an_error() {
    assert_eq!(
        parse_type(""),
        parse_error(0..0, expected(Expectation::Type, Found::EndOfInput))
    );
}

#[test]
fn a_qualified_variant_is_not_a_type() {
    assert_eq!(
        parse_type("Size.Compact"),
        parse_error(
            4..5,
            expected(Expectation::EndOfInput, Found::Token(TokenKind::Period))
        )
    );
}

#[test]
fn a_name_after_a_type_is_an_error() {
    assert_eq!(
        parse_type("Number String"),
        parse_error(
            7..13,
            expected(Expectation::EndOfInput, Found::Token(TokenKind::Identifier))
        )
    );
}

// Declarations

#[test]
fn an_empty_source_has_no_declarations() {
    assert_eq!(
        parse_declarations(""),
        Vec::<EntityDeclaration>::new().wrap_ok()
    );
}

#[test]
fn line_breaks_alone_have_no_declarations() {
    assert_eq!(
        parse_declarations("\n\n"),
        Vec::<EntityDeclaration>::new().wrap_ok()
    );
}

#[test]
fn an_opaque_declaration_parses() {
    assert_eq!(
        parse_declarations("entity Clock"),
        declaration("Clock", vec![], DeclarationBody::Opaque)
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn type_parameters_parse_in_order() {
    assert_eq!(
        parse_declarations("entity Handle<A, B>"),
        declaration("Handle", vec!["A", "B"], DeclarationBody::Opaque)
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn a_wrapper_declaration_parses() {
    assert_eq!(
        parse_declarations("struct Cursor(String)"),
        declaration("Cursor", vec![], wrapper(named("String")))
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn a_record_declaration_parses() {
    assert_eq!(
        parse_declarations("struct User { name: String, nick: Option<String> }"),
        declaration(
            "User",
            vec![],
            record(vec![
                ("name", named("String")),
                ("nick", written("Option", named("String").wrap_vec()))
            ])
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn record_keys_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_declarations("struct User {\n  name: String\n  nick: Option<String>\n}"),
        declaration(
            "User",
            vec![],
            record(vec![
                ("name", named("String")),
                ("nick", written("Option", named("String").wrap_vec()))
            ])
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_a_record_declaration_parses() {
    assert_eq!(
        parse_declarations("struct User { name: String, }"),
        declaration("User", vec![], record(("name", named("String")).wrap_vec()))
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn an_empty_record_declaration_parses() {
    assert_eq!(
        parse_declarations("struct Foo {}"),
        declaration("Foo", vec![], record(vec![]))
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn an_enum_declaration_parses() {
    assert_eq!(
        parse_declarations("enum Size { Compact, Full }"),
        declaration(
            "Size",
            vec![],
            enumeration(vec![unit_variant("Compact"), unit_variant("Full")])
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn enum_variants_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_declarations("enum Size {\n  Compact\n  Full\n}"),
        declaration(
            "Size",
            vec![],
            enumeration(vec![unit_variant("Compact"), unit_variant("Full")])
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_an_enum_declaration_parses() {
    assert_eq!(
        parse_declarations("enum Size { Compact, }"),
        declaration(
            "Size",
            vec![],
            enumeration(unit_variant("Compact").wrap_vec())
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn enum_variants_with_payloads_parse() {
    assert_eq!(
        parse_declarations("enum Shape { Circle(Number), Rect(Rect), Point }"),
        declaration(
            "Shape",
            vec![],
            enumeration(vec![
                payload_variant("Circle", named("Number")),
                payload_variant("Rect", named("Rect")),
                unit_variant("Point")
            ])
        )
        .wrap_vec()
        .wrap_ok()
    );
}

#[test]
fn declarations_on_separate_lines_parse_in_order() {
    assert_eq!(
        parse_declarations("\nstruct A(Number)\n\nentity B\n"),
        vec![
            declaration("A", vec![], wrapper(named("Number"))),
            declaration("B", vec![], DeclarationBody::Opaque)
        ]
        .wrap_ok()
    );
}

#[test]
fn an_entity_named_entity_parses() {
    assert_eq!(
        parse_declarations("entity entity"),
        declaration("entity", vec![], DeclarationBody::Opaque)
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn two_declarations_on_one_line_are_an_error() {
    assert_eq!(
        parse_declarations("struct A(Number) struct B(Number)"),
        parse_error(
            17..23,
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(TokenKind::Identifier)
            )
        )
    );
}

#[test]
fn a_declaration_without_the_keyword_is_an_error() {
    assert_eq!(
        parse_declarations("Cursor(String)"),
        parse_error(
            0..6,
            expected(
                Expectation::DeclarationKeyword,
                Found::Token(TokenKind::Identifier)
            )
        )
    );
}

#[test]
fn a_declaration_without_a_name_is_an_error() {
    assert_eq!(
        parse_declarations("entity"),
        parse_error(6..6, expected(Expectation::Name, Found::EndOfInput))
    );
}

#[test]
fn an_opaque_declaration_with_a_wrapper_payload_is_an_error() {
    assert_eq!(
        parse_declarations("entity Cursor(String)"),
        parse_error(
            13..14,
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(TokenKind::Open(Bracket::Parenthesis))
            )
        )
    );
}

#[test]
fn an_opaque_declaration_with_a_record_payload_is_an_error() {
    assert_eq!(
        parse_declarations("entity User { name: String }"),
        parse_error(
            12..13,
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(TokenKind::Open(Bracket::Brace))
            )
        )
    );
}

#[test]
fn a_struct_without_a_payload_is_an_error() {
    assert_eq!(
        parse_declarations("struct Foo"),
        parse_error(10..10, expected(Expectation::Payload, Found::EndOfInput))
    );
}

#[test]
fn a_struct_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_declarations("struct Foo[Number]"),
        parse_error(
            10..11,
            expected(
                Expectation::Payload,
                Found::Token(TokenKind::Open(Bracket::Square))
            )
        )
    );
}

#[test]
fn an_enum_without_braces_is_an_error() {
    assert_eq!(
        parse_declarations("enum Size"),
        parse_error(9..9, expected(Expectation::OpenBrace, Found::EndOfInput))
    );
}

#[test]
fn an_enum_without_variants_parses() {
    assert_eq!(
        parse_declarations("enum Void {}"),
        declaration("Void", vec![], enumeration(vec![]))
            .wrap_vec()
            .wrap_ok()
    );
}

#[test]
fn variants_without_a_separator_are_an_error() {
    assert_eq!(
        parse_declarations("enum Size { Compact Full }"),
        parse_error(
            20..24,
            expected(
                Expectation::ItemSeparator,
                Found::Token(TokenKind::Identifier)
            )
        )
    );
}

#[test]
fn a_record_key_in_an_enum_is_an_error() {
    assert_eq!(
        parse_declarations("enum Size { a: Number }"),
        parse_error(
            13..14,
            expected(Expectation::ItemSeparator, Found::Token(TokenKind::Colon))
        )
    );
}

#[test]
fn a_record_variant_declaration_is_an_error() {
    assert_eq!(
        parse_declarations("enum Shape { Rect { w: Number } }"),
        parse_error(
            18..19,
            expected(
                Expectation::ItemSeparator,
                Found::Token(TokenKind::Open(Bracket::Brace))
            )
        )
    );
}

#[test]
fn a_variant_declaration_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_declarations("enum Shape { Circle[Number] }"),
        parse_error(
            19..20,
            expected(
                Expectation::ItemSeparator,
                Found::Token(TokenKind::Open(Bracket::Square))
            )
        )
    );
}

#[test]
fn a_record_key_without_a_type_is_an_error() {
    assert_eq!(
        parse_declarations("struct User { name }"),
        parse_error(
            19..20,
            expected(
                Expectation::Colon,
                Found::Token(TokenKind::Close(Bracket::Brace))
            )
        )
    );
}

#[test]
fn a_record_key_with_a_colon_and_no_type_is_an_error() {
    assert_eq!(
        parse_declarations("struct User { name: }"),
        parse_error(
            20..21,
            expected(
                Expectation::Type,
                Found::Token(TokenKind::Close(Bracket::Brace))
            )
        )
    );
}

#[test]
fn an_empty_payload_is_an_error() {
    assert_eq!(
        parse_declarations("struct Cursor()"),
        parse_error(
            14..15,
            expected(
                Expectation::Type,
                Found::Token(TokenKind::Close(Bracket::Parenthesis))
            )
        )
    );
}

#[test]
fn a_payload_of_two_types_is_an_error() {
    assert_eq!(
        parse_declarations("struct Cursor(Number, Number)"),
        parse_error(
            20..21,
            expected(Expectation::EndOfGroup, Found::Token(TokenKind::Comma))
        )
    );
}

#[test]
fn an_unclosed_parenthesis_is_an_error() {
    assert_eq!(
        parse_declarations("struct Cursor(String"),
        parse_error(13..14, ParseProblem::UnclosedBracket(Bracket::Parenthesis))
    );
}

#[test]
fn an_extra_closing_parenthesis_is_an_error() {
    assert_eq!(
        parse_declarations("struct Cursor(String))"),
        parse_error(21..22, ParseProblem::UnmatchedCloser(Bracket::Parenthesis))
    );
}

#[test]
fn a_doubled_comma_in_a_record_declaration_is_an_error() {
    assert_eq!(
        parse_declarations("struct User { name: String,, nick: String }"),
        parse_error(27..28, ParseProblem::CommaWithoutItem)
    );
}

#[test]
fn a_comma_before_the_first_record_key_is_an_error() {
    assert_eq!(
        parse_declarations("struct User { , name: String }"),
        parse_error(14..15, ParseProblem::CommaWithoutItem)
    );
}

// Values

#[test]
fn a_name_parses_as_a_variable() {
    assert_eq!(parse_value("x"), variable("x").wrap_ok());
}

#[test]
fn true_and_false_parse_as_booleans_and_not_as_variables() {
    assert_eq!(
        parse_value("true"),
        Value::Boolean(BooleanLiteral::True).wrap_ok()
    );
    assert_eq!(
        parse_value("false"),
        Value::Boolean(BooleanLiteral::False).wrap_ok()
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
        parse_error(0..2, ParseProblem::LeadingZero)
    );
}

#[test]
fn a_negative_leading_zero_is_an_error() {
    assert_eq!(
        parse_value("-01"),
        parse_error(0..3, ParseProblem::LeadingZero)
    );
}

#[test]
fn a_float_without_an_integer_part_is_an_error() {
    assert_eq!(
        parse_value(".5"),
        parse_error(0..2, ParseProblem::MissingIntegerPart)
    );
}

#[test]
fn a_letter_after_a_number_is_an_error() {
    assert_eq!(
        parse_value("1a"),
        parse_error(0..2, ParseProblem::TrailingCharacters)
    );
}

#[test]
fn a_period_after_a_number_is_an_error() {
    assert_eq!(
        parse_value("1."),
        parse_error(0..2, ParseProblem::TrailingCharacters)
    );
}

#[test]
fn a_minus_sign_apart_from_its_number_is_an_error() {
    assert_eq!(
        parse_value("- 1"),
        parse_error(0..1, ParseProblem::UnsupportedCharacter)
    );
}

#[test]
fn a_dollar_sign_is_an_error() {
    assert_eq!(
        parse_value("$x"),
        parse_error(0..1, ParseProblem::UnsupportedCharacter)
    );
}

#[test]
fn an_unterminated_string_is_an_error() {
    assert_eq!(
        parse_value("\"abc"),
        parse_error(0..4, ParseProblem::UnterminatedString)
    );
}

#[test]
fn an_empty_value_is_an_error() {
    assert_eq!(
        parse_value(""),
        parse_error(0..0, expected(Expectation::Value, Found::EndOfInput))
    );
}

#[test]
fn a_second_value_is_an_error() {
    assert_eq!(
        parse_value("1 2"),
        parse_error(
            2..3,
            expected(Expectation::EndOfInput, Found::Token(TokenKind::Integer))
        )
    );
}

#[test]
fn a_parenthesized_value_is_an_error() {
    assert_eq!(
        parse_value("(1)"),
        parse_error(
            0..1,
            expected(
                Expectation::Value,
                Found::Token(TokenKind::Open(Bracket::Parenthesis))
            )
        )
    );
}

#[test]
fn a_list_with_its_type_parses_in_order() {
    assert_eq!(
        parse_value("Array<Number>[1, 2]"),
        list(
            applied_value_type("Array", NonEmpty::new(named("Number"))).wrap_some(),
            vec![integer("1"), integer("2")]
        )
        .wrap_ok()
    );
}

#[test]
fn a_list_without_its_type_parses() {
    assert_eq!(
        parse_value("[1, 2]"),
        list(None, vec![integer("1"), integer("2")]).wrap_ok()
    );
}

#[test]
fn an_empty_list_parses() {
    assert_eq!(
        parse_value("Array<Number>[]"),
        list(
            applied_value_type("Array", NonEmpty::new(named("Number"))).wrap_some(),
            vec![]
        )
        .wrap_ok()
    );
}

#[test]
fn a_list_of_only_a_line_break_is_empty() {
    assert_eq!(parse_value("[\n]"), list(None, vec![]).wrap_ok());
}

#[test]
fn nested_lists_parse() {
    assert_eq!(
        parse_value("[[1], []]"),
        list(
            None,
            vec![list(None, integer("1").wrap_vec()), list(None, vec![])]
        )
        .wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_a_list_parses() {
    assert_eq!(
        parse_value("[1, 2,]"),
        list(None, vec![integer("1"), integer("2")]).wrap_ok()
    );
}

#[test]
fn list_items_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_value("[\n  1\n  2\n]"),
        list(None, vec![integer("1"), integer("2")]).wrap_ok()
    );
}

#[test]
fn a_comma_and_a_line_break_between_list_items_are_one_separator() {
    assert_eq!(
        parse_value("[1,\n2]"),
        list(None, vec![integer("1"), integer("2")]).wrap_ok()
    );
}

#[test]
fn a_doubled_comma_in_a_list_is_an_error() {
    assert_eq!(
        parse_value("[1,,2]"),
        parse_error(3..4, ParseProblem::CommaWithoutItem)
    );
}

#[test]
fn a_comma_before_the_first_list_item_is_an_error() {
    assert_eq!(
        parse_value("[,1]"),
        parse_error(1..2, ParseProblem::CommaWithoutItem)
    );
}

#[test]
fn list_items_without_a_separator_are_an_error() {
    assert_eq!(
        parse_value("[1 2]"),
        parse_error(
            3..4,
            expected(Expectation::ItemSeparator, Found::Token(TokenKind::Integer))
        )
    );
}

#[test]
fn an_unclosed_list_is_an_error() {
    assert_eq!(
        parse_value("[1"),
        parse_error(0..1, ParseProblem::UnclosedBracket(Bracket::Square))
    );
}

#[test]
fn a_closing_square_bracket_without_an_opening_one_is_an_error() {
    assert_eq!(
        parse_value("1]"),
        parse_error(1..2, ParseProblem::UnmatchedCloser(Bracket::Square))
    );
}

#[test]
fn a_list_closed_by_a_parenthesis_is_an_error() {
    assert_eq!(
        parse_value("[1)"),
        parse_error(2..3, ParseProblem::UnmatchedCloser(Bracket::Parenthesis))
    );
}

#[test]
fn a_wrapper_value_parses() {
    assert_eq!(
        parse_value("Cursor(\"a\")"),
        wrapped(named_value_type("Cursor"), string("a")).wrap_ok()
    );
}

#[test]
fn a_wrapper_value_with_type_arguments_parses() {
    assert_eq!(
        parse_value("Box<Number>(1)"),
        wrapped(
            applied_value_type("Box", NonEmpty::new(named("Number"))),
            integer("1")
        )
        .wrap_ok()
    );
}

#[test]
fn an_empty_record_value_parses() {
    assert_eq!(
        parse_value("Empty {}"),
        record_value(named_value_type("Empty"), vec![]).wrap_ok()
    );
}

#[test]
fn a_record_value_parses_in_source_order() {
    assert_eq!(
        parse_value("Range { to: 16, from: 1 }"),
        record_value(
            named_value_type("Range"),
            vec![("to", integer("16")), ("from", integer("1"))]
        )
        .wrap_ok()
    );
}

#[test]
fn a_record_value_with_type_arguments_parses() {
    assert_eq!(
        parse_value("Lookup<Number> { found: x }"),
        record_value(
            applied_value_type("Lookup", NonEmpty::new(named("Number"))),
            ("found", variable("x")).wrap_vec()
        )
        .wrap_ok()
    );
}

#[test]
fn record_value_entries_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_value("Range {\n  from: 1,\n  to: 16,\n}"),
        record_value(
            named_value_type("Range"),
            vec![("from", integer("1")), ("to", integer("16"))]
        )
        .wrap_ok()
    );
}

#[test]
fn a_record_value_with_a_duplicate_key_parses() {
    assert_eq!(
        parse_value("Range { from: 1, from: 2 }"),
        record_value(
            named_value_type("Range"),
            vec![("from", integer("1")), ("from", integer("2"))]
        )
        .wrap_ok()
    );
}

#[test]
fn a_record_entry_without_a_value_is_an_error() {
    assert_eq!(
        parse_value("Range { from }"),
        parse_error(
            13..14,
            expected(
                Expectation::Colon,
                Found::Token(TokenKind::Close(Bracket::Brace))
            )
        )
    );
}

#[test]
fn a_record_entry_with_a_colon_and_no_value_is_an_error() {
    assert_eq!(
        parse_value("Range { from: }"),
        parse_error(
            14..15,
            expected(
                Expectation::Value,
                Found::Token(TokenKind::Close(Bracket::Brace))
            )
        )
    );
}

#[test]
fn an_empty_payload_value_is_an_error() {
    assert_eq!(
        parse_value("Cursor()"),
        parse_error(
            7..8,
            expected(
                Expectation::Value,
                Found::Token(TokenKind::Close(Bracket::Parenthesis))
            )
        )
    );
}

#[test]
fn a_payload_of_two_values_is_an_error() {
    assert_eq!(
        parse_value("Cursor(1, 2)"),
        parse_error(
            8..9,
            expected(Expectation::EndOfGroup, Found::Token(TokenKind::Comma))
        )
    );
}

#[test]
fn a_type_without_a_constructor_is_an_error() {
    assert_eq!(
        parse_value("Option<Number>"),
        parse_error(
            14..14,
            expected(Expectation::Constructor, Found::EndOfInput)
        )
    );
}

#[test]
fn a_qualified_unit_variant_parses() {
    assert_eq!(
        parse_value("Size.Compact"),
        unit_variant_value(named_value_type("Size"), "Compact").wrap_ok()
    );
}

#[test]
fn spaces_inside_a_qualified_variant_are_ignored() {
    assert_eq!(
        parse_value("Size . Compact"),
        unit_variant_value(named_value_type("Size"), "Compact").wrap_ok()
    );
}

#[test]
fn a_wrapper_variant_parses() {
    assert_eq!(
        parse_value("Filter.Between(x)"),
        wrapped_variant_value(named_value_type("Filter"), "Between", variable("x")).wrap_ok()
    );
}

#[test]
fn a_value_may_start_with_a_type() {
    assert_eq!(
        parse_value("Option<Number>.Some(5)"),
        wrapped_variant_value(
            applied_value_type("Option", NonEmpty::new(named("Number"))),
            "Some",
            integer("5")
        )
        .wrap_ok()
    );
}

#[test]
fn a_variant_value_with_its_payload_in_braces_is_an_error() {
    assert_eq!(
        parse_value("Option<Number>.Some { value: 5 }"),
        parse_error(
            20..21,
            expected(
                Expectation::EndOfInput,
                Found::Token(TokenKind::Open(Bracket::Brace))
            )
        )
    );
}

#[test]
fn a_line_break_after_the_period_of_a_variant_is_an_error() {
    assert_eq!(
        parse_value("Size.\nCompact"),
        parse_error(
            5..6,
            expected(Expectation::Name, Found::Token(TokenKind::LineBreak))
        )
    );
}

#[test]
fn a_period_without_a_variant_name_is_an_error() {
    assert_eq!(
        parse_value("Size."),
        parse_error(5..5, expected(Expectation::Name, Found::EndOfInput))
    );
}

#[test]
fn a_second_period_after_a_variant_is_an_error() {
    assert_eq!(
        parse_value("Size.Compact.Foo"),
        parse_error(
            12..13,
            expected(Expectation::EndOfInput, Found::Token(TokenKind::Period))
        )
    );
}

#[test]
fn a_variant_value_payload_in_square_brackets_is_an_error() {
    assert_eq!(
        parse_value("Filter.Between[1]"),
        parse_error(
            14..15,
            expected(
                Expectation::EndOfInput,
                Found::Token(TokenKind::Open(Bracket::Square))
            )
        )
    );
}

#[test]
fn a_value_that_leaves_its_type_arguments_out_writes_none() {
    assert_eq!(
        parse_value("Option.Some(5)"),
        wrapped_variant_value(named_value_type("Option"), "Some", integer("5")).wrap_ok()
    );
}

#[test]
fn a_list_after_its_type_name_parses_without_type_arguments() {
    assert_eq!(
        parse_value("Array[1]"),
        list(
            named_value_type("Array").wrap_some(),
            integer("1").wrap_vec()
        )
        .wrap_ok()
    );
}

#[test]
fn empty_type_arguments_of_a_value_are_an_error() {
    assert_eq!(
        parse_value("Option<>.None"),
        parse_error(
            7..8,
            expected(Expectation::Type, Found::Token(TokenKind::GreaterThan))
        )
    );
}
