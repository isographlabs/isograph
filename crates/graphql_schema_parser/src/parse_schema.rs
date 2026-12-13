use common_lang_types::{DescriptionValue, DirectiveName, EntityName};
use nonempty::NonEmpty;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::keyword::{BooleanOrNullKeyword, DefinitionKeyword, ExtensionKeyword};
use crate::recovery::skip_failed_definition;
use crate::string_value::consume_string_value_if;
use crate::token_cursor::TokenCursor;
use crate::tokenize::tokenize;
use crate::type_annotation::parse_type_annotation;
use crate::value::parse_constant_value;
use crate::{
    Argument, ArgumentNameWrapper, Description, Directive, DirectiveDefinition, DirectiveLocation,
    DirectiveLocationWrapper, DirectiveNameWrapper, DirectiveRepeatability, EntityNameWrapper,
    EnumLiteralValueWrapper, EnumTypeDefinition, EnumTypeExtension, EnumValueDefinition,
    Expectation, FieldDefinition, GraphQLTokenKind, InputObjectTypeDefinition,
    InputObjectTypeExtension, InputValueDefinition, InputValueNameWrapper, InterfaceTypeDefinition,
    InterfaceTypeExtension, ObjectTypeDefinition, ObjectTypeExtension, OperationType,
    OperationTypeWrapper, ParseError, RootOperationTypeDefinition, ScalarTypeDefinition,
    ScalarTypeExtension, SchemaDefinition, SchemaExtension, SelectableNameWrapper, TypeDefinition,
    TypeExtension, TypeSystemDefinition, TypeSystemDefinitionOrExtension, TypeSystemExtension,
    UnionTypeDefinition, UnionTypeExtension,
};

/// One schema file: every top-level definition and extension, in source order, each parsed
/// or failed on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedSchema {
    pub definitions:
        Vec<Result<WithSpan<TypeSystemDefinitionOrExtension>, WithSpan<DefinitionError>>>,
}

pub fn parse_schema(text: &str) -> ParsedSchema {
    let items = tokenize(text);
    let mut cursor = TokenCursor::new(items.as_slice(), text);
    ParsedSchema {
        definitions: std::iter::from_fn(|| {
            (!cursor.at_end()).then(|| parse_definition_or_extension_or_skip(&mut cursor))
        })
        .collect(),
    }
}

/// A top-level definition or extension whose parse failed. The wrapping span is the text the
/// definition occupied, from its first token to the last token recovery skipped.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DefinitionError {
    /// The name the failed definition declared; `None` when the parse failed before the
    /// name.
    pub name: Option<DefinitionName>,
    pub error: WithSpan<ParseError>,
}

/// The name a top-level definition or extension declares.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DefinitionName {
    Entity(EntityName),
    Directive(DirectiveName),
    /// `schema` or `extend schema`, which declare the one schema.
    Schema,
}

impl DefinitionError {
    fn unnamed(error: WithSpan<ParseError>) -> Self {
        DefinitionError { name: None, error }
    }

    fn of_schema(error: WithSpan<ParseError>) -> Self {
        DefinitionError {
            name: DefinitionName::Schema.wrap_some(),
            error,
        }
    }
}

fn parse_definition_or_extension_or_skip(
    cursor: &mut TokenCursor<'_>,
) -> Result<WithSpan<TypeSystemDefinitionOrExtension>, WithSpan<DefinitionError>> {
    let start = cursor.position();
    cursor
        .spanning(parse_type_system_definition_or_extension)
        .map_err(|error| {
            skip_failed_definition(cursor, start);
            error.with_span(cursor.span_since(start))
        })
}

fn parse_type_system_definition_or_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<TypeSystemDefinitionOrExtension, DefinitionError> {
    if cursor.consume_keyword_if("extend").is_some() {
        return TypeSystemDefinitionOrExtension::Extension(parse_type_system_extension(cursor)?)
            .wrap_ok();
    }
    TypeSystemDefinitionOrExtension::Definition(parse_type_system_definition(cursor)?).wrap_ok()
}

