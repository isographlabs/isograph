//! The tests of the parser of the iso syntax: a type is parsed as the type of a
//! parameter, a value as the argument of a selection, and a declaration as
//! the whole literal.

use iso_types::{
    BooleanLiteral, ConstructorPayload, DeclarationBody, EntityDeclaration, EntityName,
    EntityValue, FloatLiteral, IntegerLiteral, ListValue, PayloadDeclaration, QualifiedVariant,
    RecordEntry, RecordKey, StringLiteral, TypeParameterName, Value, ValueEntry, VariableName,
    VariantDeclaration, VariantName, VariantValue, WrittenType, WrittenValueType,
};
use nonempty::NonEmpty;
use prelude::Postfix;

use span::Span;

use crate::assert_semantic_tokens::assert_semantic_tokens;
use resolve_position::PositionResolutionPath;

use crate::{
    AstError, BracketKind, DECLARATION_KEYWORD, DeclarationOrReference, EntityBody,
    EntityNameWrapperParent, Expectation, Found, IsoLiteralItem, IsographResolutionNode,
    IsographSemanticToken, NonBracketTokenKind, OpenBracket, ParseError, TypeAnnotationParent,
    TypeParameterListParent, ValueKeyNameWrapperParent, VariantNameWrapperParent, format_recorded,
    parse_iso_literal, resolve_offset, written_entity_declaration, written_field_declaration,
    written_selection,
};

/// Each error of a literal: its message and the text that its span covers.
type Errors = Vec<(String, String)>;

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

fn field_header(literal: &str) -> Result<iso_types::FieldDeclaration, Errors> {
    match parsed(literal)? {
        IsoLiteralItem::Selectable(declaration) => {
            written_field_declaration(&declaration).expect("a field without errors converts")
        }
        item => panic!("expected a field, got {item:?}"),
    }
    .wrap_ok()
}

/// The arguments of the selection in `field Root.t { t({arguments}) }`.
fn parse_arguments(arguments: &str) -> Result<Vec<Value>, Errors> {
    match parsed(format!("field Root.t {{ t({arguments}) }}").as_str())? {
        IsoLiteralItem::Selectable(declaration) => {
            let selection_set = declaration
                .selection_set
                .expect("the literal writes a selection set");
            let slot = selection_set.item.0[0]
                .item
                .as_ref()
                .expect("a selection without errors parses");
            written_selection(slot.item.item.reference())
                .expect("a selection without errors converts")
                .arguments
        }
        item => panic!("expected a field, got {item:?}"),
    }
    .wrap_ok()
}

/// The type of the parameter in `field Root.t(x: {type_})`.
fn parse_type(type_: &str) -> Result<WrittenType, Errors> {
    field_header(format!("field Root.t(x: {type_})").as_str())
        .map(|header| header.parameters[0].type_.clone())
}

/// The argument of the selection in `field Root.t { t({value}) }`.
fn parse_value(value: &str) -> Result<Value, Errors> {
    parse_arguments(value).map(|mut arguments| arguments.remove(0))
}

fn parse_declaration(literal: &str) -> Result<EntityDeclaration, Errors> {
    match parsed(literal)? {
        IsoLiteralItem::Entity(declaration) => {
            written_entity_declaration(&declaration).expect("a declaration without errors converts")
        }
        item => panic!("expected an entity declaration, got {item:?}"),
    }
    .wrap_ok()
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
    Value::Integer(IntegerLiteral::new(text.to_string()).expect("the test writes an integer"))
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
    Value::Float(FloatLiteral::new(text.to_string()).expect("the test writes a float"))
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
    assert_eq!(
        parse_declaration("entity Clock"),
        declaration("Clock", vec![], DeclarationBody::Opaque).wrap_ok()
    );
}

#[test]
fn type_parameters_parse_in_order() {
    assert_eq!(
        parse_declaration("entity Handle<A, B>"),
        declaration("Handle", vec!["A", "B"], DeclarationBody::Opaque).wrap_ok()
    );
}

#[test]
fn a_wrapper_declaration_parses() {
    assert_eq!(
        parse_declaration("struct Cursor(String)"),
        declaration("Cursor", vec![], wrapper(named("String"))).wrap_ok()
    );
}

#[test]
fn a_record_declaration_parses() {
    assert_eq!(
        parse_declaration("struct User { name: String, nick: Option<String> }"),
        declaration(
            "User",
            vec![],
            record(vec![
                ("name", named("String")),
                ("nick", written("Option", named("String").wrap_vec()))
            ])
        )
        .wrap_ok()
    );
}

#[test]
fn record_keys_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_declaration("struct User {\n  name: String\n  nick: Option<String>\n}"),
        declaration(
            "User",
            vec![],
            record(vec![
                ("name", named("String")),
                ("nick", written("Option", named("String").wrap_vec()))
            ])
        )
        .wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_a_record_declaration_parses() {
    assert_eq!(
        parse_declaration("struct User { name: String, }"),
        declaration("User", vec![], record(("name", named("String")).wrap_vec())).wrap_ok()
    );
}

#[test]
fn an_empty_record_declaration_parses() {
    assert_eq!(
        parse_declaration("struct Foo {}"),
        declaration("Foo", vec![], record(vec![])).wrap_ok()
    );
}

#[test]
fn an_enum_declaration_parses() {
    assert_eq!(
        parse_declaration("enum Size { Compact, Full }"),
        declaration(
            "Size",
            vec![],
            enumeration(vec![unit_variant("Compact"), unit_variant("Full")])
        )
        .wrap_ok()
    );
}

