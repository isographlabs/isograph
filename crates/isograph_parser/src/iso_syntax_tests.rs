//! The tests of the parser of the iso syntax. Each test parses one literal: a
//! declaration as the whole literal.

use intern::string_key::Intern;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::assert_semantic_tokens::assert_semantic_tokens;
use crate::parsed_items::{as_parsed, span_of};
use crate::{
    AstError, BracketError, BracketKind, CloseBracket, CommaWithoutItem, DeclarationOrReference,
    EntityBody, EntityDeclaration, EntityNameWrapper, EntityNameWrapperParent, Expectation, Found,
    IsoLiteralItem, IsographResolutionNode, IsographSemanticToken, NonBracketTokenKind,
    OpenBracket, ParseError, ParsedIsoLiteral, RecordDeclaration, RecordKeyDeclaration,
    TypeAnnotation, TypeAnnotationParent, ValueKeyNameWrapper, WrappedType, WrappedTypeParent,
    parse_iso_literal, resolve_offset,
};

fn expected(expected: Expectation, found: Found) -> ParseError {
    ParseError::Ast(AstError::expected(expected, found))
}

/// An empty span at the end of `text`.
fn end_of(text: &str) -> Span {
    Span::from_usize(text.len(), text.len())
}

/// The item of `parsed`, whose literal's declaration parses.
fn item_of(parsed: &ParsedIsoLiteral) -> &IsoLiteralItem {
    parsed
        .item
        .as_ref()
        .expect("the literal's declaration parses")
        .item
        .item
        .item
        .reference()
}

/// The declaration of `parsed`, whose literal is an entity or a struct
/// declaration.
fn entity_of(parsed: &ParsedIsoLiteral) -> &EntityDeclaration {
    match item_of(parsed) {
        IsoLiteralItem::Entity(declaration) => declaration,
        item => panic!("expected a declaration, got {item:?}"),
    }
}

/// The payload of `declaration`, which is a wrapper struct.
fn wrapper_of(declaration: &EntityDeclaration) -> &WrappedType {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        Some(EntityBody::Wrapper(wrapped)) => wrapped,
        body => panic!("expected a wrapper declaration, got {body:?}"),
    }
}

/// The node of `name` in `literal`, which writes it once.
fn node_of<'a>(
    parsed: &'a ParsedIsoLiteral,
    literal: &str,
    name: &str,
) -> IsographResolutionNode<'a> {
    resolve_offset(parsed, span_of(literal, name)).expect("the literal is not empty")
}

/// The record of `declaration`, which is a record struct.
fn record_of(declaration: &EntityDeclaration) -> &RecordDeclaration {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        Some(EntityBody::Record(record)) => record,
        body => panic!("expected a record declaration, got {body:?}"),
    }
}

/// The keys of `declaration`, which is a record struct whose keys parse.
fn record_keys_of(declaration: &EntityDeclaration) -> Vec<&RecordKeyDeclaration> {
    record_of(declaration)
        .0
        .iter()
        .map(|slot| as_parsed(slot.item.reference()).item.item.reference())
        .collect()
}

fn record_key(literal: &str, key: &str, type_: &str) -> RecordKeyDeclaration {
    RecordKeyDeclaration {
        key: ValueKeyNameWrapper(key.intern().to()).with_span(span_of(literal, key)),
        type_: type_named(type_, span_of(literal, type_)),
    }
}

/// The types of `wrapped`, whose slots parse.
fn wrapped_types(wrapped: &WrappedType) -> Vec<&WithSpan<TypeAnnotation>> {
    wrapped
        .0
        .iter()
        .map(|slot| as_parsed(slot.item.reference()).item.item.0.reference())
        .collect()
}

fn type_named(name: &str, location: Span) -> WithSpan<TypeAnnotation> {
    TypeAnnotation {
        name: EntityNameWrapper(name.intern().to()).with_span(location),
    }
    .with_span(location)
}

#[test]
fn a_wrapper_declaration_parses() {
    let literal = "struct Cursor(String)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let declaration = entity_of(parsed.reference());
    assert_eq!(
        declaration.name,
        EntityNameWrapper("Cursor".intern().to()).with_span(span_of(literal, "Cursor"))
    );
    assert_eq!(
        wrapped_types(wrapper_of(declaration)),
        [type_named("String", span_of(literal, "String")).reference()]
    );
    assert_eq!(declaration.directive_set, None);
}

