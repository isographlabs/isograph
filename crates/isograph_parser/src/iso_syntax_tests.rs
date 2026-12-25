//! The tests of the parser of the iso syntax. Each test parses one literal: a
//! declaration as the whole literal.

use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;
use resolve_position::PathLink;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::assert_semantic_tokens::assert_semantic_tokens;
use crate::parsed_items::{as_parsed, description_or, error_texts, expected, span_of};
use crate::{
    BracketKind, CloseBracket, DECLARATION_KEYWORD, DeclarationOrReference, EntityBody,
    EntityDeclaration, EntityNameWrapper, EntityNameWrapperParent, Expectation, Found,
    IsoLiteralItem, IsographResolutionNode, IsographSemanticToken, NonBracketTokenKind,
    OpenBracket, ParsedIsoLiteral, RecordDeclaration, RecordKeyDeclaration, SelectableDeclaration,
    TypeAnnotation, TypeAnnotationParent, TypeAnnotationPath, TypeParameterNameWrapper,
    ValueKeyNameWrapper, VariableNameWrapper, VariantDeclaration, VariantList, VariantNameWrapper,
    VariantNameWrapperParent, WrappedType, WrappedTypeParent, items_that_parsed, parse_iso_literal,
    resolve_offset,
};

fn errors_of(literal: &str) -> Vec<WithSpan<String>> {
    error_texts(parse_iso_literal(literal).errors.reference())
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

/// The declaration of `parsed`, whose literal is an entity, a struct or an
/// enum declaration.
fn entity_of(parsed: &ParsedIsoLiteral) -> &EntityDeclaration {
    match item_of(parsed) {
        IsoLiteralItem::Entity(declaration) => declaration,
        item => panic!("expected a declaration, got {item:?}"),
    }
}

/// The payload of `declaration`, which is a wrapper struct.
fn wrapper_of(declaration: &EntityDeclaration) -> &WrappedType {
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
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
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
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
        directive_set: None,
        description: None,
    }
}

/// The variants of `declaration`, which is an enum.
fn variant_list_of(declaration: &EntityDeclaration) -> &VariantList {
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
        Some(EntityBody::Enum(variants)) => variants,
        body => panic!("expected an enum declaration, got {body:?}"),
    }
}

/// The variants of `declaration`, which is an enum whose variants parse.
fn variants_of(declaration: &EntityDeclaration) -> Vec<&VariantDeclaration> {
    variant_list_of(declaration)
        .0
        .iter()
        .map(|slot| as_parsed(slot.item.reference()).item.item.reference())
        .collect()
}

fn variant_names(variants: &[&VariantDeclaration]) -> Vec<WithSpan<VariantNameWrapper>> {
    variants.iter().map(|variant| variant.name).collect()
}

fn variant_name(literal: &str, name: &str) -> WithSpan<VariantNameWrapper> {
    VariantNameWrapper(name.intern().to()).with_span(span_of(literal, name))
}

/// The types of `wrapped`, whose slots parse.
fn wrapped_types(wrapped: &WrappedType) -> Vec<&WithSpan<TypeAnnotation>> {
    wrapped
        .0
        .iter()
        .map(|slot| as_parsed(slot.item.reference()).item.item.0.reference())
        .collect()
}

fn type_name(literal: &str, name: &str) -> WithSpan<EntityNameWrapper> {
    EntityNameWrapper(name.intern().to()).with_span(span_of(literal, name))
}

fn selectable_of(parsed: &ParsedIsoLiteral) -> &SelectableDeclaration {
    match item_of(parsed) {
        IsoLiteralItem::Selectable(declaration) => declaration,
        item => panic!("expected a field, got {item:?}"),
    }
}

fn parameter_type_of(declaration: &SelectableDeclaration) -> &WithSpan<TypeAnnotation> {
    let parameters = declaration
        .variable_definitions
        .as_ref()
        .expect("the fixture's field writes parameters");
    as_parsed(parameters.item.0[0].item.reference())
        .item
        .item
        .type_
        .reference()
}

fn type_arguments_of(type_: &TypeAnnotation) -> Vec<&WithSpan<TypeAnnotation>> {
    type_
        .arguments
        .iter()
        .flatten()
        .flat_map(|arguments| arguments.item.0.iter())
        .map(|slot| as_parsed(slot.item.reference()).item.reference())
        .collect()
}

fn type_parameters_of(declaration: &EntityDeclaration) -> Vec<WithSpan<TypeParameterNameWrapper>> {
    declaration
        .type_parameters
        .iter()
        .flatten()
        .flat_map(|parameters| parameters.item.0.iter())
        .map(|slot| as_parsed(slot.item.reference()).item.reference())
        .copied()
        .collect()
}

fn type_parameter(literal: &str, name: &str) -> WithSpan<TypeParameterNameWrapper> {
    TypeParameterNameWrapper(name.intern().to()).with_span(span_of(literal, name))
}