#[test]
fn enum_variants_may_be_separated_by_line_breaks() {
    assert_eq!(
        parse_declaration("enum Size {\n  Compact\n  Full\n}"),
        declaration(
            "Size",
            vec![],
            enumeration(vec![unit_variant("Compact"), unit_variant("Full")])
        )
        .wrap_ok()
    );
}

#[test]
fn a_trailing_comma_in_an_enum_declaration_parses() {
    assert_eq!(
        parse_declaration("enum Size { Compact, }"),
        declaration(
            "Size",
            vec![],
            enumeration(unit_variant("Compact").wrap_vec())
        )
        .wrap_ok()
    );
}

#[test]
fn enum_variants_with_payloads_parse() {
    assert_eq!(
        parse_declaration("enum Shape { Circle(Number), Rect(Rect), Point }"),
        declaration(
            "Shape",
            vec![],
            enumeration(vec![
                payload_variant("Circle", named("Number")),
                payload_variant("Rect", named("Rect")),
                unit_variant("Point")
            ])
        )
        .wrap_ok()
    );
}

#[test]
fn leading_and_trailing_line_breaks_around_a_declaration_are_ignored() {
    assert_eq!(
        parse_declaration("\nstruct A(Number)\n\n"),
        declaration("A", vec![], wrapper(named("Number"))).wrap_ok()
    );
}

#[test]
fn an_entity_named_entity_parses() {
    assert_eq!(
        parse_declaration("entity entity"),
        declaration("entity", vec![], DeclarationBody::Opaque).wrap_ok()
    );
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
    assert_eq!(
        parse_declaration("enum Void {}"),
        declaration("Void", vec![], enumeration(vec![])).wrap_ok()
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
    assert_eq!(parse_arguments(""), Vec::<Value>::new().wrap_ok());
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
        errors(&[(expected(Expectation::TypeAnnotation, Found::EndOfChunk), ""),])
    );
}

// Every list allows a trailing comma.

#[test]
fn a_trailing_comma_parses_in_each_type_parameter_list() {
    assert_eq!(
        parse_declaration("entity Pair<A, B,>"),
        declaration("Pair", vec!["A", "B"], DeclarationBody::Opaque).wrap_ok()
    );
    let header = field_header("field<T,> Page<T>.first<U,>(item: U,) to T").expect("it parses");
    assert_eq!(
        header.parent_type_parameters,
        TypeParameterName("T".to_string()).wrap_vec()
    );
    assert_eq!(
        header.type_parameters,
        TypeParameterName("U".to_string()).wrap_vec()
    );
    assert_eq!(header.parameters.len(), 1);
}

#[test]
fn a_trailing_comma_parses_in_a_record_value_and_an_argument_list() {
    assert_eq!(
        parse_arguments("Range { from: 1, }, 2,"),
        vec![
            record_value(named_value_type("Range"), vec![("from", integer("1"))]),
            integer("2"),
        ]
        .wrap_ok()
    );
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

// The conversion reads only text that parsed with no error.

#[test]
fn a_declaration_with_a_malformed_variant_does_not_convert() {
    let parsed = parse_iso_literal("enum Size { 1, Full }");
    assert_eq!(
        written_entity_declaration(entity_of(parsed.reference())),
        None
    );
}

#[test]
fn a_declaration_with_a_variant_with_leftover_does_not_convert() {
    let parsed = parse_iso_literal("enum Size { Compact Full, Large }");
    assert_eq!(
        written_entity_declaration(entity_of(parsed.reference())),
        None
    );
}

#[test]
fn a_wrapped_payload_with_a_second_item_does_not_convert() {
    let parsed = parse_iso_literal("struct Cursor(String, Number)");
    assert_eq!(
        written_entity_declaration(entity_of(parsed.reference())),
        None
    );
}

#[test]
fn a_declaration_with_a_doubled_comma_does_not_convert() {
    let parsed = parse_iso_literal("enum Size { Compact,, Full }");
    assert_eq!(
        written_entity_declaration(entity_of(parsed.reference())),
        None
    );
}

#[test]
fn a_declaration_with_a_malformed_directive_argument_does_not_convert() {
    let parsed = parse_iso_literal("struct Cursor(String) @foo(x: )");
    assert_eq!(
        written_entity_declaration(entity_of(parsed.reference())),
        None
    );
}

#[test]
fn a_field_with_a_malformed_parameter_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t(a: Option<>, b: Cursor)");
    assert_eq!(
        written_field_declaration(selectable_of(parsed.reference())),
        None
    );
}

#[test]
fn a_field_with_a_parameter_with_leftover_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t(a: Number String)");
    assert_eq!(
        written_field_declaration(selectable_of(parsed.reference())),
        None
    );
}

#[test]
fn a_field_with_a_doubled_comma_in_its_parameters_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t(a: Number,, b: Number)");
    assert_eq!(
        written_field_declaration(selectable_of(parsed.reference())),
        None
    );
}

#[test]
fn a_selection_with_a_malformed_argument_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t { t(Size., 2) }");
    assert_eq!(written_selection(selection_of(parsed.reference())), None);
}

#[test]
fn a_selection_with_an_argument_with_leftover_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t { t(1 2) }");
    assert_eq!(written_selection(selection_of(parsed.reference())), None);
}

#[test]
fn a_wrapped_value_with_a_second_item_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t { t(Cursor(1, 2)) }");
    assert_eq!(written_selection(selection_of(parsed.reference())), None);
}

#[test]
fn a_selection_with_a_doubled_comma_in_its_arguments_does_not_convert() {
    let parsed = parse_iso_literal("field Root.t { t(1,, 2) }");
    assert_eq!(written_selection(selection_of(parsed.reference())), None);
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