fn parse_type_system_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<TypeSystemDefinition, DefinitionError> {
    let description = consume_description(cursor).map_err(DefinitionError::unnamed)?;
    let expectation = match description {
        Some(_) => Expectation::DefinitionKeyword,
        None => Expectation::DefinitionOrExtensionKeyword,
    };
    let keyword = cursor
        .consume_identifier_of::<DefinitionKeyword>()
        .ok_or_else(|| DefinitionError::unnamed(cursor.expected(expectation)))?;
    match keyword.item {
        DefinitionKeyword::Schema => {
            TypeSystemDefinition::Schema(parse_schema_definition(cursor, description)?)
        }
        DefinitionKeyword::Scalar => TypeSystemDefinition::Type(TypeDefinition::Scalar(
            parse_scalar_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Type => TypeSystemDefinition::Type(TypeDefinition::Object(
            parse_object_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Interface => TypeSystemDefinition::Type(TypeDefinition::Interface(
            parse_interface_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Union => TypeSystemDefinition::Type(TypeDefinition::Union(
            parse_union_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Enum => TypeSystemDefinition::Type(TypeDefinition::Enum(
            parse_enum_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Input => TypeSystemDefinition::Type(TypeDefinition::InputObject(
            parse_input_object_type_definition(cursor, description)?,
        )),
        DefinitionKeyword::Directive => {
            TypeSystemDefinition::Directive(parse_directive_definition(cursor, description)?)
        }
    }
    .wrap_ok()
}

fn parse_after_entity_name<T>(
    cursor: &mut TokenCursor<'_>,
    parse_rest: impl FnOnce(
        &mut TokenCursor<'_>,
        WithSpan<EntityNameWrapper>,
    ) -> Result<T, WithSpan<ParseError>>,
) -> Result<T, DefinitionError> {
    let name = parse_entity_name(cursor).map_err(DefinitionError::unnamed)?;
    parse_rest(cursor, name).map_err(|error| DefinitionError {
        name: DefinitionName::Entity(name.item.0).wrap_some(),
        error,
    })
}

fn consume_description(
    cursor: &mut TokenCursor<'_>,
) -> Result<Option<WithSpan<Description>>, WithSpan<ParseError>> {
    consume_string_value_if::<DescriptionValue>(cursor)
        .map(|description| description.map(|description| description.map(Description)))
}

fn parse_entity_name(
    cursor: &mut TokenCursor<'_>,
) -> Result<WithSpan<EntityNameWrapper>, WithSpan<ParseError>> {
    cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map(|name| name.interned().map(EntityNameWrapper))
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))
}

fn parse_scalar_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<ScalarTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        ScalarTypeDefinition {
            description,
            name,
            directives: parse_directives(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_object_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<ObjectTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        ObjectTypeDefinition {
            description,
            name,
            interfaces: parse_implements_interfaces(cursor)?,
            directives: parse_directives(cursor)?,
            fields: parse_fields_definition(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_interface_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<InterfaceTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        InterfaceTypeDefinition {
            description,
            name,
            interfaces: parse_implements_interfaces(cursor)?,
            directives: parse_directives(cursor)?,
            fields: parse_fields_definition(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_implements_interfaces(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<EntityNameWrapper>>, WithSpan<ParseError>> {
    match cursor.consume_keyword_if("implements") {
        None => Vec::new().wrap_ok(),
        Some(_) => parse_separated_nonempty(cursor, GraphQLTokenKind::Ampersand, parse_entity_name),
    }
}

fn parse_fields_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<FieldDefinition>>, WithSpan<ParseError>> {
    parse_optional_nonempty_group(
        cursor,
        GraphQLTokenKind::OpenBrace,
        GraphQLTokenKind::CloseBrace,
        |cursor| cursor.spanning(parse_field_definition),
    )
}

fn parse_field_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<FieldDefinition, WithSpan<ParseError>> {
    let description = consume_description(cursor)?;
    let name = cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))?
        .interned()
        .map(SelectableNameWrapper);
    let arguments = parse_arguments_definition(cursor)?;
    cursor
        .require_token(GraphQLTokenKind::Colon)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Colon)))?;
    FieldDefinition {
        description,
        name,
        arguments,
        type_: parse_type_annotation(cursor)?,
        directives: parse_directives(cursor)?,
    }
    .wrap_ok()
}

fn parse_arguments_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<InputValueDefinition>>, WithSpan<ParseError>> {
    parse_optional_nonempty_group(
        cursor,
        GraphQLTokenKind::OpenParenthesis,
        GraphQLTokenKind::CloseParenthesis,
        |cursor| cursor.spanning(parse_input_value_definition),
    )
}

fn parse_input_value_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<InputValueDefinition, WithSpan<ParseError>> {
    let description = consume_description(cursor)?;
    let name = cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))?
        .interned()
        .map(InputValueNameWrapper);
    cursor
        .require_token(GraphQLTokenKind::Colon)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Colon)))?;
    let type_ = parse_type_annotation(cursor)?;
    let default_value = match cursor.consume_token_if(GraphQLTokenKind::Equals) {
        Some(_) => parse_constant_value(cursor)?.wrap_some(),
        None => None,
    };
    InputValueDefinition {
        description,
        name,
        type_,
        default_value,
        directives: parse_directives(cursor)?,
    }
    .wrap_ok()
}

fn parse_separated_nonempty<T>(
    cursor: &mut TokenCursor<'_>,
    separator: GraphQLTokenKind,
    mut parse_item: impl FnMut(&mut TokenCursor<'_>) -> Result<WithSpan<T>, WithSpan<ParseError>>,
) -> Result<Vec<WithSpan<T>>, WithSpan<ParseError>> {
    cursor.consume_token_if(separator);
    let mut items = parse_item(cursor)?.wrap_vec();
    items.extend(
        std::iter::from_fn(|| {
            cursor
                .consume_token_if(separator)
                .map(|_| parse_item(cursor))
        })
        .collect::<Result<Vec<_>, _>>()?,
    );
    items.wrap_ok()
}

fn parse_union_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<UnionTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        UnionTypeDefinition {
            description,
            name,
            directives: parse_directives(cursor)?,
            member_types: parse_union_member_types(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_union_member_types(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<EntityNameWrapper>>, WithSpan<ParseError>> {
    match cursor.consume_token_if(GraphQLTokenKind::Equals) {
        None => Vec::new().wrap_ok(),
        Some(_) => parse_separated_nonempty(cursor, GraphQLTokenKind::Pipe, parse_entity_name),
    }
}

fn parse_enum_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<EnumTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        EnumTypeDefinition {
            description,
            name,
            directives: parse_directives(cursor)?,
            values: parse_enum_values_definition(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_enum_values_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<EnumValueDefinition>>, WithSpan<ParseError>> {
    parse_optional_nonempty_group(
        cursor,
        GraphQLTokenKind::OpenBrace,
        GraphQLTokenKind::CloseBrace,
        |cursor| cursor.spanning(parse_enum_value_definition),
    )
}

fn parse_enum_value_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<EnumValueDefinition, WithSpan<ParseError>> {
    let description = consume_description(cursor)?;
    if let Some(word) = cursor.peek_identifier_of::<BooleanOrNullKeyword>() {
        return ParseError::EnumValueCannotBeTrueFalseOrNull
            .with_span(word.location)
            .wrap_err();
    }
    let value = cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))?;
    EnumValueDefinition {
        description,
        value: value.interned().map(EnumLiteralValueWrapper),
        directives: parse_directives(cursor)?,
    }
    .wrap_ok()
}

fn parse_input_object_type_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<InputObjectTypeDefinition, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        InputObjectTypeDefinition {
            description,
            name,
            directives: parse_directives(cursor)?,
            fields: parse_input_fields_definition(cursor)?,
        }
        .wrap_ok()
    })
}

fn parse_input_fields_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<InputValueDefinition>>, WithSpan<ParseError>> {
    parse_optional_nonempty_group(
        cursor,
        GraphQLTokenKind::OpenBrace,
        GraphQLTokenKind::CloseBrace,
        |cursor| cursor.spanning(parse_input_value_definition),
    )
}

fn parse_schema_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<SchemaDefinition, DefinitionError> {
    let directives = parse_directives(cursor).map_err(DefinitionError::of_schema)?;
    cursor
        .require_token(GraphQLTokenKind::OpenBrace)
        .map_err(|()| {
            DefinitionError::of_schema(
                cursor.expected(Expectation::Token(GraphQLTokenKind::OpenBrace)),
            )
        })?;
    SchemaDefinition {
        description,
        directives,
        root_operation_types: parse_root_operation_types_after_open(cursor)
            .map_err(DefinitionError::of_schema)?,
    }
    .wrap_ok()
}

fn parse_root_operation_types_after_open(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<RootOperationTypeDefinition>>, WithSpan<ParseError>> {
    parse_nonempty_group_after_open(cursor, GraphQLTokenKind::CloseBrace, |cursor| {
        cursor.spanning(parse_root_operation_type_definition)
    })
}

fn parse_root_operation_type_definition(
    cursor: &mut TokenCursor<'_>,
) -> Result<RootOperationTypeDefinition, WithSpan<ParseError>> {
    let operation_type = cursor
        .consume_identifier_of::<OperationType>()
        .ok_or_else(|| cursor.expected(Expectation::OperationType))?
        .map(OperationTypeWrapper);
    cursor
        .require_token(GraphQLTokenKind::Colon)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Colon)))?;
    RootOperationTypeDefinition {
        operation_type,
        type_name: parse_entity_name(cursor)?,
    }
    .wrap_ok()
}

fn parse_after_directive_name<T>(
    cursor: &mut TokenCursor<'_>,
    parse_rest: impl FnOnce(
        &mut TokenCursor<'_>,
        WithSpan<DirectiveNameWrapper>,
    ) -> Result<T, WithSpan<ParseError>>,
) -> Result<T, DefinitionError> {
    let name = parse_directive_definition_name(cursor).map_err(DefinitionError::unnamed)?;
    parse_rest(cursor, name).map_err(|error| DefinitionError {
        name: DefinitionName::Directive(name.item.0).wrap_some(),
        error,
    })
}

fn parse_directive_definition(
    cursor: &mut TokenCursor<'_>,
    description: Option<WithSpan<Description>>,
) -> Result<DirectiveDefinition, DefinitionError> {
    parse_after_directive_name(cursor, |cursor, name| {
        let arguments = parse_arguments_definition(cursor)?;
        let repeatable = match cursor.consume_keyword_if("repeatable") {
            Some(_) => DirectiveRepeatability::Repeatable,
            None => DirectiveRepeatability::NotRepeatable,
        };
        cursor
            .require_keyword("on")
            .map_err(|()| cursor.expected(Expectation::Keyword("on")))?;
        DirectiveDefinition {
            description,
            name,
            arguments,
            repeatable,
            locations: parse_separated_nonempty(
                cursor,
                GraphQLTokenKind::Pipe,
                parse_directive_location,
            )?,
        }
        .wrap_ok()
    })
}

fn parse_directive_definition_name(
    cursor: &mut TokenCursor<'_>,
) -> Result<WithSpan<DirectiveNameWrapper>, WithSpan<ParseError>> {
    cursor
        .require_token(GraphQLTokenKind::At)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::At)))?;
    cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map(|name| name.interned().map(DirectiveNameWrapper))
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))
}

fn parse_directive_location(
    cursor: &mut TokenCursor<'_>,
) -> Result<WithSpan<DirectiveLocationWrapper>, WithSpan<ParseError>> {
    cursor
        .consume_identifier_of::<DirectiveLocation>()
        .map(|location| location.map(DirectiveLocationWrapper))
        .ok_or_else(|| cursor.expected(Expectation::DirectiveLocation))
}

fn parse_type_system_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<TypeSystemExtension, DefinitionError> {
    let keyword = cursor
        .consume_identifier_of::<ExtensionKeyword>()
        .ok_or_else(|| DefinitionError::unnamed(cursor.expected(Expectation::ExtensionKeyword)))?;
    match keyword.item {
        ExtensionKeyword::Schema => TypeSystemExtension::Schema(parse_schema_extension(cursor)?),
        ExtensionKeyword::Scalar => {
            TypeSystemExtension::Type(TypeExtension::Scalar(parse_scalar_type_extension(cursor)?))
        }
        ExtensionKeyword::Type => {
            TypeSystemExtension::Type(TypeExtension::Object(parse_object_type_extension(cursor)?))
        }
        ExtensionKeyword::Interface => TypeSystemExtension::Type(TypeExtension::Interface(
            parse_interface_type_extension(cursor)?,
        )),
        ExtensionKeyword::Union => {
            TypeSystemExtension::Type(TypeExtension::Union(parse_union_type_extension(cursor)?))
        }
        ExtensionKeyword::Enum => {
            TypeSystemExtension::Type(TypeExtension::Enum(parse_enum_type_extension(cursor)?))
        }
        ExtensionKeyword::Input => TypeSystemExtension::Type(TypeExtension::InputObject(
            parse_input_object_type_extension(cursor)?,
        )),
    }
    .wrap_ok()
}