fn enclosing_type(type_: TypeAnnotationPath<'_>) -> TypeAnnotationPath<'_> {
    if let TypeAnnotationParent::TypeArgumentSlot(slot) = type_.parent
        && let crate::TypeArgumentListParent::TypeAnnotation(PathLink::Owned(annotation)) =
            slot.parent.parent
    {
        return *annotation;
    }
    panic!("expected a type argument inside a type annotation")
}

fn type_named(name: &str, location: Span) -> WithSpan<TypeAnnotation> {
    TypeAnnotation {
        name: EntityNameWrapper(name.intern().to()).with_span(location),
        arguments: None,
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
        errors_of(literal),
        description_or(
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
        errors_of(literal),
        description_or(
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
        errors_of(literal),
        expected(Expectation::StructPayload, Found::EndOfChunk)
            .with_span(end_of(literal))
            .wrap_vec()
    );
}

#[test]
fn a_description_comes_after_parentheses_and_before_braces() {
    for literal in [
        "struct Range \"d\" { from: Number }",
        "struct Range\n\"d\"\n{ from: Number }",
        "enum Size \"d\" { Compact }",
        "struct Cursor(String) \"d\"",
    ] {
        let parsed = parse_iso_literal(literal);
        assert_eq!(parsed.errors, vec![], "{literal}");
        let declaration = entity_of(parsed.reference());
        assert!(matches!(declaration.body, Some(Ok(_))), "{literal}");
        assert_eq!(
            declaration
                .description
                .map(|description| description.location),
            span_of(literal, "\"d\"").wrap_some(),
            "{literal}"
        );
    }
}

#[test]
fn a_description_after_braces_is_an_error() {
    for literal in [
        "struct Range { from: Number } \"d\"",
        "enum Size { Compact }\n\"d\"",
    ] {
        assert_eq!(
            errors_of(literal),
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(NonBracketTokenKind::StringLiteral)
            )
            .with_span(span_of(literal, "\"d\""))
            .wrap_vec(),
            "{literal}"
        );
    }
}

#[test]
fn a_missing_payload_is_an_error_after_the_description() {
    let literal = "struct Foo \"d\"\n\n";
    assert_eq!(
        errors_of(literal),
        expected(Expectation::StructPayload, Found::EndOfChunk)
            .with_span(end_of(literal.trim_end()))
            .wrap_vec()
    );
}

#[test]
fn parentheses_after_the_description_are_an_error() {
    let literal = "struct Foo \"d\" (String)";
    assert_eq!(
        errors_of(literal),
        expected(
            Expectation::StructPayload,
            Found::Group(OpenBracket(BracketKind::Parenthesis))
        )
        .with_span(span_of(literal, "(String)"))
        .wrap_vec()
    );
}

#[test]
fn a_struct_payload_in_square_brackets_is_an_error() {
    let literal = "struct Foo[Number]";
    assert_eq!(
        errors_of(literal),
        description_or(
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
        parent @ EntityNameWrapperParent::EntityDeclaration(_) => {
            panic!("expected a type annotation parent, got {parent:?}")
        }
    };
    let item = match annotation.parent {
        TypeAnnotationParent::WrappedTypeItem(item) => item,
        parent => panic!("expected a wrapped type parent, got {parent:?}"),
    };
    let slot = item.parent;
    assert_eq!(slot.inner.item.location, span_of(literal, "String"));
    let declaration = match slot.parent.parent {
        WrappedTypeParent::Struct(declaration) => declaration,
        parent @ WrappedTypeParent::Variant(_) => {
            panic!("expected a struct parent, got {parent:?}")
        }
    };
    assert_eq!(
        declaration.inner.name.item,
        EntityNameWrapper("Cursor".intern().to())
    );
}

#[test]
fn a_missing_part_after_an_unclosed_bracket_is_not_a_second_error() {
    for (literal, bracket, kind) in [
        ("struct Cursor(String", "(", BracketKind::Parenthesis),
        ("fn(id: Number", "(", BracketKind::Parenthesis),
        ("enum Size @directive(1", "(", BracketKind::Parenthesis),
        ("enum Size<", "<", BracketKind::Angle),
    ] {
        let open = span_of(literal, bracket);
        assert_eq!(
            errors_of(literal),
            format!("Unclosed {}", OpenBracket(kind))
                .with_span(open)
                .wrap_vec(),
            "{literal}"
        );
    }
}

#[test]
fn an_extra_closing_parenthesis_is_an_error() {
    let literal = "struct Cursor(String))";
    let close = Span::from_usize(literal.len() - 1, literal.len());
    assert_eq!(
        errors_of(literal),
        format!("Unexpected {}", CloseBracket(BracketKind::Parenthesis))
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
        errors_of(literal),
        description_or(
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
        errors_of(literal),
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
        error_texts(parsed.errors.reference()),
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
fn a_record_key_can_have_a_description() {
    for literal in [
        "struct Range { from: Number \"The first year.\", until: Number }",
        "struct Range {\n  from: Number\n  \"The first year.\"\n  until: Number\n}",
        "struct Range {\n  from: Number\n  \"\"\"\n  The first year.\n  \"\"\"\n  until: Number\n}",
    ] {
        let parsed = parse_iso_literal(literal);
        assert_eq!(parsed.errors, vec![]);
        assert_eq!(
            record_keys_of(entity_of(parsed.reference()))
                .into_iter()
                .map(|key| (
                    key.key.item.0.lookup(),
                    key.description
                        .map(|description| description.item.0.lookup())
                ))
                .collect::<Vec<_>>(),
            [("from", "The first year.".wrap_some()), ("until", None)],
            "{literal}"
        );
    }
}

#[test]
fn a_record_key_can_have_directives_before_its_description() {
    let literal = "struct User { id: Id @a @b(1) \"d\", name: Name }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        record_keys_of(entity_of(parsed.reference()))
            .into_iter()
            .map(|key| (
                key.directive_set.as_ref().map(|list| list.location),
                key.description.map(|description| description.location),
            ))
            .collect::<Vec<_>>(),
        [
            (
                span_of(literal, "@a @b(1)").wrap_some(),
                span_of(literal, "\"d\"").wrap_some()
            ),
            (None, None),
        ]
    );
}

#[test]
fn a_directive_of_a_record_key_without_a_name_keeps_the_key() {
    let literal = "struct User { id: Id @ }";
    let parsed = parse_iso_literal(literal);
    let end = span_of(literal, "@").end;
    assert_eq!(
        error_texts(parsed.errors.reference()),
        expected(
            Expectation::Token(NonBracketTokenKind::Identifier),
            Found::EndOfChunk
        )
        .with_span(Span::new(end, end))
        .wrap_vec()
    );
    let keys = record_keys_of(entity_of(parsed.reference()));
    assert_eq!(
        keys.iter().map(|key| key.key.item).collect::<Vec<_>>(),
        [ValueKeyNameWrapper("id".intern().to())]
    );
}

#[test]
fn a_directive_in_place_of_the_type_of_a_record_key_is_an_error() {
    let literal = "struct User { id: @id }";
    assert_eq!(
        errors_of(literal),
        expected(
            Expectation::TypeAnnotation,
            Found::Token(NonBracketTokenKind::At)
        )
        .with_span(span_of(literal, "@"))
        .wrap_vec()
    );
}

#[test]
fn a_variant_can_have_directives() {
    let literal = "enum Size { Compact, Between(Range) @a @b(1) \"d\", Full }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        variants_of(entity_of(parsed.reference()))
            .into_iter()
            .map(|variant| variant.directive_set.as_ref().map(|list| list.location))
            .collect::<Vec<_>>(),
        [None, span_of(literal, "@a @b(1)").wrap_some(), None]
    );
}

#[test]
fn a_parameter_can_have_directives() {
    let literal = "field User.avatar(size: Number @a @b(1) \"d\", shape: Shape)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let parameters = selectable_of(parsed.reference())
        .variable_definitions
        .as_ref()
        .expect("the field has parameters");
    assert_eq!(
        items_that_parsed(parameters.item.0.reference())
            .map(|parameter| parameter
                .item
                .directive_set
                .as_ref()
                .map(|list| list.location))
            .collect::<Vec<_>>(),
        [span_of(literal, "@a @b(1)").wrap_some(), None]
    );
}

#[test]
fn a_parameter_can_have_a_description() {
    for literal in [
        "field User.avatar(size: Number \"The width.\", shape: Shape)",
        "field User.avatar(\n  size: Number\n  \"The width.\"\n  shape: Shape\n)",
    ] {
        let parsed = parse_iso_literal(literal);
        assert_eq!(parsed.errors, vec![]);
        let parameters = selectable_of(parsed.reference())
            .variable_definitions
            .as_ref()
            .expect("the field has parameters");
        assert_eq!(
            items_that_parsed(parameters.item.0.reference())
                .map(|parameter| (
                    parameter.item.name.item.0.lookup(),
                    parameter
                        .item
                        .description
                        .map(|description| description.item.0.lookup())
                ))
                .collect::<Vec<_>>(),
            [("size", "The width.".wrap_some()), ("shape", None)],
            "{literal}"
        );
    }
}

#[test]
fn a_description_after_a_comma_is_not_a_record_key() {
    let literal = "struct Range {\n  from: Number,\n  \"The first year.\"\n}";
    assert_eq!(
        errors_of(literal),
        expected(
            Expectation::RecordKeyDeclaration,
            Found::Token(NonBracketTokenKind::StringLiteral)
        )
        .with_span(span_of(literal, "\"The first year.\""))
        .wrap_vec()
    );
}

#[test]
fn a_record_key_that_is_not_a_name_is_an_error() {
    let literal = "struct User { 5: Number }";
    assert_eq!(
        errors_of(literal),
        expected(
            Expectation::RecordKeyDeclaration,
            Found::Token(NonBracketTokenKind::NumberLiteral)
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
        errors_of(literal),
        "A comma with no item before it."
            .to_owned()
            .with_span(comma)
            .wrap_vec()
    );
}

#[test]
fn a_comma_before_the_first_record_key_is_an_error() {
    let literal = "struct User { , name: String }";
    let comma = span_of(literal, ",");
    assert_eq!(
        errors_of(literal),
        "A comma with no item before it."
            .to_owned()
            .with_span(comma)
            .wrap_vec()
    );
}

#[test]
fn the_tokens_of_a_record_declaration() {
    let literal = "struct Range { from: Number @start }";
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
            (IsographSemanticToken::At, "@"),
            (IsographSemanticToken::DirectiveName, "start"),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}

#[test]
fn an_enum_declaration_parses() {
    let literal = "enum Size { Compact, Full }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let declaration = entity_of(parsed.reference());
    assert_eq!(
        declaration.name,
        EntityNameWrapper("Size".intern().to()).with_span(span_of(literal, "Size"))
    );
    let variants = variants_of(declaration);
    assert_eq!(
        variant_names(variants.as_slice()),
        [
            variant_name(literal, "Compact"),
            variant_name(literal, "Full")
        ]
    );
    assert!(variants.iter().all(|variant| variant.payload.is_none()));
}

#[test]
fn a_comment_in_a_field_is_an_error_and_the_rest_parses_without_it() {
    let comment = "// don't { é";
    let literal = format!("field User.Card {{\n  name {comment}\n  age\n}}");
    let parsed = parse_iso_literal(literal.as_str());
    assert_eq!(
        error_texts(parsed.errors.as_slice()),
        "A comment is not allowed here. Comments can stand only outside of the declarations of a `.iso` file and in front of a top-level `fn`."
            .to_string()
            .with_span(span_of(literal.as_str(), comment))
            .wrap_vec()
    );
    let without_comment = literal.replace(comment, " ".repeat(comment.len()).as_str());
    assert_eq!(
        parsed.item,
        parse_iso_literal(without_comment.as_str()).item
    );
}

#[test]
fn an_unclosed_comment_after_a_declaration_is_an_error() {
    let literal = "struct User { name: String } /* the end";
    assert_eq!(
        error_texts(parse_iso_literal(literal).errors.as_slice()),
        "Unclosed '/*'"
            .to_string()
            .with_span(span_of(literal, "/* the end"))
            .wrap_vec()
    );
}

#[test]
fn comments_can_stand_only_in_front_of_a_fn() {
    let comments = "// The page.\n/* struct */ ";
    for (declaration, errors) in [
        ("fn() => Page", 0),
        ("fn() => Page // after", 1),
        ("field Root.Page", 2),
        ("struct Page(String)", 2),
    ] {
        let parsed = parse_iso_literal(format!("{comments}{declaration}").as_str());
        assert_eq!(parsed.errors.len(), errors, "{declaration}");
        assert!(parsed.item.is_ok(), "{declaration}");
    }
}

#[test]
fn a_comment_without_a_declaration_adds_no_second_error() {
    for (literal, message) in [
        (
            "// todo",
            "Expected a declaration. An isograph literal cannot be empty.".to_string(),
        ),
        (
            "// a\nf",
            expected(
                DECLARATION_KEYWORD,
                Found::Token(NonBracketTokenKind::Identifier),
            ),
        ),
        ("/* open", "Unclosed '/*'".to_string()),
    ] {
        let messages = errors_of(literal).into_iter().map(|error| error.item);
        assert!(messages.eq([message]), "{:?}", errors_of(literal));
    }
}

#[test]
fn enum_variants_may_be_separated_by_line_breaks() {
    let literal = "enum Size {\n  Compact\n  Full\n}";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        variant_names(variants_of(entity_of(parsed.reference())).as_slice()),
        [
            variant_name(literal, "Compact"),
            variant_name(literal, "Full")
        ]
    );
}

#[test]
fn formatting_with_carriage_returns_preserves_the_variant_and_its_block_description() {
    let format = |text: &str| {
        let parsed = parse_iso_literal(text);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let variants = variants_of(entity_of(parsed.reference()));
        assert_eq!(variants[0].name, variant_name(text, "Compact"));
        assert_eq!(
            variants[0]
                .description
                .map(|description| description.item.0.lookup()),
            "First line\n  Second line".wrap_some()
        );
        assert_eq!(variants[1].description, None);
        crate::format_standalone_declaration(
            text,
            parsed.tokens.as_slice(),
            crate::LineEnding::of_file(text),
        )
    };
    let text = "enum Size { Compact\r\"\"\"\r  First line\r    Second line\r\"\"\"\rFull }";
    let formatted = format(text);
    assert!(formatted.contains("Compact\r  \"\"\""), "{formatted:?}");
    assert_eq!(format(formatted.as_str()), formatted);
}

#[test]
fn a_trailing_comma_in_an_enum_declaration_parses() {
    let literal = "enum Size { Compact, }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        variant_names(variants_of(entity_of(parsed.reference())).as_slice()),
        [variant_name(literal, "Compact")]
    );
}

#[test]
fn enum_variants_with_payloads_parse() {
    let literal = "enum Shape { Circle(Number), Square(Side), Point }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let variants = variants_of(entity_of(parsed.reference()));
    assert_eq!(
        variant_names(variants.as_slice()),
        [
            variant_name(literal, "Circle"),
            variant_name(literal, "Square"),
            variant_name(literal, "Point"),
        ]
    );
    assert_eq!(
        variants
            .iter()
            .map(|variant| {
                variant
                    .payload
                    .as_ref()
                    .map(|payload| wrapped_types(payload.item.reference()))
            })
            .collect::<Vec<_>>(),
        [
            type_named("Number", span_of(literal, "Number"))
                .reference()
                .wrap_vec()
                .wrap_some(),
            type_named("Side", span_of(literal, "Side"))
                .reference()
                .wrap_vec()
                .wrap_some(),
            None,
        ]
    );
}

#[test]
fn an_enum_without_variants_parses() {
    let parsed = parse_iso_literal("enum Void {}");
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        variants_of(entity_of(parsed.reference())),
        Vec::<&VariantDeclaration>::new()
    );
}

#[test]
fn an_enum_without_braces_is_an_error() {
    let literal = "enum Size";
    assert_eq!(
        errors_of(literal),
        expected(Expectation::EnumVariants, Found::EndOfChunk)
            .with_span(end_of(literal))
            .wrap_vec()
    );
}

#[test]
fn a_record_key_in_an_enum_is_an_error() {
    let literal = "enum Size { a: Number }";
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::Separator(BracketKind::Brace),
            Found::Token(NonBracketTokenKind::Colon)
        )
        .with_span(span_of(literal, ":"))
        .wrap_vec()
    );
}