#[test]
fn two_declarations_in_one_literal_are_an_error() {
    let literal = "struct A(Number)\nstruct B(Number)";
    let second = literal
        .rfind("struct")
        .expect("the literal writes two keywords");
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(
            Expectation::EndOfDeclaration,
            Found::Token(NonBracketTokenKind::Identifier)
        )
        .with_span(Span::from_usize(second, second + "struct".len()))
        .wrap_vec()
    );
}

#[test]
fn an_opaque_declaration_with_a_wrapper_payload_is_an_error() {
    let literal = "entity Cursor(String)";
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(
            Expectation::EndOfDeclaration,
            Found::Group(OpenBracket(BracketKind::Parenthesis))
        )
        .with_span(span_of(literal, "(String)"))
        .wrap_vec()
    );
}

#[test]
fn a_struct_without_a_payload_is_an_error() {
    let literal = "struct Foo";
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(Expectation::StructPayload, Found::EndOfChunk)
            .with_span(end_of(literal))
            .wrap_vec()
    );
}

#[test]
fn a_struct_payload_in_square_brackets_is_an_error() {
    let literal = "struct Foo[Number]";
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(
            Expectation::StructPayload,
            Found::Group(OpenBracket(BracketKind::Bracket))
        )
        .with_span(span_of(literal, "[Number]"))
        .wrap_vec()
    );
}

#[test]
fn a_payload_of_two_types_parses_as_two_slots() {
    let literal = "struct Pair(Number, String)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        wrapped_types(wrapper_of(entity_of(parsed.reference()))),
        [
            type_named("Number", span_of(literal, "Number")).reference(),
            type_named("String", span_of(literal, "String")).reference(),
        ]
    );
}

#[test]
fn an_empty_payload_parses_as_no_slots() {
    let parsed = parse_iso_literal("struct Cursor()");
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(wrapper_of(entity_of(parsed.reference())).0, vec![]);
}

#[test]
fn a_wrapped_type_name_resolves_through_the_payload_to_the_struct() {
    let literal = "struct Cursor(String)";
    let parsed = parse_iso_literal(literal);
    let name = match node_of(parsed.reference(), literal, "String") {
        IsographResolutionNode::EntityNameWrapper(name) => name,
        node => panic!("expected the type name leaf, got {node:?}"),
    };
    assert_eq!(
        name.inner.dereference(),
        EntityNameWrapper("String".intern().to())
    );
    let annotation = match name.parent {
        EntityNameWrapperParent::TypeAnnotation(annotation) => annotation,
        parent => panic!("expected a type annotation parent, got {parent:?}"),
    };
    let item = match annotation.parent {
        TypeAnnotationParent::WrappedTypeItem(item) => item,
        parent => panic!("expected a wrapped type parent, got {parent:?}"),
    };
    let slot = item.parent;
    assert_eq!(slot.inner.item.location, span_of(literal, "String"));
    let WrappedTypeParent::Struct(declaration) = slot.parent.parent;
    assert_eq!(
        declaration.inner.name.item,
        EntityNameWrapper("Cursor".intern().to())
    );
}

#[test]
fn an_unclosed_parenthesis_is_an_error() {
    let literal = "struct Cursor(String";
    let open = span_of(literal, "(");
    assert_eq!(
        parse_iso_literal(literal).errors,
        vec![
            ParseError::Bracket(BracketError::UnmatchedOpen(
                OpenBracket(BracketKind::Parenthesis).with_span(open)
            ))
            .with_span(open),
            expected(Expectation::StructPayload, Found::EndOfChunk)
                .with_span(Span::new(open.start, open.start)),
        ]
    );
}

#[test]
fn an_extra_closing_parenthesis_is_an_error() {
    let literal = "struct Cursor(String))";
    let close = Span::from_usize(literal.len() - 1, literal.len());
    assert_eq!(
        parse_iso_literal(literal).errors,
        ParseError::Bracket(BracketError::UnmatchedClose(
            CloseBracket(BracketKind::Parenthesis).with_span(close)
        ))
        .with_span(close)
        .wrap_vec()
    );
}

#[test]
fn the_tokens_of_a_wrapper_declaration() {
    let literal = "struct Cursor(String)";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "struct"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                "Cursor",
            ),
            (IsographSemanticToken::Parenthesis, "("),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "String",
            ),
            (IsographSemanticToken::Parenthesis, ")"),
        ],
    );
}