fn parse_schema_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<SchemaExtension, DefinitionError> {
    let directives = parse_directives(cursor).map_err(DefinitionError::of_schema)?;
    let root_operation_types = match cursor.consume_token_if(GraphQLTokenKind::OpenBrace) {
        Some(_) => {
            parse_root_operation_types_after_open(cursor).map_err(DefinitionError::of_schema)?
        }
        None => Vec::new(),
    };
    if directives.is_empty() && root_operation_types.is_empty() {
        return DefinitionError::of_schema(cursor.expected(Expectation::DirectiveOrOpenBrace))
            .wrap_err();
    }
    SchemaExtension {
        directives,
        root_operation_types,
    }
    .wrap_ok()
}

fn parse_scalar_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<ScalarTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let directives = NonEmpty::from_vec(parse_directives(cursor)?)
            .ok_or_else(|| cursor.expected(Expectation::Directive))?;
        ScalarTypeExtension { name, directives }.wrap_ok()
    })
}

fn parse_object_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<ObjectTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let interfaces = parse_implements_interfaces(cursor)?;
        let directives = parse_directives(cursor)?;
        let fields = parse_fields_definition(cursor)?;
        if interfaces.is_empty() && directives.is_empty() && fields.is_empty() {
            return cursor
                .expected(Expectation::ImplementsDirectiveOrOpenBrace)
                .wrap_err();
        }
        ObjectTypeExtension {
            name,
            interfaces,
            directives,
            fields,
        }
        .wrap_ok()
    })
}

fn parse_interface_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<InterfaceTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let interfaces = parse_implements_interfaces(cursor)?;
        let directives = parse_directives(cursor)?;
        let fields = parse_fields_definition(cursor)?;
        if interfaces.is_empty() && directives.is_empty() && fields.is_empty() {
            return cursor
                .expected(Expectation::ImplementsDirectiveOrOpenBrace)
                .wrap_err();
        }
        InterfaceTypeExtension {
            name,
            interfaces,
            directives,
            fields,
        }
        .wrap_ok()
    })
}

fn parse_union_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<UnionTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let directives = parse_directives(cursor)?;
        let member_types = parse_union_member_types(cursor)?;
        if directives.is_empty() && member_types.is_empty() {
            return cursor.expected(Expectation::DirectiveOrEquals).wrap_err();
        }
        UnionTypeExtension {
            name,
            directives,
            member_types,
        }
        .wrap_ok()
    })
}

fn parse_enum_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<EnumTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let directives = parse_directives(cursor)?;
        let values = parse_enum_values_definition(cursor)?;
        if directives.is_empty() && values.is_empty() {
            return cursor
                .expected(Expectation::DirectiveOrOpenBrace)
                .wrap_err();
        }
        EnumTypeExtension {
            name,
            directives,
            values,
        }
        .wrap_ok()
    })
}

fn parse_input_object_type_extension(
    cursor: &mut TokenCursor<'_>,
) -> Result<InputObjectTypeExtension, DefinitionError> {
    parse_after_entity_name(cursor, |cursor, name| {
        let directives = parse_directives(cursor)?;
        let fields = parse_input_fields_definition(cursor)?;
        if directives.is_empty() && fields.is_empty() {
            return cursor
                .expected(Expectation::DirectiveOrOpenBrace)
                .wrap_err();
        }
        InputObjectTypeExtension {
            name,
            directives,
            fields,
        }
        .wrap_ok()
    })
}

fn parse_directives(
    cursor: &mut TokenCursor<'_>,
) -> Result<Vec<WithSpan<Directive>>, WithSpan<ParseError>> {
    std::iter::from_fn(|| {
        cursor
            .peek()
            .is_some_and(|token| token.item == GraphQLTokenKind::At)
            .then(|| cursor.spanning(parse_directive))
    })
    .collect()
}

fn parse_directive(cursor: &mut TokenCursor<'_>) -> Result<Directive, WithSpan<ParseError>> {
    cursor
        .require_token(GraphQLTokenKind::At)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::At)))?;
    let name = cursor
        .require_token(GraphQLTokenKind::Identifier)
        .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))?
        .interned()
        .map(DirectiveNameWrapper);
    Directive {
        name,
        arguments: parse_optional_nonempty_group(
            cursor,
            GraphQLTokenKind::OpenParenthesis,
            GraphQLTokenKind::CloseParenthesis,
            parse_argument,
        )?,
    }
    .wrap_ok()
}

fn parse_argument(
    cursor: &mut TokenCursor<'_>,
) -> Result<WithSpan<Argument>, WithSpan<ParseError>> {
    cursor.spanning(|cursor| {
        let name = cursor
            .require_token(GraphQLTokenKind::Identifier)
            .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Identifier)))?
            .interned()
            .map(ArgumentNameWrapper);
        cursor
            .require_token(GraphQLTokenKind::Colon)
            .map_err(|()| cursor.expected(Expectation::Token(GraphQLTokenKind::Colon)))?;
        Argument {
            name,
            value: parse_constant_value(cursor)?,
        }
        .wrap_ok()
    })
}