#[test]
fn an_error_names_a_description_only_where_one_can_stand() {
    let message = |literal| {
        errors_of(literal)
            .into_iter()
            .map(|error| error.item)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        message("enum E { Small 5 }"),
        [
            "Expected a quoted description, a comma, a line break, or '}', found number (e.g. '42' or '3.14')."
        ]
    );
    assert_eq!(
        message("enum E { Small \"a\" @foo }"),
        ["Expected a comma, a line break, or '}', found at symbol ('@')."]
    );
}

#[test]
fn a_record_variant_declaration_is_an_error() {
    let literal = "enum Shape { Rect { w: Number } }";
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::Separator(BracketKind::Brace),
            Found::Group(OpenBracket(BracketKind::Brace))
        )
        .with_span(span_of(literal, "{ w: Number }"))
        .wrap_vec()
    );
}

#[test]
fn a_variant_declaration_payload_in_square_brackets_is_an_error() {
    let literal = "enum Shape { Circle[Number] }";
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::Separator(BracketKind::Brace),
            Found::Group(OpenBracket(BracketKind::Bracket))
        )
        .with_span(span_of(literal, "[Number]"))
        .wrap_vec()
    );
}

#[test]
fn a_variant_with_leftover_leaves_the_next_variant_parsed() {
    let literal = "enum Size { Compact Full, Large }";
    let parsed = parse_iso_literal(literal);
    assert_eq!(
        error_texts(parsed.errors.reference()),
        description_or(
            Expectation::Separator(BracketKind::Brace),
            Found::Token(NonBracketTokenKind::Identifier)
        )
        .with_span(span_of(literal, "Full"))
        .wrap_vec()
    );
    let slots = &variant_list_of(entity_of(parsed.reference())).0;
    let first = as_parsed(slots[0].item.reference());
    assert_eq!(first.item.item.name, variant_name(literal, "Compact"));
    assert_eq!(
        first.extra.as_ref().map(|extra| extra.location),
        span_of(literal, "Full").wrap_some()
    );
    assert_eq!(
        variant_names(variants_of(entity_of(parsed.reference())).as_slice()),
        [
            variant_name(literal, "Compact"),
            variant_name(literal, "Large")
        ]
    );
}