#[test]
fn a_record_declaration_parses() {
    let literal = "struct User { name: String, age: Number }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let declaration = entity_of(parsed.reference());
    assert_eq!(
        declaration.name,
        EntityNameWrapper("User".intern().to()).with_span(span_of(literal, "User"))
    );
    assert_eq!(
        record_keys_of(declaration),
        [
            record_key(literal, "name", "String").reference(),
            record_key(literal, "age", "Number").reference(),
        ]
    );
}

#[test]
fn record_keys_may_be_separated_by_line_breaks() {
    let literal = "struct User {\n  name: String\n  age: Number\n}";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        record_keys_of(entity_of(parsed.reference())),
        [
            record_key(literal, "name", "String").reference(),
            record_key(literal, "age", "Number").reference(),
        ]
    );
}

#[test]
fn a_trailing_comma_in_a_record_declaration_parses() {
    let literal = "struct User { name: String, }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        record_keys_of(entity_of(parsed.reference())),
        [record_key(literal, "name", "String").reference()]
    );
}

#[test]
fn an_empty_record_declaration_parses() {
    let parsed = parse_iso_literal("struct Foo {}");
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        record_keys_of(entity_of(parsed.reference())),
        Vec::<&RecordKeyDeclaration>::new()
    );
}

#[test]
fn an_opaque_declaration_with_a_record_payload_is_an_error() {
    let literal = "entity User { name: String }";
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(
            Expectation::EndOfDeclaration,
            Found::Group(OpenBracket(BracketKind::Brace))
        )
        .with_span(span_of(literal, "{ name: String }"))
        .wrap_vec()
    );
}

#[test]
fn a_record_key_with_a_colon_and_no_type_is_an_error() {
    let literal = "struct User { name: }";
    let end = span_of(literal, ":").end;
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(Expectation::TypeAnnotation, Found::EndOfChunk)
            .with_span(Span::new(end, end))
            .wrap_vec()
    );
}

#[test]
fn a_record_key_without_a_type_is_an_error() {
    let literal = "struct User { name, age: Number }";
    let parsed = parse_iso_literal(literal);
    let end = span_of(literal, "name").end;
    assert_eq!(
        parsed.errors,
        expected(
            Expectation::Token(NonBracketTokenKind::Colon),
            Found::EndOfChunk
        )
        .with_span(Span::new(end, end))
        .wrap_vec()
    );
    let slots = &record_of(entity_of(parsed.reference())).0;
    assert_eq!(slots.len(), 2);
    assert!(slots[0].item.is_err());
    assert_eq!(
        as_parsed(slots[1].item.reference()).item.item,
        record_key(literal, "age", "Number")
    );
}

#[test]
fn a_record_key_that_is_not_a_name_is_an_error() {
    let literal = "struct User { 5: Number }";
    assert_eq!(
        parse_iso_literal(literal).errors,
        expected(
            Expectation::RecordKeyDeclaration,
            Found::Token(NonBracketTokenKind::IntegerLiteral)
        )
        .with_span(span_of(literal, "5"))
        .wrap_vec()
    );
}

#[test]
fn a_doubled_comma_in_a_record_declaration_is_an_error() {
    let literal = "struct User { name: String,, age: Number }";
    let second = span_of(literal, ",,").end - 1;
    let comma = Span::new(second, second + 1);
    assert_eq!(
        parse_iso_literal(literal).errors,
        ParseError::Comma(CommaWithoutItem(comma))
            .with_span(comma)
            .wrap_vec()
    );
}

#[test]
fn a_comma_before_the_first_record_key_is_an_error() {
    let literal = "struct User { , name: String }";
    let comma = span_of(literal, ",");
    assert_eq!(
        parse_iso_literal(literal).errors,
        ParseError::Comma(CommaWithoutItem(comma))
            .with_span(comma)
            .wrap_vec()
    );
}

#[test]
fn the_tokens_of_a_record_declaration() {
    let literal = "struct Range { from: Number }";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "struct"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                "Range",
            ),
            (IsographSemanticToken::Brace, "{"),
            (
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Declaration),
                "from",
            ),
            (IsographSemanticToken::Colon, ":"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "Number",
            ),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}