/// `open item+ close`, or no items when `open` is absent.
fn parse_optional_nonempty_group<T>(
    cursor: &mut TokenCursor<'_>,
    open: GraphQLTokenKind,
    close: GraphQLTokenKind,
    parse_item: impl FnMut(&mut TokenCursor<'_>) -> Result<WithSpan<T>, WithSpan<ParseError>>,
) -> Result<Vec<WithSpan<T>>, WithSpan<ParseError>> {
    match cursor.consume_token_if(open) {
        None => Vec::new().wrap_ok(),
        Some(_) => parse_nonempty_group_after_open(cursor, close, parse_item),
    }
}

/// `item+ close`, the open already consumed.
fn parse_nonempty_group_after_open<T>(
    cursor: &mut TokenCursor<'_>,
    close: GraphQLTokenKind,
    mut parse_item: impl FnMut(&mut TokenCursor<'_>) -> Result<WithSpan<T>, WithSpan<ParseError>>,
) -> Result<Vec<WithSpan<T>>, WithSpan<ParseError>> {
    let mut items = parse_item(cursor)?.wrap_vec();
    items.extend(parse_group_after_open(cursor, close, parse_item)?);
    items.wrap_ok()
}

/// `item* close`, the open already consumed.
pub(crate) fn parse_group_after_open<T>(
    cursor: &mut TokenCursor<'_>,
    close: GraphQLTokenKind,
    mut parse_item: impl FnMut(&mut TokenCursor<'_>) -> Result<WithSpan<T>, WithSpan<ParseError>>,
) -> Result<Vec<WithSpan<T>>, WithSpan<ParseError>> {
    std::iter::from_fn(|| match cursor.consume_token_if(close) {
        Some(_) => None,
        None if cursor.at_end() => cursor
            .expected(Expectation::Token(close))
            .wrap_err()
            .wrap_some(),
        None => parse_item(cursor).wrap_some(),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{DescriptionValue, DirectiveName, EntityName};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpan, WithSpanPostfix};

    use super::{
        DefinitionError, DefinitionName, consume_description, parse_directive_definition,
        parse_directives, parse_enum_type_definition, parse_input_object_type_definition,
        parse_interface_type_definition, parse_object_type_definition,
        parse_scalar_type_definition, parse_schema, parse_schema_definition,
        parse_type_system_extension, parse_union_type_definition,
    };
    use crate::span_of::span_of;
    use crate::test_cursor::with_cursor;
    use crate::token_cursor::TokenCursor;
    use crate::{
        ConstantValue, Description, Directive, DirectiveDefinition, DirectiveLocation,
        DirectiveRepeatability, EntityNameWrapper, EnumValueDefinition, Expectation,
        FieldDefinition, Found, GraphQLTokenKind, InputObjectTypeDefinition, IntegerValue,
        NullableTypeAnnotation, ObjectTypeDefinition, OperationType, ParseError, SchemaDefinition,
        TypeAnnotation, TypeDefinition, TypeExtension, TypeSystemDefinition,
        TypeSystemDefinitionOrExtension, TypeSystemExtension, UnionTypeDefinition,
    };

    /// Runs `parse` on `text` after its description, when it has one, and its keyword.
    fn after_keyword<T>(
        text: &str,
        parse: impl FnOnce(
            &mut TokenCursor<'_>,
            Option<WithSpan<Description>>,
        ) -> Result<T, DefinitionError>,
    ) -> Result<WithSpan<T>, DefinitionError> {
        with_cursor(text, |cursor| {
            let description =
                consume_description(cursor).expect("the fixture's description decodes");
            cursor.advance();
            cursor.spanning(|cursor| parse(cursor, description))
        })
    }

    fn entity(name: &str) -> Option<DefinitionName> {
        DefinitionName::Entity(EntityName::from(name.intern())).wrap_some()
    }

    #[test]
    fn a_scalar_is_its_name_and_directives() {
        let scalar = after_keyword("scalar Date", parse_scalar_type_definition)
            .expect("the fixture is a scalar");
        assert_eq!(scalar.location, Span::new(7, 11));
        assert_eq!(scalar.item.name.item.0, "Date");
        assert!(scalar.item.directives.is_empty());
        assert_eq!(scalar.item.description, None);

        let scalar = after_keyword(
            "scalar Date @specifiedBy(url: \"https://example.com\")",
            parse_scalar_type_definition,
        )
        .expect("the fixture is a scalar");
        assert_eq!(scalar.item.directives.len(), 1);
        let directive = scalar.item.directives[0].item.reference();
        assert_eq!(directive.name.item.0, "specifiedBy");
        assert_eq!(directive.arguments.len(), 1);
        assert_eq!(directive.arguments[0].item.name.item.0, "url");
    }

    #[test]
    fn a_scalar_that_fails_before_its_name_is_unnamed() {
        assert_eq!(
            after_keyword("scalar", parse_scalar_type_definition),
            DefinitionError {
                name: None,
                error: ParseError::expected(
                    Expectation::Token(GraphQLTokenKind::Identifier),
                    Found::EndOfFile
                )
                .with_span(Span::new(6, 6)),
            }
            .wrap_err()
        );
        let error = after_keyword("scalar 1", parse_scalar_type_definition)
            .expect_err("the fixture has no name");
        assert_eq!(error.name, None);
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::IntegerLiteral)
            )
        );
    }

    #[test]
    fn a_scalar_that_fails_after_its_name_keeps_the_name() {
        let error = after_keyword("scalar Date @a(", parse_scalar_type_definition)
            .expect_err("the fixture has an unclosed directive");
        assert_eq!(error.name, entity("Date"));
    }

    #[test]
    fn descriptions_decode() {
        with_cursor("\"a date\"", |cursor| {
            let description = consume_description(cursor)
                .expect("the fixture decodes")
                .expect("the fixture is a description");
            assert_eq!(description.item.0, "a date");
            assert_eq!(description.location, Span::new(0, 8));
        });
        with_cursor("\"\"\"\n  a\n  date\n\"\"\"", |cursor| {
            let description = consume_description(cursor)
                .expect("the fixture decodes")
                .expect("the fixture is a description");
            assert_eq!(description.item.0, "a\ndate");
        });
        with_cursor("scalar", |cursor| {
            assert_eq!(consume_description(cursor), None.wrap_ok());
            assert!(!cursor.at_end());
        });
        with_cursor(r#""\uDEAD""#, |cursor| {
            assert_eq!(
                consume_description(cursor).map_err(|error| error.item),
                ParseError::InvalidUnicodeEscape.wrap_err()
            );
        });
    }

    fn directives(text: &str) -> Result<Vec<WithSpan<Directive>>, WithSpan<ParseError>> {
        with_cursor(text, parse_directives)
    }

    fn error(text: &str) -> ParseError {
        directives(text)
            .expect_err("the fixture is an invalid directive list")
            .item
    }

    #[test]
    fn directives_parse_until_the_next_non_directive() {
        let text = "@a @b(x: 1) rest";
        with_cursor(text, |cursor| {
            let directives = parse_directives(cursor).expect("the fixture is two directives");
            assert_eq!(directives.len(), 2);
            assert_eq!(directives[0].item.name.item.0, "a");
            assert!(directives[0].item.arguments.is_empty());
            assert_eq!(directives[1].item.name.item.0, "b");
            assert_eq!(directives[1].item.arguments.len(), 1);
            let argument = &directives[1].item.arguments[0].item;
            assert_eq!(argument.name.item.0, "x");
            assert_eq!(argument.value.item, ConstantValue::Int(IntegerValue(1)));
            assert_eq!(directives[1].location, span_of(text, "@b(x: 1)"));
            assert_eq!(
                cursor.peek().map(|token| token.location),
                span_of(text, "rest").wrap_some()
            );
        });
    }

    #[test]
    fn no_directive_consumes_nothing() {
        with_cursor("rest", |cursor| {
            assert_eq!(parse_directives(cursor), Vec::new().wrap_ok());
            assert_eq!(
                cursor.peek().map(|token| token.location),
                Span::new(0, 4).wrap_some()
            );
        });
    }

    #[test]
    fn invalid_directives_are_errors() {
        assert_eq!(
            error("@a()"),
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::CloseParenthesis)
            )
        );
        assert_eq!(
            error("@"),
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::EndOfFile
            )
        );
        assert_eq!(
            error("@a(x: 1"),
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::CloseParenthesis),
                Found::EndOfFile
            )
        );
    }

    fn object(text: &str) -> ObjectTypeDefinition {
        after_keyword(text, parse_object_type_definition)
            .expect("the fixture is an object type")
            .item
    }

    fn object_error(text: &str) -> DefinitionError {
        after_keyword(text, parse_object_type_definition)
            .expect_err("the fixture is an invalid object type")
    }

    fn directive_names(directives: &[WithSpan<Directive>]) -> Vec<&'static str> {
        directives
            .iter()
            .map(|directive| intern::Lookup::lookup(directive.item.name.item.0))
            .collect()
    }

    fn names(names: &[WithSpan<EntityNameWrapper>]) -> Vec<&'static str> {
        names
            .iter()
            .map(|name| intern::Lookup::lookup(name.item.0))
            .collect()
    }

    fn field_names(fields: &[WithSpan<FieldDefinition>]) -> Vec<&'static str> {
        fields
            .iter()
            .map(|field| intern::Lookup::lookup(field.item.name.item.0))
            .collect()
    }

    /// The annotation written back as SDL.
    fn shape(annotation: &TypeAnnotation) -> String {
        match annotation {
            TypeAnnotation::Named(named) => named.0.item.0.to_string(),
            TypeAnnotation::List(list) => format!("[{}]", shape(list.0.item.reference())),
            TypeAnnotation::NonNull(non_null) => match non_null.0.item.reference() {
                NullableTypeAnnotation::Named(named) => format!("{}!", named.0.item.0),
                NullableTypeAnnotation::List(list) => {
                    format!("[{}]!", shape(list.0.item.reference()))
                }
            },
        }
    }

    #[test]
    fn an_object_has_its_fields() {
        for text in [
            "type Pet { id: ID! name: String }",
            "type Pet { id: ID!, name: String, }",
        ] {
            let pet = object(text);
            assert_eq!(pet.name.item.0, "Pet");
            assert_eq!(field_names(pet.fields.as_slice()), vec!["id", "name"]);
            assert_eq!(shape(pet.fields[0].item.type_.item.reference()), "ID!");
            assert_eq!(shape(pet.fields[1].item.type_.item.reference()), "String");
        }
    }

    #[test]
    fn an_object_without_braces_has_no_fields() {
        assert!(object("type Pet").fields.is_empty());
    }

    #[test]
    fn an_empty_or_unclosed_field_group_is_an_error() {
        assert_eq!(
            object_error("type Pet {}"),
            DefinitionError {
                name: entity("Pet"),
                error: ParseError::expected(
                    Expectation::Token(GraphQLTokenKind::Identifier),
                    Found::Token(GraphQLTokenKind::CloseBrace)
                )
                .with_span(Span::new(10, 11)),
            }
        );
        let error = object_error("type Pet {");
        assert_eq!(error.name, entity("Pet"));
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::EndOfFile
            )
        );
        let error = object_error("type Pet { id: ID!");
        assert_eq!(error.name, entity("Pet"));
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::CloseBrace),
                Found::EndOfFile
            )
        );
    }

    #[test]
    fn an_object_implements_interfaces() {
        assert_eq!(
            names(
                object("type Pet implements Node { id: ID! }")
                    .interfaces
                    .as_slice()
            ),
            "Node".wrap_vec()
        );
        assert_eq!(
            names(
                object("type Pet implements Node & Named { id: ID! }")
                    .interfaces
                    .as_slice()
            ),
            vec!["Node", "Named"]
        );
        assert_eq!(
            names(
                object("type Pet implements & Node { id: ID! }")
                    .interfaces
                    .as_slice()
            ),
            "Node".wrap_vec()
        );
        let error = object_error("type Pet implements { id: ID! }");
        assert_eq!(error.name, entity("Pet"));
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::OpenBrace)
            )
        );
    }

    #[test]
    fn an_object_and_its_fields_have_directives_and_descriptions() {
        assert_eq!(
            object("type Pet @key(fields: \"id\") { id: ID! }")
                .directives
                .len(),
            1
        );
        let pet = object("type Pet { \"the id\" id: ID! @deprecated(reason: \"no\") }");
        let id = pet.fields[0].item.reference();
        assert_eq!(
            id.description.map(|description| description.item.0),
            DescriptionValue::from("the id".intern()).wrap_some()
        );
        assert_eq!(id.directives.len(), 1);
        assert_eq!(id.directives[0].item.name.item.0, "deprecated");
    }

    #[test]
    fn a_field_has_arguments_with_defaults() {
        let pet = object("type Pet { name(lang: String = \"en\", upper: Boolean): String }");
        let arguments = pet.fields[0].item.arguments.as_slice();
        assert_eq!(arguments.len(), 2);
        assert_eq!(arguments[0].item.name.item.0, "lang");
        let Some(ConstantValue::String(default)) = arguments[0]
            .item
            .default_value
            .as_ref()
            .map(|value| value.item.clone())
        else {
            panic!("lang has a string default");
        };
        assert_eq!(default.0, "en");
        assert_eq!(arguments[1].item.name.item.0, "upper");
        assert_eq!(arguments[1].item.default_value, None);
    }

    #[test]
    fn an_empty_argument_group_or_missing_default_is_an_error() {
        let error = object_error("type Pet { name(): String }");
        assert_eq!(error.name, entity("Pet"));
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::CloseParenthesis)
            )
        );
        assert_eq!(
            object_error("type Pet { name(lang: String = ): String }")
                .error
                .item,
            ParseError::expected(
                Expectation::ConstantValue,
                Found::Token(GraphQLTokenKind::CloseParenthesis)
            )
        );
    }

    #[test]
    fn keywords_are_names() {
        assert_eq!(
            field_names(
                object("type Pet { type: String input: Int }")
                    .fields
                    .as_slice()
            ),
            vec!["type", "input"]
        );
        assert_eq!(object("type type { id: ID! }").name.item.0, "type");
    }

    #[test]
    fn an_interface_has_fields_and_interfaces() {
        let node = after_keyword(
            "interface Node { id: ID! }",
            parse_interface_type_definition,
        )
        .expect("the fixture is an interface")
        .item;
        assert_eq!(node.name.item.0, "Node");
        assert_eq!(field_names(node.fields.as_slice()), "id".wrap_vec());
        let named = after_keyword(
            "interface Named implements Node { id: ID! }",
            parse_interface_type_definition,
        )
        .expect("the fixture is an interface")
        .item;
        assert_eq!(names(named.interfaces.as_slice()), "Node".wrap_vec());
    }

    fn union(text: &str) -> UnionTypeDefinition {
        after_keyword(text, parse_union_type_definition)
            .expect("the fixture is a union")
            .item
    }

    #[test]
    fn a_union_has_its_members() {
        for text in ["union Search = Pet | User", "union Search = | Pet | User"] {
            assert_eq!(
                names(union(text).member_types.as_slice()),
                vec!["Pet", "User"],
                "for text {text:?}"
            );
        }
        assert_eq!(
            names(union("union Search = Pet").member_types.as_slice()),
            "Pet".wrap_vec()
        );
        assert!(union("union Search").member_types.is_empty());
        let directed = union("union Search @a");
        assert_eq!(
            directive_names(directed.directives.as_slice()),
            "a".wrap_vec()
        );
        assert!(directed.member_types.is_empty());
    }

    #[test]
    fn a_union_missing_a_member_is_an_error() {
        for text in ["union Search =", "union Search = |", "union Search = Pet |"] {
            let error = after_keyword(text, parse_union_type_definition)
                .expect_err("the fixture is missing a member");
            assert_eq!(error.name, entity("Search"), "for text {text:?}");
            assert_eq!(
                error.error.item,
                ParseError::expected(
                    Expectation::Token(GraphQLTokenKind::Identifier),
                    Found::EndOfFile
                ),
                "for text {text:?}"
            );
        }
    }

    fn enum_values(text: &str) -> Vec<WithSpan<EnumValueDefinition>> {
        after_keyword(text, parse_enum_type_definition)
            .expect("the fixture is an enum")
            .item
            .values
    }

    #[test]
    fn an_enum_has_its_values() {
        let values = enum_values("enum Status { AVAILABLE SOLD }");
        let names = values
            .iter()
            .map(|value| intern::Lookup::lookup(value.item.value.item.0))
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["AVAILABLE", "SOLD"]);
        let described = enum_values("enum Status { \"on sale\" AVAILABLE @deprecated }");
        assert_eq!(described.len(), 1);
        assert_eq!(
            described[0]
                .item
                .description
                .map(|description| description.item.0),
            DescriptionValue::from("on sale".intern()).wrap_some()
        );
        assert_eq!(
            directive_names(described[0].item.directives.as_slice()),
            "deprecated".wrap_vec()
        );
        assert!(enum_values("enum Status").is_empty());
        assert_eq!(
            after_keyword("enum Status {}", parse_enum_type_definition)
                .expect_err("the fixture has an empty value group")
                .error
                .item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::CloseBrace)
            )
        );
    }

    #[test]
    fn an_enum_value_cannot_be_true_false_or_null() {
        for word in ["true", "false", "null"] {
            let text = format!("enum Status {{ {word} }}");
            let error = after_keyword(text.as_str(), parse_enum_type_definition)
                .expect_err("the fixture's value is a reserved word");
            assert_eq!(error.name, entity("Status"), "for word {word:?}");
            assert_eq!(
                error.error,
                ParseError::EnumValueCannotBeTrueFalseOrNull
                    .with_span(span_of(text.as_str(), word)),
                "for word {word:?}"
            );
        }
        assert_eq!(
            enum_values("enum Status { nullable }")
                .iter()
                .map(|value| intern::Lookup::lookup(value.item.value.item.0))
                .collect::<Vec<_>>(),
            "nullable".wrap_vec()
        );
    }

    fn input_object(text: &str) -> InputObjectTypeDefinition {
        after_keyword(text, parse_input_object_type_definition)
            .expect("the fixture is an input object")
            .item
    }

    #[test]
    fn an_input_object_has_its_fields() {
        let pet = input_object("input PetInput { name: String = \"x\" tags: [String!] @a }");
        assert_eq!(pet.fields.len(), 2);
        let name = pet.fields[0].item.reference();
        assert_eq!(name.name.item.0, "name");
        let Some(ConstantValue::String(default)) =
            name.default_value.as_ref().map(|value| value.item.clone())
        else {
            panic!("name has a string default");
        };
        assert_eq!(default.0, "x");
        let tags = pet.fields[1].item.reference();
        assert_eq!(tags.name.item.0, "tags");
        assert_eq!(directive_names(tags.directives.as_slice()), "a".wrap_vec());
        assert!(input_object("input PetInput").fields.is_empty());
        assert_eq!(
            after_keyword("input PetInput {}", parse_input_object_type_definition)
                .expect_err("the fixture has an empty field group")
                .name,
            entity("PetInput")
        );
    }

    #[test]
    fn an_input_field_default_is_any_constant_value() {
        let input = input_object("input I { a: I = { b: [1, 2], c: ENUM } }");
        let Some(ConstantValue::Object(object)) = input.fields[0]
            .item
            .default_value
            .as_ref()
            .map(|value| value.item.clone())
        else {
            panic!("a has an object default");
        };
        assert_eq!(object.0.len(), 2);
        assert_eq!(object.0[0].item.name.item.0, "b");
        assert!(matches!(
            object.0[0].item.value.item,
            ConstantValue::List(_)
        ));
        assert_eq!(object.0[1].item.name.item.0, "c");
        assert!(matches!(
            object.0[1].item.value.item,
            ConstantValue::Enum(_)
        ));
    }

    fn schema(text: &str) -> SchemaDefinition {
        after_keyword(text, parse_schema_definition)
            .expect("the fixture is a schema definition")
            .item
    }

    fn schema_error(text: &str) -> DefinitionError {
        after_keyword(text, parse_schema_definition)
            .expect_err("the fixture is an invalid schema definition")
    }

    fn root_operation_types(schema: &SchemaDefinition) -> Vec<(OperationType, &'static str)> {
        schema
            .root_operation_types
            .iter()
            .map(|root| {
                (
                    root.item.operation_type.item.0,
                    intern::Lookup::lookup(root.item.type_name.item.0),
                )
            })
            .collect()
    }

    #[test]
    fn a_schema_lists_its_root_operation_types() {
        assert_eq!(
            root_operation_types(
                schema("schema { query: Query mutation: Mutation subscription: Subscription }")
                    .reference()
            ),
            vec![
                (OperationType::Query, "Query"),
                (OperationType::Mutation, "Mutation"),
                (OperationType::Subscription, "Subscription"),
            ]
        );
        let described = schema("\"the schema\" schema @a { query: Query }");
        assert_eq!(
            described.description.map(|description| description.item.0),
            DescriptionValue::from("the schema".intern()).wrap_some()
        );
        assert_eq!(
            directive_names(described.directives.as_slice()),
            "a".wrap_vec()
        );
        assert_eq!(
            root_operation_types(schema("schema { query: Query query: Other }").reference()),
            vec![
                (OperationType::Query, "Query"),
                (OperationType::Query, "Other")
            ]
        );
    }

    #[test]
    fn an_invalid_schema_is_an_error_of_the_schema() {
        assert_eq!(
            schema_error("schema {}"),
            DefinitionError {
                name: DefinitionName::Schema.wrap_some(),
                error: ParseError::expected(
                    Expectation::OperationType,
                    Found::Token(GraphQLTokenKind::CloseBrace)
                )
                .with_span(Span::new(8, 9)),
            }
        );
        let error = schema_error("schema");
        assert_eq!(error.name, DefinitionName::Schema.wrap_some());
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::OpenBrace),
                Found::EndOfFile
            )
        );
        let text = "schema { foo: Query }";
        assert_eq!(
            schema_error(text).error,
            ParseError::expected(
                Expectation::OperationType,
                Found::Token(GraphQLTokenKind::Identifier)
            )
            .with_span(span_of(text, "foo"))
        );
    }

    fn directive_definition(text: &str) -> DirectiveDefinition {
        after_keyword(text, parse_directive_definition)
            .expect("the fixture is a directive definition")
            .item
    }

    fn directive_error(text: &str) -> DefinitionError {
        after_keyword(text, parse_directive_definition)
            .expect_err("the fixture is an invalid directive definition")
    }

    fn locations(definition: &DirectiveDefinition) -> Vec<DirectiveLocation> {
        definition
            .locations
            .iter()
            .map(|location| location.item.0)
            .collect()
    }

    fn directive_named(name: &str) -> Option<DefinitionName> {
        DefinitionName::Directive(DirectiveName::from(name.intern())).wrap_some()
    }

    #[test]
    fn a_directive_definition_has_its_parts() {
        let one_of = directive_definition("directive @oneOf on INPUT_OBJECT");
        assert_eq!(one_of.name.item.0, "oneOf");
        assert!(one_of.arguments.is_empty());
        assert_eq!(one_of.repeatable, DirectiveRepeatability::NotRepeatable);
        assert_eq!(
            locations(one_of.reference()),
            DirectiveLocation::InputObject.wrap_vec()
        );
        for text in [
            "directive @a(x: Int = 1) repeatable on FIELD | OBJECT",
            "directive @a on | FIELD | OBJECT",
        ] {
            let definition = directive_definition(text);
            assert_eq!(
                locations(definition.reference()),
                vec![DirectiveLocation::Field, DirectiveLocation::Object],
                "for text {text:?}"
            );
        }
        let repeatable = directive_definition("directive @a(x: Int = 1) repeatable on FIELD");
        assert_eq!(
            repeatable
                .arguments
                .iter()
                .map(|argument| intern::Lookup::lookup(argument.item.name.item.0))
                .collect::<Vec<_>>(),
            "x".wrap_vec()
        );
        assert_eq!(repeatable.repeatable, DirectiveRepeatability::Repeatable);
    }

    #[test]
    fn every_directive_location_parses() {
        let definition = directive_definition(
            "directive @a on QUERY | MUTATION | SUBSCRIPTION | FIELD | FRAGMENT_DEFINITION | FRAGMENT_SPREAD | INLINE_FRAGMENT | VARIABLE_DEFINITION | SCHEMA | SCALAR | OBJECT | FIELD_DEFINITION | ARGUMENT_DEFINITION | INTERFACE | UNION | ENUM | ENUM_VALUE | INPUT_OBJECT | INPUT_FIELD_DEFINITION",
        );
        assert_eq!(
            locations(definition.reference()),
            vec![
                DirectiveLocation::Query,
                DirectiveLocation::Mutation,
                DirectiveLocation::Subscription,
                DirectiveLocation::Field,
                DirectiveLocation::FragmentDefinition,
                DirectiveLocation::FragmentSpread,
                DirectiveLocation::InlineFragment,
                DirectiveLocation::VariableDefinition,
                DirectiveLocation::Schema,
                DirectiveLocation::Scalar,
                DirectiveLocation::Object,
                DirectiveLocation::FieldDefinition,
                DirectiveLocation::ArgumentDefinition,
                DirectiveLocation::Interface,
                DirectiveLocation::Union,
                DirectiveLocation::Enum,
                DirectiveLocation::EnumValue,
                DirectiveLocation::InputObject,
                DirectiveLocation::InputFieldDefinition,
            ]
        );
    }

    #[test]
    fn an_unknown_directive_location_is_an_error() {
        for (text, word) in [
            ("directive @a on FOO", "FOO"),
            ("directive @a on field", "field"),
        ] {
            assert_eq!(
                directive_error(text),
                DefinitionError {
                    name: directive_named("a"),
                    error: ParseError::expected(
                        Expectation::DirectiveLocation,
                        Found::Token(GraphQLTokenKind::Identifier)
                    )
                    .with_span(span_of(text, word)),
                }
            );
        }
    }

    #[test]
    fn an_invalid_directive_definition_is_an_error() {
        assert_eq!(
            directive_error("directive @a FIELD").error.item,
            ParseError::expected(
                Expectation::Keyword("on"),
                Found::Token(GraphQLTokenKind::Identifier)
            )
        );
        assert_eq!(
            directive_error("directive @a on").error.item,
            ParseError::expected(Expectation::DirectiveLocation, Found::EndOfFile)
        );
        assert_eq!(
            directive_error("directive @a() on FIELD").error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::Identifier),
                Found::Token(GraphQLTokenKind::CloseParenthesis)
            )
        );
        let error = directive_error("directive a on FIELD");
        assert_eq!(error.name, None);
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::At),
                Found::Token(GraphQLTokenKind::Identifier)
            )
        );
    }

    #[test]
    fn a_directive_named_like_a_keyword_parses() {
        let text = "directive @type on FIELD";
        let definition = directive_definition(text);
        assert_eq!(definition.name.item.0, "type");
        assert_eq!(definition.name.location, span_of(text, "type"));
    }

    /// Runs `parse_type_system_extension` on `text` after its `extend`.
    fn after_extend(text: &str) -> Result<TypeSystemExtension, DefinitionError> {
        with_cursor(text, |cursor| {
            cursor.advance();
            parse_type_system_extension(cursor)
        })
    }

    fn extension(text: &str) -> TypeSystemExtension {
        after_extend(text).expect("the fixture is an extension")
    }

    fn extension_error(text: &str) -> DefinitionError {
        after_extend(text).expect_err("the fixture is an invalid extension")
    }

    #[test]
    fn an_object_extension_needs_one_of_its_parts() {
        let TypeSystemExtension::Type(TypeExtension::Object(pet)) =
            extension("extend type Pet { nickname: String }")
        else {
            panic!("the fixture extends an object");
        };
        assert_eq!(pet.name.item.0, "Pet");
        assert_eq!(field_names(pet.fields.as_slice()), "nickname".wrap_vec());
        for text in ["extend type Pet implements Node", "extend type Pet @a"] {
            assert!(
                matches!(
                    extension(text),
                    TypeSystemExtension::Type(TypeExtension::Object(_))
                ),
                "for text {text:?}"
            );
        }
        assert_eq!(
            extension_error("extend type Pet"),
            DefinitionError {
                name: entity("Pet"),
                error: ParseError::expected(
                    Expectation::ImplementsDirectiveOrOpenBrace,
                    Found::EndOfFile
                )
                .with_span(Span::new(15, 15)),
            }
        );
    }

    #[test]
    fn an_interface_extension_needs_one_of_its_parts() {
        assert!(matches!(
            extension("extend interface Node { id: ID! }"),
            TypeSystemExtension::Type(TypeExtension::Interface(_))
        ));
        let error = extension_error("extend interface Node");
        assert_eq!(error.name, entity("Node"));
        assert_eq!(
            error.error.item,
            ParseError::expected(
                Expectation::ImplementsDirectiveOrOpenBrace,
                Found::EndOfFile
            )
        );
    }

    #[test]
    fn a_scalar_extension_needs_a_directive() {
        let TypeSystemExtension::Type(TypeExtension::Scalar(date)) =
            extension("extend scalar Date @a")
        else {
            panic!("the fixture extends a scalar");
        };
        assert_eq!(date.directives.len(), 1);
        assert_eq!(date.directives.first().item.name.item.0, "a");
        let error = extension_error("extend scalar Date");
        assert_eq!(error.name, entity("Date"));
        assert_eq!(
            error.error.item,
            ParseError::expected(Expectation::Directive, Found::EndOfFile)
        );
    }

    #[test]
    fn a_union_extension_needs_one_of_its_parts() {
        for text in ["extend union Search = Photo", "extend union Search @a"] {
            assert!(
                matches!(
                    extension(text),
                    TypeSystemExtension::Type(TypeExtension::Union(_))
                ),
                "for text {text:?}"
            );
        }
        let error = extension_error("extend union Search");
        assert_eq!(error.name, entity("Search"));
        assert_eq!(
            error.error.item,
            ParseError::expected(Expectation::DirectiveOrEquals, Found::EndOfFile)
        );
    }

    #[test]
    fn an_enum_extension_needs_one_of_its_parts() {
        for text in ["extend enum Status { LOST }", "extend enum Status @a"] {
            assert!(
                matches!(
                    extension(text),
                    TypeSystemExtension::Type(TypeExtension::Enum(_))
                ),
                "for text {text:?}"
            );
        }
        let error = extension_error("extend enum Status");
        assert_eq!(error.name, entity("Status"));
        assert_eq!(
            error.error.item,
            ParseError::expected(Expectation::DirectiveOrOpenBrace, Found::EndOfFile)
        );
    }

    #[test]
    fn an_input_object_extension_needs_one_of_its_parts() {
        for text in [
            "extend input PetInput { age: Int }",
            "extend input PetInput @a",
        ] {
            assert!(
                matches!(
                    extension(text),
                    TypeSystemExtension::Type(TypeExtension::InputObject(_))
                ),
                "for text {text:?}"
            );
        }
        let error = extension_error("extend input PetInput");
        assert_eq!(error.name, entity("PetInput"));
        assert_eq!(
            error.error.item,
            ParseError::expected(Expectation::DirectiveOrOpenBrace, Found::EndOfFile)
        );
    }

    #[test]
    fn a_schema_extension_needs_one_of_its_parts() {
        let TypeSystemExtension::Schema(mutation) =
            extension("extend schema { mutation: Mutation }")
        else {
            panic!("the fixture extends the schema");
        };
        assert_eq!(mutation.root_operation_types.len(), 1);
        assert_eq!(
            mutation.root_operation_types[0].item.operation_type.item.0,
            OperationType::Mutation
        );
        let TypeSystemExtension::Schema(directed) = extension("extend schema @a") else {
            panic!("the fixture extends the schema");
        };
        assert_eq!(
            directive_names(directed.directives.as_slice()),
            "a".wrap_vec()
        );
        let error = extension_error("extend schema");
        assert_eq!(error.name, DefinitionName::Schema.wrap_some());
        assert_eq!(
            error.error.item,
            ParseError::expected(Expectation::DirectiveOrOpenBrace, Found::EndOfFile)
        );
    }

    #[test]
    fn a_directive_cannot_be_extended() {
        let text = "extend directive @a on FIELD";
        assert_eq!(
            extension_error(text),
            DefinitionError {
                name: None,
                error: ParseError::expected(
                    Expectation::ExtensionKeyword,
                    Found::Token(GraphQLTokenKind::Identifier)
                )
                .with_span(span_of(text, "directive")),
            }
        );
        assert_eq!(
            extension_error("extend").error.item,
            ParseError::expected(Expectation::ExtensionKeyword, Found::EndOfFile)
        );
    }

    type Entry = Result<WithSpan<TypeSystemDefinitionOrExtension>, WithSpan<DefinitionError>>;

    fn entries(text: &str) -> Vec<Entry> {
        parse_schema(text).definitions
    }

    fn only_entry(text: &str) -> Entry {
        let mut entries = entries(text);
        assert_eq!(entries.len(), 1, "for text {text:?}");
        entries.remove(0)
    }

    /// The name the definition or extension declares, or the name a failed one declared.
    fn entry_name(entry: &Entry) -> Option<DefinitionName> {
        match entry {
            Ok(definition) => match definition.item.reference() {
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                    definition,
                )) => DefinitionName::Entity(match definition {
                    TypeDefinition::Scalar(scalar) => scalar.name.item.0,
                    TypeDefinition::Object(object) => object.name.item.0,
                    TypeDefinition::Interface(interface) => interface.name.item.0,
                    TypeDefinition::Union(union) => union.name.item.0,
                    TypeDefinition::Enum(enum_) => enum_.name.item.0,
                    TypeDefinition::InputObject(input) => input.name.item.0,
                })
                .wrap_some(),
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Directive(
                    directive,
                )) => DefinitionName::Directive(directive.name.item.0).wrap_some(),
                TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Schema(_))
                | TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Schema(_)) => {
                    DefinitionName::Schema.wrap_some()
                }
                TypeSystemDefinitionOrExtension::Extension(TypeSystemExtension::Type(
                    extension,
                )) => DefinitionName::Entity(match extension {
                    TypeExtension::Scalar(scalar) => scalar.name.item.0,
                    TypeExtension::Object(object) => object.name.item.0,
                    TypeExtension::Interface(interface) => interface.name.item.0,
                    TypeExtension::Union(union) => union.name.item.0,
                    TypeExtension::Enum(enum_) => enum_.name.item.0,
                    TypeExtension::InputObject(input) => input.name.item.0,
                })
                .wrap_some(),
            },
            Err(error) => error.item.name,
        }
    }

    /// `Ok` or `Err` with the declared name, for each entry.
    fn outline(text: &str) -> Vec<Result<Option<DefinitionName>, Option<DefinitionName>>> {
        entries(text)
            .iter()
            .map(|entry| match entry {
                Ok(_) => entry_name(entry).wrap_ok(),
                Err(_) => entry_name(entry).wrap_err(),
            })
            .collect()
    }

    #[test]
    fn a_file_without_definitions_has_no_entries() {
        for text in ["", "   ", "# only a comment\n"] {
            assert_eq!(entries(text), vec![], "for text {text:?}");
        }
    }

    #[test]
    fn a_scalar_is_one_definition_spanning_its_text() {
        let text = "scalar Date";
        let scalar = only_entry(text).expect("the fixture is a scalar");
        assert_eq!(scalar.location, span_of(text, text));
        assert!(matches!(
            scalar.item,
            TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
                TypeDefinition::Scalar(_)
            ))
        ));
    }

    #[test]
    fn a_described_definition_spans_its_description() {
        let text = "\"a date\" scalar Date";
        let scalar = only_entry(text).expect("the fixture is a scalar");
        assert_eq!(scalar.location, span_of(text, text));
        let TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
            TypeDefinition::Scalar(scalar),
        )) = scalar.item
        else {
            panic!("the fixture is a scalar");
        };
        assert_eq!(
            scalar.description.map(|description| description.item.0),
            DescriptionValue::from("a date".intern()).wrap_some()
        );
    }

    #[test]
    fn definitions_follow_each_other_without_separators() {
        assert_eq!(
            outline("scalar Date scalar Time"),
            vec![entity("Date").wrap_ok(), entity("Time").wrap_ok()]
        );
        let entries = entries("type Pet { id: ID! } extend type Pet { name: String } scalar Date");
        assert_eq!(entries.len(), 3);
        assert!(matches!(
            entries[0].as_ref().map(|entry| entry.item.reference()),
            Ok(TypeSystemDefinitionOrExtension::Definition(_))
        ));
        assert!(matches!(
            entries[1].as_ref().map(|entry| entry.item.reference()),
            Ok(TypeSystemDefinitionOrExtension::Extension(_))
        ));
        assert!(matches!(
            entries[2].as_ref().map(|entry| entry.item.reference()),
            Ok(TypeSystemDefinitionOrExtension::Definition(_))
        ));
    }

    #[test]
    fn every_definition_and_extension_kind_is_its_variant() {
        let definition =
            |text: &str| match only_entry(text).expect("the fixture is a definition").item {
                TypeSystemDefinitionOrExtension::Definition(definition) => definition,
                TypeSystemDefinitionOrExtension::Extension(_) => {
                    panic!("the fixture is a definition, not an extension")
                }
            };
        assert!(matches!(
            definition("schema { query: Query }"),
            TypeSystemDefinition::Schema(_)
        ));
        assert!(matches!(
            definition("scalar Date"),
            TypeSystemDefinition::Type(TypeDefinition::Scalar(_))
        ));
        assert!(matches!(
            definition("type Pet { id: ID! }"),
            TypeSystemDefinition::Type(TypeDefinition::Object(_))
        ));
        assert!(matches!(
            definition("interface Node { id: ID! }"),
            TypeSystemDefinition::Type(TypeDefinition::Interface(_))
        ));
        assert!(matches!(
            definition("union Search = Pet | User"),
            TypeSystemDefinition::Type(TypeDefinition::Union(_))
        ));
        assert!(matches!(
            definition("enum Status { AVAILABLE SOLD }"),
            TypeSystemDefinition::Type(TypeDefinition::Enum(_))
        ));
        assert!(matches!(
            definition("input PetInput { name: String }"),
            TypeSystemDefinition::Type(TypeDefinition::InputObject(_))
        ));
        assert!(matches!(
            definition("directive @oneOf on INPUT_OBJECT"),
            TypeSystemDefinition::Directive(_)
        ));

        let extension =
            |text: &str| match only_entry(text).expect("the fixture is an extension").item {
                TypeSystemDefinitionOrExtension::Extension(extension) => extension,
                TypeSystemDefinitionOrExtension::Definition(_) => {
                    panic!("the fixture is an extension, not a definition")
                }
            };
        assert!(matches!(
            extension("extend schema { mutation: Mutation }"),
            TypeSystemExtension::Schema(_)
        ));
        assert!(matches!(
            extension("extend scalar Date @a"),
            TypeSystemExtension::Type(TypeExtension::Scalar(_))
        ));
        assert!(matches!(
            extension("extend type Pet { nickname: String }"),
            TypeSystemExtension::Type(TypeExtension::Object(_))
        ));
        assert!(matches!(
            extension("extend interface Node { id: ID! }"),
            TypeSystemExtension::Type(TypeExtension::Interface(_))
        ));
        assert!(matches!(
            extension("extend union Search = Photo"),
            TypeSystemExtension::Type(TypeExtension::Union(_))
        ));
        assert!(matches!(
            extension("extend enum Status { LOST }"),
            TypeSystemExtension::Type(TypeExtension::Enum(_))
        ));
        assert!(matches!(
            extension("extend input PetInput { age: Int }"),
            TypeSystemExtension::Type(TypeExtension::InputObject(_))
        ));
    }

    #[test]
    fn an_unknown_word_is_an_unnamed_error() {
        assert_eq!(
            only_entry("foo"),
            DefinitionError {
                name: None,
                error: ParseError::expected(
                    Expectation::DefinitionOrExtensionKeyword,
                    Found::Token(GraphQLTokenKind::Identifier)
                )
                .with_span(Span::new(0, 3)),
            }
            .with_span(Span::new(0, 3))
            .wrap_err()
        );
        let text = "\"desc\" foo";
        let error = only_entry(text).expect_err("the fixture has no keyword");
        assert_eq!(
            error.item.error,
            ParseError::expected(
                Expectation::DefinitionKeyword,
                Found::Token(GraphQLTokenKind::Identifier)
            )
            .with_span(span_of(text, "foo"))
        );
    }

    #[test]
    fn a_description_before_extend_is_an_error_and_the_extension_parses() {
        let text = "\"desc\" extend type Pet { a: A }";
        let entries = entries(text);
        assert_eq!(entries.len(), 2);
        let error = entries[0]
            .as_ref()
            .expect_err("a description cannot precede extend");
        assert_eq!(
            error.item.error,
            ParseError::expected(
                Expectation::DefinitionKeyword,
                Found::Token(GraphQLTokenKind::Identifier)
            )
            .with_span(span_of(text, "extend"))
        );
        assert_eq!(error.location, span_of(text, "\"desc\""));
        assert!(matches!(
            entries[1].as_ref().map(|entry| entry.item.reference()),
            Ok(TypeSystemDefinitionOrExtension::Extension(
                TypeSystemExtension::Type(TypeExtension::Object(_))
            ))
        ));
    }

    #[test]
    fn a_failed_schema_definition_or_extension_names_the_schema() {
        let schema = DefinitionName::Schema.wrap_some();
        assert_eq!(
            outline("schema { query: } extend schema { mutation: } type { a: A }"),
            vec![schema.wrap_err(), schema.wrap_err(), None.wrap_err()]
        );
    }

    #[test]
    fn recovery_continues_after_a_broken_definition() {
        assert_eq!(
            outline("type A { a: ! } type B { b: B }"),
            vec![entity("A").wrap_err(), entity("B").wrap_ok()]
        );
        assert_eq!(
            outline("type A { a: B } type B { b: ! }"),
            vec![entity("A").wrap_ok(), entity("B").wrap_err()]
        );
        assert_eq!(
            outline("type A { a(x: { y: ! }): B type: C } type D { d: D }"),
            vec![entity("A").wrap_err(), entity("D").wrap_ok()]
        );
        assert_eq!(
            outline("type A { a: ! } type B { b: ! } type C { c: C }"),
            vec![
                entity("A").wrap_err(),
                entity("B").wrap_err(),
                entity("C").wrap_ok()
            ]
        );
        assert_eq!(
            outline("extend type A { a: ! } extend type B { b: B }"),
            vec![entity("A").wrap_err(), entity("B").wrap_ok()]
        );
    }

    #[test]
    fn an_unclosed_group_skips_to_the_end_of_the_file() {
        let text = "type A { a: B";
        let error = only_entry(text).expect_err("the fixture is unclosed");
        assert_eq!(error.item.name, entity("A"));
        assert_eq!(
            error.item.error.item,
            ParseError::expected(
                Expectation::Token(GraphQLTokenKind::CloseBrace),
                Found::EndOfFile
            )
        );
        assert_eq!(error.location, span_of(text, text));
        assert_eq!(
            outline("scalar A @x( scalar B"),
            entity("A").wrap_err().wrap_vec()
        );
    }

    #[test]
    fn stray_closers_are_one_error() {
        assert_eq!(
            outline("} scalar A"),
            vec![None.wrap_err(), entity("A").wrap_ok()]
        );
        assert_eq!(
            outline(") ) ] scalar A"),
            vec![None.wrap_err(), entity("A").wrap_ok()]
        );
    }

    #[test]
    fn a_failed_entry_spans_its_description() {
        let text = "\"described\" type A { a: ! } type B { b: B }";
        let entries = entries(text);
        assert_eq!(entries.len(), 2);
        let error = entries[0].as_ref().expect_err("A is broken");
        assert_eq!(error.item.name, entity("A"));
        assert_eq!(
            error.location,
            span_of(text, "\"described\" type A { a: ! }")
        );
        assert_eq!(entry_name(entries[1].reference()), entity("B"));
        assert!(entries[1].is_ok());
    }

    #[test]
    fn a_description_followed_by_a_keyword_restarts_parsing() {
        let text = "foo \"desc\" scalar A";
        let entries = entries(text);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0].as_ref().map_err(|error| error.location),
            span_of(text, "foo").wrap_err()
        );
        let Ok(scalar) = entries[1].reference() else {
            panic!("A parses");
        };
        let TypeSystemDefinitionOrExtension::Definition(TypeSystemDefinition::Type(
            TypeDefinition::Scalar(scalar),
        )) = scalar.item.reference()
        else {
            panic!("A is a scalar");
        };
        assert_eq!(
            scalar.description.map(|description| description.item.0),
            DescriptionValue::from("desc".intern()).wrap_some()
        );
    }

    #[test]
    fn a_failing_keyword_starts_the_next_definition() {
        assert_eq!(
            outline("directive @a on scalar Date"),
            vec![directive_named("a").wrap_err(), entity("Date").wrap_ok()]
        );
    }

    #[test]
    fn unknown_words_and_numbers_are_one_error_each_run() {
        let text = "foo bar scalar A";
        let entries = entries(text);
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0].as_ref().map_err(|error| error.location),
            span_of(text, "foo bar").wrap_err()
        );
        assert_eq!(entry_name(entries[1].reference()), entity("A"));
        assert_eq!(outline("1 2 3"), None.wrap_err().wrap_vec());
    }
}