#[test]
fn a_variant_name_in_an_enum_resolves_to_the_variant_declaration() {
    let literal = "enum Size { Compact }";
    let parsed = parse_iso_literal(literal);
    let (name, variant) = match node_of(parsed.reference(), literal, "Compact") {
        IsographResolutionNode::VariantNameWrapper(crate::VariantNameWrapperPath {
            inner,
            parent: VariantNameWrapperParent::Declaration(variant),
        }) => (inner, variant),
        node => panic!("expected the variant name leaf, got {node:?}"),
    };
    assert_eq!(
        name.dereference(),
        VariantNameWrapper("Compact".intern().to())
    );
    let slot = variant.parent;
    assert_eq!(slot.inner.item.location, span_of(literal, "Compact"));
    let declaration = slot.parent.parent;
    assert_eq!(
        declaration.inner.name.item,
        EntityNameWrapper("Size".intern().to())
    );
}

#[test]
fn a_variant_that_is_not_a_name_is_an_error() {
    let literal = "enum Size { 5 }";
    assert_eq!(
        errors_of(literal),
        expected(
            Expectation::VariantDeclaration,
            Found::Token(NonBracketTokenKind::NumberLiteral)
        )
        .with_span(span_of(literal, "5"))
        .wrap_vec()
    );
}

#[test]
fn the_tokens_of_an_enum_declaration() {
    let literal = "enum Size { Compact, Between(Range) }";
    assert_semantic_tokens(
        literal,
        parse_iso_literal(literal).tokens.as_slice(),
        &[
            (IsographSemanticToken::Keyword, "enum"),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                "Size",
            ),
            (IsographSemanticToken::Brace, "{"),
            (
                IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
                "Compact",
            ),
            (
                IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
                "Between",
            ),
            (IsographSemanticToken::Parenthesis, "("),
            (
                IsographSemanticToken::Type(DeclarationOrReference::Reference),
                "Range",
            ),
            (IsographSemanticToken::Parenthesis, ")"),
            (IsographSemanticToken::Brace, "}"),
        ],
    );
}

#[test]
fn a_name_parses_as_a_type() {
    let literal = "field Root.t(x: Number)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        parameter_type_of(selectable_of(parsed.reference())),
        type_named("Number", span_of(literal, "Number")).reference()
    );
}

#[test]
fn type_arguments_parse_in_order() {
    let literal = "field Root.t(x: Result<Number, String>)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let type_ = parameter_type_of(selectable_of(parsed.reference()));
    assert_eq!(type_.item.name, type_name(literal, "Result"));
    assert_eq!(
        type_arguments_of(type_.item.reference()),
        [
            type_named("Number", span_of(literal, "Number")).reference(),
            type_named("String", span_of(literal, "String")).reference(),
        ]
    );
}

#[test]
fn adjacent_closing_angle_brackets_close_nested_type_arguments() {
    let literal = "field Root.t(x: Option<Option<Number>>)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let outer = parameter_type_of(selectable_of(parsed.reference()));
    let outer_start = span_of(literal, "Option<Option").start;
    assert_eq!(outer.location, span_of(literal, "Option<Option<Number>>"));
    assert_eq!(
        outer.item.name.location,
        Span::new(outer_start, outer_start + "Option".len() as u32)
    );
    let inner = type_arguments_of(outer.item.reference());
    assert_eq!(inner[0].location, span_of(literal, "Option<Number>"));
    assert_eq!(
        type_arguments_of(inner[0].item.reference()),
        [type_named("Number", span_of(literal, "Number")).reference()]
    );
}

#[test]
fn spaces_around_angle_brackets_are_ignored() {
    let literal = "field Root.t(x: Option < Number >)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let type_ = parameter_type_of(selectable_of(parsed.reference()));
    assert_eq!(type_.item.name, type_name(literal, "Option"));
    assert_eq!(
        type_arguments_of(type_.item.reference()),
        [type_named("Number", span_of(literal, "Number")).reference()]
    );
}

#[test]
fn a_trailing_comma_in_type_arguments_parses() {
    let literal = "field Root.t(x: Result<Number, String,>)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        type_arguments_of(
            parameter_type_of(selectable_of(parsed.reference()))
                .item
                .reference()
        ),
        [
            type_named("Number", span_of(literal, "Number")).reference(),
            type_named("String", span_of(literal, "String")).reference(),
        ]
    );
}

#[test]
fn true_parses_as_a_type_name() {
    let literal = "field Root.t(x: true)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        parameter_type_of(selectable_of(parsed.reference())),
        type_named("true", span_of(literal, "true")).reference()
    );
}

#[test]
fn empty_type_arguments_are_an_error() {
    let literal = "field Root.t(x: Array<>)";
    let interior = span_of(literal, "<").end;
    assert_eq!(
        errors_of(literal),
        expected(Expectation::TypeAnnotation, Found::EndOfChunk)
            .with_span(Span::new(interior, interior))
            .wrap_vec()
    );
}

#[test]
fn type_arguments_without_a_separator_are_an_error() {
    let literal = "field Root.t(x: Result<Number String>)";
    let parsed = parse_iso_literal(literal);
    assert_eq!(
        error_texts(parsed.errors.reference()),
        expected(
            Expectation::Separator(BracketKind::Angle),
            Found::Token(NonBracketTokenKind::Identifier)
        )
        .with_span(span_of(literal, "String"))
        .wrap_vec()
    );
    let arguments = parameter_type_of(selectable_of(parsed.reference()))
        .item
        .arguments
        .as_ref()
        .expect("the fixture's type writes type arguments")
        .as_ref()
        .expect("the fixture has a nonempty list");
    let slot = as_parsed(arguments.item.0.first().item.reference());
    assert_eq!(slot.item, type_named("Number", span_of(literal, "Number")));
    assert_eq!(
        slot.extra.as_ref().map(|extra| extra.location),
        span_of(literal, "String").wrap_some()
    );
    assert_eq!(arguments.item.0.len(), 1);
}

#[test]
fn unclosed_type_arguments_are_an_error() {
    let literal = "field Root.t(x: Option<Number)";
    let open = span_of(literal, "<");
    assert_eq!(
        errors_of(literal),
        format!("Unclosed {}", OpenBracket(BracketKind::Angle))
            .with_span(open)
            .wrap_vec()
    );
}

#[test]
fn a_doubled_comma_in_type_arguments_is_an_error() {
    let literal = "field Root.t(x: Result<Number,, String>)";
    let second = span_of(literal, ",,").end - 1;
    let comma = Span::new(second, second + 1);
    assert_eq!(
        errors_of(literal),
        "A comma with no item before it."
            .to_owned()
            .with_span(comma)
            .wrap_vec()
    );
}

#[test]
fn an_empty_type_is_an_error() {
    let literal = "field Root.t(x: )";
    let end = span_of(literal, ":").end;
    assert_eq!(
        errors_of(literal),
        expected(Expectation::TypeAnnotation, Found::EndOfChunk)
            .with_span(Span::new(end, end))
            .wrap_vec()
    );
}

#[test]
fn a_qualified_variant_is_not_a_type() {
    let literal = "field Root.t(x: Size.Compact)";
    let period = span_of(literal, ".Compact").start;
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::Separator(BracketKind::Parenthesis),
            Found::Token(NonBracketTokenKind::Period)
        )
        .with_span(Span::new(period, period + 1))
        .wrap_vec()
    );
}

#[test]
fn a_name_after_a_type_is_an_error() {
    let literal = "field Root.t(x: Number String)";
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::Separator(BracketKind::Parenthesis),
            Found::Token(NonBracketTokenKind::Identifier)
        )
        .with_span(span_of(literal, "String"))
        .wrap_vec()
    );
}

#[test]
fn type_parameters_parse_in_order() {
    let literal = "entity Handle<A, B>";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let declaration = entity_of(parsed.reference());
    assert_eq!(declaration.name, type_name(literal, "Handle"));
    assert_eq!(
        type_parameters_of(declaration),
        [type_parameter(literal, "A"), type_parameter(literal, "B")]
    );
    assert_eq!(declaration.body, None);
}

#[test]
fn a_trailing_comma_in_type_parameters_parses() {
    let literal = "entity Pair<A, B,>";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        type_parameters_of(entity_of(parsed.reference())),
        [type_parameter(literal, "A"), type_parameter(literal, "B")]
    );
}

#[test]
fn empty_type_parameters_are_an_error() {
    let literal = "entity Pair<>";
    let interior = span_of(literal, "<").end;
    assert_eq!(
        errors_of(literal),
        expected(Expectation::TypeParameter, Found::EndOfChunk)
            .with_span(Span::new(interior, interior))
            .wrap_vec()
    );
}

#[test]
fn a_type_parameter_name_resolves_through_its_list_to_the_declaration() {
    let literal = "entity Pair<T, E>";
    let parsed = parse_iso_literal(literal);
    let name = match node_of(parsed.reference(), literal, "E") {
        IsographResolutionNode::TypeParameterNameWrapper(name) => name,
        node => panic!("expected the type parameter leaf, got {node:?}"),
    };
    assert_eq!(
        name.inner.dereference(),
        TypeParameterNameWrapper("E".intern().to())
    );
    let slot = name.parent;
    assert_eq!(slot.inner.item.location, span_of(literal, "E"));
    let list = slot.parent;
    assert_eq!(list.inner.0.len(), 2);
    assert!(matches!(
        list.parent,
        crate::TypeParameterListParent::EntityDeclaration(declaration)
            if declaration.inner.name == type_name(literal, "Pair")
    ));
}

#[test]
fn a_type_argument_name_resolves_through_each_enclosing_type_to_the_key() {
    let literal = "struct S { x: Option<Page<Number>> }";
    let parsed = parse_iso_literal(literal);
    let name = match node_of(parsed.reference(), literal, "Number") {
        IsographResolutionNode::EntityNameWrapper(name) => name,
        node => panic!("expected the type name leaf, got {node:?}"),
    };
    let number = match name.parent {
        EntityNameWrapperParent::TypeAnnotation(annotation) => annotation,
        parent @ EntityNameWrapperParent::EntityDeclaration(_) => {
            panic!("expected a type annotation parent, got {parent:?}")
        }
    };
    assert_eq!(number.inner.name, type_name(literal, "Number"));
    let page = enclosing_type(number);
    assert_eq!(page.inner.name, type_name(literal, "Page"));
    let option = enclosing_type(page);
    assert_eq!(option.inner.name, type_name(literal, "Option"));
    let key = match option.parent {
        TypeAnnotationParent::RecordKeyDeclaration(key) => key,
        parent => panic!("expected a record key parent, got {parent:?}"),
    };
    assert_eq!(
        key.inner.key,
        ValueKeyNameWrapper("x".intern().to()).with_span(span_of(literal, "x"))
    );
    let declaration = key.parent.parent.parent;
    assert_eq!(declaration.inner.name, type_name(literal, "S"));
}

#[test]
fn the_tokens_of_a_generic_enum_declaration() {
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
fn the_tokens_of_a_generic_record_declaration() {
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
            (
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Declaration),
                "from",
            ),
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
fn a_malformed_parameter_type_leaves_the_next_parameter_parsed() {
    let literal = "field Root.t(a: Option<>, b: Cursor)";
    let parsed = parse_iso_literal(literal);
    let interior = span_of(literal, "<").end;
    assert_eq!(
        error_texts(parsed.errors.reference()),
        expected(Expectation::TypeAnnotation, Found::EndOfChunk)
            .with_span(Span::new(interior, interior))
            .wrap_vec()
    );
    let slots = selectable_of(parsed.reference())
        .variable_definitions
        .as_ref()
        .expect("the fixture's field writes parameters")
        .item
        .0
        .reference();
    assert_eq!(slots.len(), 2);
    assert!(matches!(
        as_parsed(slots[0].item.reference())
            .item
            .item
            .type_
            .item
            .arguments,
        Some(Err(()))
    ));
    assert_eq!(slots[0].location, span_of(literal, "a: Option<>"));
    let second = as_parsed(slots[1].item.reference());
    assert_eq!(
        second.item.item.name,
        VariableNameWrapper("b".intern().to()).with_span(span_of(literal, "b"))
    );
    assert_eq!(
        second.item.item.type_,
        type_named("Cursor", span_of(literal, "Cursor"))
    );
}

#[test]
fn the_overload_header_includes_the_parent_parameters_and_stops_at_the_field_name() {
    let parsed = parse_iso_literal("field <T> Result < Option<T>,String > . map < U > to U");
    assert_eq!(parsed.errors, vec![]);
    assert_eq!(
        crate::canonical_header(selectable_of(parsed.reference())),
        "field<T> Result<Option<T>, String>.map"
    );
}

#[test]
fn type_arguments_after_to_parse() {
    let literal = "field Root.first to Page<Number>";
    let parsed = parse_iso_literal(literal);
    assert_eq!(parsed.errors, vec![]);
    let target = selectable_of(parsed.reference())
        .target_type
        .as_ref()
        .and_then(|target| target.as_ref().ok())
        .expect("the fixture's field writes `to`");
    assert_eq!(target.location, span_of(literal, "Page<Number>"));
    assert_eq!(target.item.name, type_name(literal, "Page"));
    assert_eq!(
        type_arguments_of(target.item.reference()),
        [type_named("Number", span_of(literal, "Number")).reference()]
    );
}

#[test]
fn a_qualified_variant_after_to_is_not_a_type() {
    let literal = "field User.x to Size.Compact";
    let period = span_of(literal, ".Compact").start;
    assert_eq!(
        errors_of(literal),
        description_or(
            Expectation::EndOfDeclaration,
            Found::Token(NonBracketTokenKind::Period)
        )
        .with_span(Span::new(period, period + 1))
        .wrap_vec()
    );
}

#[test]
fn a_string_under_an_item_with_a_description_is_an_item_of_its_own() {
    for (text, expectation) in [
        (
            "enum E {\n  A \"one\"\n  \"two\"\n  B\n}",
            Expectation::VariantDeclaration,
        ),
        (
            "struct P {\n  a: A \"one\"\n  \"two\"\n  b: B\n}",
            Expectation::RecordKeyDeclaration,
        ),
        (
            "field Root.f(\n  a: A \"one\"\n  \"two\"\n  b: B\n)",
            Expectation::VariableDeclaration,
        ),
    ] {
        assert_eq!(
            errors_of(text),
            expected(
                expectation,
                Found::Token(NonBracketTokenKind::StringLiteral)
            )
            .with_span(span_of(text, "\"two\""))
            .wrap_vec(),
        );
    }
}
