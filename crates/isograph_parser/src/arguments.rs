use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::{WithSpan, WithSpanPostfix};

use crate::chunk_stream::ItemCursor;
use crate::{
    AstError, BracketKind, ChunkContentItem, CommaWithoutItem, DeclarationOrReference,
    EntityNameWrapper, Expectation, IsographFieldDirectivePath, IsographResolutionNode,
    IsographSemanticToken, NonBracketToken, NonBracketTokenKind, RecordKeyDeclarationPath,
    SelectionPath, Slot, TypeArgumentList, UnparsedChunkItems, VariableDeclarationPath,
    VariantNameWrapper, consume_type_argument_list, first_chunk,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ArgumentList {
    #[resolve_field]
    pub slots: Vec<WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

#[derive(Debug)]
pub enum ArgumentListParent<'a> {
    Selection(SelectionPath<'a>),
    IsographFieldDirective(IsographFieldDirectivePath<'a>),
}

/// `{ from: 1, to: 2 }`, the payload of a record value, in source order.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityValuePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ObjectLiteral {
    #[resolve_field]
    pub slots: Vec<WithSpan<Result<Slot<ObjectEntry, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// `Array<Number>[1, 2]`, `Array[1, 2]` or `[1, 2]`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListLiteral {
    #[resolve_field]
    #[parent_variant(List)]
    pub type_: Option<WithSpan<ValueType>>,
    #[resolve_field]
    pub items: WithSpan<ListItems>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ListLiteralPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListItems {
    #[resolve_field]
    pub slots:
        Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// The type that a list or a constructed value writes before its payload.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ValueTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ValueType {
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}

/// `Cursor("a")` or `Range { from: 1 }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityValue {
    #[resolve_field]
    #[parent_variant(Entity)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    pub payload: WithSpan<ConstructorPayload>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityValuePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum ConstructorPayload {
    /// `("a")`
    Wrapped(#[parent_variant(Entity)] Box<WrappedValue>),
    /// `{ from: 1 }`
    Record(ObjectLiteral),
}

/// `("a")` or `(5)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedValue {
    #[resolve_field]
    pub item: WithSpan<Result<Slot<PayloadValue, UnparsedChunkItems>, UnparsedChunkItems>>,
    /// The chunks after the first, `2` in `(1, 2)`. Each is an error.
    #[resolve_field]
    #[parent_variant(WrappedValueExtra)]
    pub extra: Vec<WithSpan<UnparsedChunkItems>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// The value in a `WrappedValue`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = PayloadValueSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct PayloadValue(
    #[resolve_field]
    #[parent_variant(Payload)]
    pub WithSpan<NonConstantValue>,
);

/// `Size.Compact` or `Option.Some(5)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    #[parent_variant(Value)]
    pub variant: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}

#[derive(Debug)]
pub enum ValueTypeParent<'a> {
    List(ListLiteralPath<'a>),
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum WrappedValueParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum ValueKeyNameWrapperParent<'a> {
    ObjectEntry(ObjectEntryPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Argument(
    #[resolve_field]
    #[parent_variant(Argument)]
    pub WithSpan<NonConstantValue>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ObjectEntrySlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ObjectEntry {
    #[resolve_field]
    #[parent_variant(ObjectEntry)]
    pub name: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    #[parent_variant(ObjectEntry)]
    pub value: WithSpan<NonConstantValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ListLiteralValueSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListLiteralValue {
    #[resolve_field]
    #[parent_variant(List)]
    pub value: WithSpan<NonConstantValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Float(FloatValue),
    Boolean(BooleanValue),
    List(ListLiteral),
    Entity(Box<EntityValue>),
    Variant(Box<VariantValue>),
}

#[derive(Debug)]
pub enum VariableNameWrapperParent<'a> {
    Declaration(VariableDeclarationPath<'a>),
    Usage(NonConstantValueParent<'a>),
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct StringLiteralValueWrapper(pub common_lang_types::StringLiteralValue);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
/// The text of an integer with its sign, `-0`, `9007199254740993`.
pub struct IntegerValue(pub common_lang_types::NumberLiteralText);

/// The text of a float with its sign, `1.5`, `-1e10`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct FloatValue(pub common_lang_types::NumberLiteralText);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct BooleanValue(pub Boolean);

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Boolean {
    True,
    False,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ValueKeyNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ValueKeyNameWrapper(pub common_lang_types::ValueKeyName);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariableNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableNameWrapper(pub common_lang_types::VariableName);

#[derive(Debug)]
pub enum NonConstantValueParent<'a> {
    Argument(Box<ArgumentPath<'a>>),
    ObjectEntry(Box<ObjectEntryPath<'a>>),
    List(Box<ListLiteralValuePath<'a>>),
    Payload(Box<PayloadValuePath<'a>>),
}

pub type ArgumentListPath<'a> = PositionResolutionPath<&'a ArgumentList, ArgumentListParent<'a>>;

pub type ObjectLiteralPath<'a> = PositionResolutionPath<&'a ObjectLiteral, EntityValuePath<'a>>;

pub type ListLiteralPath<'a> = PositionResolutionPath<&'a ListLiteral, NonConstantValueParent<'a>>;

pub type ListItemsPath<'a> = PositionResolutionPath<&'a ListItems, ListLiteralPath<'a>>;

pub type ListLiteralValueSlotPath<'a> =
    PositionResolutionPath<&'a Slot<ListLiteralValue, UnparsedChunkItems>, ListItemsPath<'a>>;

pub type ValueTypePath<'a> = PositionResolutionPath<&'a ValueType, ValueTypeParent<'a>>;

pub type EntityValuePath<'a> = PositionResolutionPath<&'a EntityValue, NonConstantValueParent<'a>>;

pub type WrappedValuePath<'a> = PositionResolutionPath<&'a WrappedValue, WrappedValueParent<'a>>;

pub type PayloadValueSlotPath<'a> =
    PositionResolutionPath<&'a Slot<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>>;

pub type PayloadValuePath<'a> = PositionResolutionPath<&'a PayloadValue, PayloadValueSlotPath<'a>>;

pub type VariantValuePath<'a> =
    PositionResolutionPath<&'a VariantValue, NonConstantValueParent<'a>>;

pub type FloatValuePath<'a> = PositionResolutionPath<&'a FloatValue, NonConstantValueParent<'a>>;

pub type ListLiteralValuePath<'a> =
    PositionResolutionPath<&'a ListLiteralValue, ListLiteralValueSlotPath<'a>>;

pub type ArgumentSlotPath<'a> =
    PositionResolutionPath<&'a Slot<Argument, UnparsedChunkItems>, ArgumentListPath<'a>>;

pub type ObjectEntrySlotPath<'a> =
    PositionResolutionPath<&'a Slot<ObjectEntry, UnparsedChunkItems>, ObjectLiteralPath<'a>>;

pub type ArgumentPath<'a> = PositionResolutionPath<&'a Argument, ArgumentSlotPath<'a>>;

pub type ObjectEntryPath<'a> = PositionResolutionPath<&'a ObjectEntry, ObjectEntrySlotPath<'a>>;

pub type StringLiteralValueWrapperPath<'a> =
    PositionResolutionPath<&'a StringLiteralValueWrapper, NonConstantValueParent<'a>>;

pub type IntegerValuePath<'a> =
    PositionResolutionPath<&'a IntegerValue, NonConstantValueParent<'a>>;

pub type BooleanValuePath<'a> =
    PositionResolutionPath<&'a BooleanValue, NonConstantValueParent<'a>>;

pub type ValueKeyNameWrapperPath<'a> =
    PositionResolutionPath<&'a ValueKeyNameWrapper, ValueKeyNameWrapperParent<'a>>;

pub type VariableNameWrapperPath<'a> =
    PositionResolutionPath<&'a VariableNameWrapper, VariableNameWrapperParent<'a>>;

pub(crate) fn parse_name_colon<L, R>(
    cursor: &mut ItemCursor<'_>,
    parse_lhs: impl FnOnce(&mut ItemCursor<'_>) -> Result<L, WithSpan<AstError>>,
    parse_rhs: impl FnOnce(&mut ItemCursor<'_>) -> Result<R, WithSpan<AstError>>,
) -> Result<(L, R), WithSpan<AstError>> {
    let lhs = parse_lhs(cursor)?;
    cursor
        .require_token(NonBracketTokenKind::Colon, IsographSemanticToken::Colon)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Colon)))?;
    let rhs = parse_rhs(cursor)?;
    (lhs, rhs).wrap_ok()
}

pub(crate) fn require_interned_identifier<N: From<intern::string_key::StringKey>>(
    cursor: &mut ItemCursor<'_>,
    name_token: IsographSemanticToken,
    missing_name: Expectation,
) -> Result<WithSpan<N>, WithSpan<AstError>> {
    let name = cursor
        .require_token(NonBracketTokenKind::Identifier, name_token)
        .map_err(|()| cursor.expected(missing_name))?;
    name.interned().wrap_ok()
}

fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    Argument(parse_non_constant_value(cursor)?).wrap_ok()
}

fn parse_object_entry(cursor: &mut ItemCursor<'_>) -> Result<ObjectEntry, WithSpan<AstError>> {
    let (name, value) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::ObjectKey,
                Expectation::ObjectEntry,
            )
        },
        parse_non_constant_value,
    )?;
    ObjectEntry {
        name: name.map(ValueKeyNameWrapper),
        value,
    }
    .wrap_ok()
}

pub(crate) fn consume_argument_list(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<ArgumentList>> {
    cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| ArgumentList {
            slots: children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                parse_argument,
            ),
            commas_without_item: children.item.commas_without_item.clone(),
        },
    )
}

fn parse_string_literal(
    cursor: &mut ItemCursor<'_>,
) -> Result<StringLiteralValueWrapper, WithSpan<AstError>> {
    let span = cursor
        .require_token(
            NonBracketTokenKind::StringLiteral,
            IsographSemanticToken::String,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::StringLiteral)))?;
    StringLiteralValueWrapper(span.exclude_ends(1).interned().item).wrap_ok()
}

fn parse_integer_value(cursor: &mut ItemCursor<'_>) -> Result<IntegerValue, WithSpan<AstError>> {
    let span = cursor
        .require_token(
            NonBracketTokenKind::IntegerLiteral,
            IsographSemanticToken::Integer,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::IntegerLiteral)))?;
    IntegerValue(span.interned().item).wrap_ok()
}

/// What an identifier in value position is.
#[derive(Copy, Clone)]
enum IdentifierValue {
    Boolean(Boolean),
    Variable,
}

fn identifier_value(text: &str) -> IdentifierValue {
    match text {
        "true" => IdentifierValue::Boolean(Boolean::True),
        "false" => IdentifierValue::Boolean(Boolean::False),
        _ => IdentifierValue::Variable,
    }
}

fn parse_identifier_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>> {
    let Some(location) = cursor.peek().map(|peek| peek.view().location) else {
        return cursor.expected(Expectation::Value).wrap_err();
    };
    let kind = identifier_value(&cursor.text()[location.as_usize_range()]);
    let token = match kind {
        IdentifierValue::Boolean(_) => IsographSemanticToken::Boolean,
        IdentifierValue::Variable => {
            IsographSemanticToken::Variable(DeclarationOrReference::Reference)
        }
    };
    let name = cursor
        .require_token(NonBracketTokenKind::Identifier, token)
        .map_err(|()| cursor.expected(Expectation::Value))?;
    match kind {
        IdentifierValue::Boolean(boolean) => NonConstantValue::Boolean(BooleanValue(boolean)),
        IdentifierValue::Variable => {
            NonConstantValue::Variable(VariableNameWrapper(name.interned().item))
        }
    }
    .wrap_ok()
}

fn parse_list_literal_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<ListLiteralValue, WithSpan<AstError>> {
    let value = parse_non_constant_value(cursor)?;
    ListLiteralValue { value }.wrap_ok()
}

fn parse_float_value(cursor: &mut ItemCursor<'_>) -> Result<FloatValue, WithSpan<AstError>> {
    let span = cursor
        .require_token(
            NonBracketTokenKind::FloatLiteral,
            IsographSemanticToken::Float,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::FloatLiteral)))?;
    FloatValue(span.interned().item).wrap_ok()
}

fn consume_list_items(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<ListItems>> {
    cursor.consume_group_if(
        BracketKind::Bracket,
        IsographSemanticToken::Bracket,
        |cursor, children| ListItems {
            slots: children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Bracket),
                parse_list_literal_value,
            ),
            commas_without_item: children.item.commas_without_item.clone(),
        },
    )
}

fn consume_wrapped_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<WrappedValue>>, WithSpan<AstError>> {
    let Some(group) = cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            first_chunk(cursor, children, Expectation::Value, |cursor| {
                parse_non_constant_value(cursor).map(PayloadValue)
            })
            .map(|(item, extra)| WrappedValue {
                item,
                extra,
                commas_without_item: children.item.commas_without_item.clone(),
            })
        },
    ) else {
        return None.wrap_ok();
    };
    let location = group.location;
    group
        .item
        .map(|wrapped| wrapped.with_span(location).wrap_some())
}

/// A value that starts with the name of its type: a constructed value, a
/// variant value or a list that writes its type.
fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>> {
    let entity = cursor.spanning(|cursor| {
        let name = require_interned_identifier(
            cursor,
            IsographSemanticToken::Type(DeclarationOrReference::Reference),
            Expectation::Value,
        )?
        .map(EntityNameWrapper);
        let arguments = consume_type_argument_list(cursor)?.map(|list| list.map(Postfix::boxed));
        ValueType { name, arguments }.wrap_ok()
    })?;
    if let Some(wrapped) = consume_wrapped_value(cursor)? {
        return NonConstantValue::Entity(
            EntityValue {
                entity,
                payload: wrapped.map(|wrapped| ConstructorPayload::Wrapped(wrapped.boxed())),
            }
            .boxed(),
        )
        .wrap_ok();
    }
    if let Some(record) = cursor.consume_group_if(
        BracketKind::Brace,
        IsographSemanticToken::Brace,
        |cursor, children| ObjectLiteral {
            slots: children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Brace),
                parse_object_entry,
            ),
            commas_without_item: children.item.commas_without_item.clone(),
        },
    ) {
        return NonConstantValue::Entity(
            EntityValue {
                entity,
                payload: record.map(ConstructorPayload::Record),
            }
            .boxed(),
        )
        .wrap_ok();
    }
    if let Some(items) = consume_list_items(cursor) {
        return NonConstantValue::List(ListLiteral {
            type_: entity.wrap_some(),
            items,
        })
        .wrap_ok();
    }
    if cursor
        .consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .is_some()
    {
        let variant = require_interned_identifier(
            cursor,
            IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            Expectation::Variant,
        )?
        .map(VariantNameWrapper);
        let payload = consume_wrapped_value(cursor)?;
        return NonConstantValue::Variant(
            VariantValue {
                entity,
                variant,
                payload,
            }
            .boxed(),
        )
        .wrap_ok();
    }
    cursor.expected(Expectation::Constructor).wrap_err()
}

fn parse_non_constant_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NonConstantValue>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        match cursor.peek().map(|peek| peek.view().item.reference()) {
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::StringLiteral,
            ))) => {
                return NonConstantValue::String(parse_string_literal(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::IntegerLiteral,
            ))) => {
                return NonConstantValue::Integer(parse_integer_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::FloatLiteral,
            ))) => {
                return NonConstantValue::Float(parse_float_value(cursor)?).wrap_ok();
            }
            Some(ChunkContentItem::NonBracket(NonBracketToken(
                NonBracketTokenKind::Identifier,
            ))) => {
                return match cursor.peek_kind_after_next() {
                    Some(
                        ChunkContentItem::Group(_)
                        | ChunkContentItem::NonBracket(NonBracketToken(
                            NonBracketTokenKind::Period,
                        )),
                    ) => parse_constructed_value(cursor),
                    _ => parse_identifier_value(cursor),
                };
            }
            _ => {}
        }
        if let Some(items) = consume_list_items(cursor) {
            return NonConstantValue::List(ListLiteral { type_: None, items }).wrap_ok();
        }
        cursor.expected(Expectation::Value).wrap_err()
    })
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::WithSpan;

    use super::*;
    use crate::{
        AstError, DeclarationOrReference, Found, IsographSemanticToken, NonBracketTokenKind,
        OpenBracket,
        assert_semantic_tokens::assert_semantic_tokens,
        chunk,
        chunk_stream::ChunkStream,
        match_brackets,
        parsed_items::{as_parsed, parsed_items, span_of},
        tokenize,
    };

    type ParsedValues = (
        Vec<WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>>,
        Vec<WithSpan<AstError>>,
    );

    /// The record payload of `value`, which the test wrote as `T { .. }`.
    fn as_record(value: &NonConstantValue) -> &ObjectLiteral {
        match value {
            NonConstantValue::Entity(entity) => match entity.payload.item.reference() {
                ConstructorPayload::Record(record) => record,
                payload => panic!("expected a record payload, got {payload:?}"),
            },
            value => panic!("expected a record value, got {value:?}"),
        }
    }

    type ParsedArgumentList = (Option<WithSpan<ArgumentList>>, Vec<WithSpan<AstError>>);

    fn parsed_values(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedValues {
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Parenthesis),
            parse_argument,
            expected_tokens,
        );
        assert_eq!(comma_errors, vec![], "for literal {text:?}");
        (items, errors)
    }

    fn parsed_argument_list(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedArgumentList {
        let (brackets, bracket_errors) = match_brackets(tokenize(text), text.len() as u32);
        assert!(bracket_errors.is_empty(), "for literal {text:?}");
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![], "for literal {text:?}");
        let mut errors = Vec::new();
        let mut tokens = Vec::new();
        let mut stream = ChunkStream::new(tree.item.0.as_slice(), text, &mut tokens, &mut errors);
        let list = consume_argument_list(stream.cursor());
        assert_semantic_tokens(text, &tokens, expected_tokens);
        (list, errors)
    }

    fn as_argument(
        slot: &Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &Argument {
        slot.as_ref()
            .expect("the fixture's argument parses")
            .item
            .item
            .reference()
    }

    fn as_entry(
        slot: &Result<Slot<ObjectEntry, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &ObjectEntry {
        slot.as_ref()
            .expect("the fixture's object entry parses")
            .item
            .item
            .reference()
    }

    fn as_list_value(
        slot: &Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &ListLiteralValue {
        slot.as_ref()
            .expect("the fixture's list value parses")
            .item
            .item
            .reference()
    }

    #[test]
    fn values_parse_in_order() {
        let text = "petId, true";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "petId",
                ),
                (IsographSemanticToken::Boolean, "true"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            items
                .iter()
                .map(|slot| as_argument(slot.item.reference()).0.location)
                .collect::<Vec<_>>(),
            vec![span_of(text, "petId"), span_of(text, "true")]
        );
    }

    #[test]
    fn a_name_and_a_colon_before_a_value_is_an_error_at_the_colon() {
        let text = "a: 1";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "a",
                ),
                (IsographSemanticToken::Content, ":"),
                (IsographSemanticToken::Integer, "1"),
            ],
        );
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, "a")
        );
        assert_eq!(
            errors
                .iter()
                .map(|error| (error.item.to_string(), error.location))
                .collect::<Vec<_>>(),
            (
                "Expected a comma, a line break, or ')', found colon (':').".to_owned(),
                span_of(text, ":")
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_comma_before_the_first_value_is_chunkings_error() {
        let text = ", 1";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Parenthesis),
            parse_argument,
            &[(IsographSemanticToken::Integer, "1")],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, "1")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn each_value_kind_parses() {
        let text = r#"x, "hi", 42, -7, true, false"#;
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "x",
                ),
                (IsographSemanticToken::String, "\"hi\""),
                (IsographSemanticToken::Integer, "42"),
                (IsographSemanticToken::Integer, "-7"),
                (IsographSemanticToken::Boolean, "true"),
                (IsographSemanticToken::Boolean, "false"),
            ],
        );
        assert_eq!(errors, vec![]);
        let values = items
            .iter()
            .map(|slot| as_argument(slot.item.reference()).0.item.reference())
            .collect::<Vec<&NonConstantValue>>();
        assert_eq!(
            values[0],
            NonConstantValue::Variable(VariableNameWrapper("x".intern().to())).reference()
        );
        assert!(matches!(values[1], NonConstantValue::String(_)));
        assert_eq!(
            values[2],
            NonConstantValue::Integer(IntegerValue("42".intern().to())).reference()
        );
        assert_eq!(
            values[3],
            NonConstantValue::Integer(IntegerValue("-7".intern().to())).reference()
        );
        assert!(matches!(
            values[4],
            NonConstantValue::Boolean(BooleanValue(Boolean::True))
        ));
        assert!(matches!(
            values[5],
            NonConstantValue::Boolean(BooleanValue(Boolean::False))
        ));
    }

    #[test]
    fn null_is_a_variable() {
        let (items, errors) = parsed_values(
            "null",
            &[(
                IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                "null",
            )],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Variable(VariableNameWrapper("null".intern().to()))
        );
    }

    #[test]
    fn record_values_use_braces() {
        let text = "T { id: 4, nested: U { on: true } }";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "T",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::ObjectKey, "id"),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Integer, "4"),
                (IsographSemanticToken::ObjectKey, "nested"),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "U",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::ObjectKey, "on"),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Boolean, "true"),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let value = as_argument(items[0].item.reference()).0.reference();
        assert_eq!(
            value.location,
            span_of(text, "T { id: 4, nested: U { on: true } }")
        );
        let object = as_record(value.item.reference());
        assert_eq!(object.slots.len(), 2);
        assert_eq!(
            as_entry(object.slots[1].item.reference()).name.location,
            span_of(text, "nested")
        );
    }

    #[test]
    fn empty_and_whitespace_levels_hold_zero_values() {
        for text in ["", "   ", "\n"] {
            let (items, errors) = parsed_values(text, &[]);
            assert_eq!(items.len(), 0, "for literal {text:?}");
            assert_eq!(errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn a_trailing_comma_after_a_value_is_not_a_parse_error() {
        let text = "1,";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Integer, "1")]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, "1")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn an_integer_keeps_its_text_whatever_its_size() {
        let text = "99999999999999999999, -99999999999999999999";
        let (items, errors) = parsed_values(
            text,
            &[
                (IsographSemanticToken::Integer, "99999999999999999999"),
                (IsographSemanticToken::Integer, "-99999999999999999999"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("99999999999999999999".intern().to()))
        );
        assert_eq!(
            as_argument(items[1].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("-99999999999999999999".intern().to()))
        );
    }

    #[test]
    fn leftover_after_a_value_keeps_the_item() {
        let text = "x junk";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "x",
                ),
                (IsographSemanticToken::Content, "junk"),
            ],
        );
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, "x")
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_some());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Separator(BracketKind::Parenthesis),
                    Found::Token(NonBracketTokenKind::Identifier),
                )
                && error.location == span_of(text, "junk")
        }));
    }

    #[test]
    fn a_doubled_comma_between_values_is_chunkings_error() {
        let text = "1,, 2";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Parenthesis),
            parse_argument,
            &[
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Integer, "2"),
            ],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, "1")
        );
        assert_eq!(
            as_argument(items[1].item.reference()).0.location,
            span_of(text, "2")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn consume_argument_list_reads_a_paren_group() {
        let text = "(petId)";
        let (list, errors) = parsed_argument_list(
            text,
            &[
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "petId",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
            ],
        );
        let list = list.expect("the fixture opens with a paren group");
        assert_eq!(errors, vec![]);
        assert_eq!(list.location, span_of(text, "(petId)"));
        assert_eq!(list.item.slots.len(), 1);
        assert_eq!(
            as_argument(list.item.slots[0].item.reference()).0.location,
            span_of(text, "petId")
        );
    }

    #[test]
    fn an_empty_paren_group_is_zero_values() {
        let text = "()";
        let (list, errors) = parsed_argument_list(
            text,
            &[
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
            ],
        );
        let list = list.expect("the fixture opens with a paren group");
        assert_eq!(list.item.slots.len(), 0);
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn a_list_interior_holds_three_values() {
        let text = "1, x, true";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Bracket),
            parse_list_literal_value,
            &[
                (IsographSemanticToken::Integer, "1"),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "x",
                ),
                (IsographSemanticToken::Boolean, "true"),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 3);
        assert_eq!(
            as_list_value(items[0].item.reference()).value.item,
            NonConstantValue::Integer(IntegerValue("1".intern().to()))
        );
        assert!(matches!(
            as_list_value(items[1].item.reference()).value.item,
            NonConstantValue::Variable(_)
        ));
        assert!(matches!(
            as_list_value(items[2].item.reference()).value.item,
            NonConstantValue::Boolean(BooleanValue(Boolean::True))
        ));
    }

    #[test]
    fn a_list_value_parses_nested_lists_and_records() {
        let text = "[[1], T { a: 2 }]";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Value,
            |cursor| parse_non_constant_value(cursor).map(|wrapped| wrapped.item),
            &[
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Bracket, "]"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "T",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::ObjectKey, "a"),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Integer, "2"),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Bracket, "]"),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 1);
        let list = match as_parsed(items[0].item.reference()).item.item.reference() {
            NonConstantValue::List(list) => list,
            value => panic!("expected a list, got {value:?}"),
        };
        assert_eq!(list.items.item.slots.len(), 2);
        assert!(matches!(
            as_list_value(list.items.item.slots[0].item.reference())
                .value
                .item,
            NonConstantValue::List(_)
        ));
        assert!(matches!(
            as_list_value(list.items.item.slots[1].item.reference())
                .value
                .item,
            NonConstantValue::Entity(_)
        ));
    }

    #[test]
    fn empty_and_whitespace_list_interiors_are_empty() {
        for text in ["[]", "[ ]", "[\n]"] {
            let (items, errors, comma_errors) = parsed_items(
                text,
                Expectation::Value,
                |cursor| parse_non_constant_value(cursor).map(|wrapped| wrapped.item),
                &[
                    (IsographSemanticToken::Bracket, "["),
                    (IsographSemanticToken::Bracket, "]"),
                ],
            );
            assert_eq!(comma_errors, vec![], "for literal {text:?}");
            assert_eq!(errors, vec![], "for literal {text:?}");
            match as_parsed(items[0].item.reference()).item.item.reference() {
                NonConstantValue::List(list) => {
                    assert_eq!(list.items.item.slots.len(), 0, "for literal {text:?}");
                }
                value => panic!("expected an empty list, got {value:?}"),
            }
        }
    }

    #[test]
    fn a_trailing_comma_in_a_list_is_not_a_parse_error() {
        let text = "1,";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Bracket),
            parse_list_literal_value,
            &[(IsographSemanticToken::Integer, "1")],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn leftover_after_a_list_value_keeps_the_item() {
        let text = "1 junk";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Bracket),
            parse_list_literal_value,
            &[
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Content, "junk"),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_list_value(items[0].item.reference()).value.item,
            NonConstantValue::Integer(IntegerValue("1".intern().to()))
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_some());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Separator(BracketKind::Bracket),
                    Found::Token(NonBracketTokenKind::Identifier),
                )
                && error.location == span_of(text, "junk")
        }));
    }

    #[test]
    fn a_doubled_comma_in_a_list_is_chunkings_error() {
        let text = "1,, 2";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Bracket),
            parse_list_literal_value,
            &[
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Integer, "2"),
            ],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(items.len(), 2);
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn a_list_parses_as_an_argument_value() {
        let text = "[1, 2]";
        let (items, errors) = parsed_values(
            text,
            &[
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Integer, "2"),
                (IsographSemanticToken::Bracket, "]"),
            ],
        );
        assert_eq!(errors, vec![]);
        match as_argument(items[0].item.reference()).0.item.reference() {
            NonConstantValue::List(list) => {
                assert_eq!(list.items.item.slots.len(), 2);
            }
            value => panic!("expected a list argument, got {value:?}"),
        }
    }

    #[test]
    fn zero_parses_as_an_integer() {
        let text = "0";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Integer, "0")]);
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("0".intern().to()))
        );
    }

    #[test]
    fn i64_min_parses() {
        let text = "-9223372036854775808";
        let (items, errors) = parsed_values(
            text,
            &[(IsographSemanticToken::Integer, "-9223372036854775808")],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("-9223372036854775808".intern().to()))
        );
    }

    #[test]
    fn a_leading_zero_integer_is_not_a_value() {
        let text = "01";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Error, "01")]);
        assert!(items[0].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Value,
                    Found::Token(NonBracketTokenKind::ErrorNumberLiteralLeadingZero),
                )
                && error.location == span_of(text, "01")
        }));
    }

    #[test]
    fn a_float_keeps_its_text() {
        for text in ["1.5", "-1e10", "2.5E+4"] {
            let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Float, text)]);
            assert_eq!(errors, vec![], "for literal {text:?}");
            assert_eq!(
                as_argument(items[0].item.reference()).0.item,
                NonConstantValue::Float(FloatValue(text.intern().to())),
                "for literal {text:?}"
            );
        }
    }

    #[test]
    fn an_empty_record_is_a_value() {
        let text = "T {}";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "T",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_record(as_argument(items[0].item.reference()).0.item.reference())
                .slots
                .len(),
            0
        );
    }

    #[test]
    fn a_quoted_string_value_drops_the_quotes() {
        let text = r#""hi""#;
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::String, "\"hi\"")]);
        assert_eq!(errors, vec![]);
        match as_argument(items[0].item.reference()).0.item.reference() {
            NonConstantValue::String(value) => {
                assert_eq!(*value, StringLiteralValueWrapper("hi".intern().to()));
            }
            value => panic!("expected a string, got {value:?}"),
        }
        assert_eq!(
            as_argument(items[0].item.reference()).0.location,
            span_of(text, r#""hi""#),
        );
    }

    #[test]
    fn a_quoted_string_does_not_process_escapes() {
        let text = r#""hi\n""#;
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::String, "\"hi\\n\"")]);
        assert_eq!(errors, vec![]);
        match as_argument(items[0].item.reference()).0.item.reference() {
            NonConstantValue::String(value) => {
                assert_eq!(*value, StringLiteralValueWrapper(r#"hi\n"#.intern().to()));
            }
            value => panic!("expected a string, got {value:?}"),
        }
    }

    #[test]
    fn a_quoted_string_keeps_inner_quote_characters() {
        let text = r#""\"hi\"""#;
        let (items, errors) =
            parsed_values(text, &[(IsographSemanticToken::String, "\"\\\"hi\\\"\"")]);
        assert_eq!(errors, vec![]);
        match as_argument(items[0].item.reference()).0.item.reference() {
            NonConstantValue::String(value) => {
                assert_eq!(*value, StringLiteralValueWrapper(r#"\"hi\""#.intern().to()),);
            }
            value => panic!("expected a string, got {value:?}"),
        }
    }

    #[test]
    fn a_block_string_is_not_a_value() {
        let text = "\"\"\"hi\"\"\"";
        let (items, errors) =
            parsed_values(text, &[(IsographSemanticToken::String, "\"\"\"hi\"\"\"")]);
        assert!(items[0].item.is_err());
        assert_eq!(
            errors,
            AstError::expected(
                Expectation::Value,
                Found::Token(NonBracketTokenKind::BlockStringLiteral),
            )
            .with_span(span_of(text, "\"\"\"hi\"\"\""))
            .wrap_vec()
        );
    }

    #[test]
    fn i64_max_parses() {
        let text = "9223372036854775807";
        let (items, errors) = parsed_values(
            text,
            &[(IsographSemanticToken::Integer, "9223372036854775807")],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("9223372036854775807".intern().to()))
        );
    }

    #[test]
    fn negative_zero_keeps_its_sign() {
        let text = "-0";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Integer, "-0")]);
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Integer(IntegerValue("-0".intern().to()))
        );
    }

    #[test]
    fn an_empty_string_is_a_value() {
        let text = "\"\"";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::String, "\"\"")]);
        assert_eq!(errors, vec![]);
        assert!(matches!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::String(_)
        ));
    }

    #[test]
    fn a_dollar_in_a_value_is_an_error_at_the_dollar() {
        let text = "$x";
        let (items, errors) = parsed_values(
            text,
            &[
                (IsographSemanticToken::Error, "$"),
                (IsographSemanticToken::Content, "x"),
            ],
        );
        assert!(items[0].item.is_err());
        assert_eq!(
            errors
                .iter()
                .map(|error| (error.item.to_string(), error.location))
                .collect::<Vec<_>>(),
            (
                "Expected a value, like foo, 42, \"bar\", true, Size.Compact, Cursor(\"a\") or Array[1], found error."
                    .to_owned(),
                span_of(text, "$")
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_paren_group_is_not_a_value() {
        let text = "(x)";
        let (items, errors) = parsed_values(
            text,
            &[
                (IsographSemanticToken::Bracket, "("),
                (IsographSemanticToken::Content, "x"),
                (IsographSemanticToken::Bracket, ")"),
            ],
        );
        assert!(items[0].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Value,
                    Found::Group(OpenBracket(BracketKind::Parenthesis)),
                )
                && error.location == span_of(text, "(x)")
        }));
    }

    #[test]
    fn a_malformed_number_is_not_a_value() {
        for (text, found, pattern, token) in [
            (
                ".5",
                Found::Token(NonBracketTokenKind::ErrorFloatLiteralMissingZero),
                ".5",
                IsographSemanticToken::Error,
            ),
            (
                "1.",
                Found::Token(NonBracketTokenKind::ErrorNumberLiteralTrailingInvalid),
                "1.",
                IsographSemanticToken::Error,
            ),
        ] {
            let (items, errors) = parsed_values(text, &[(token, pattern)]);
            assert!(items[0].item.is_err(), "for literal {text:?}");
            assert!(
                errors.iter().any(|error| {
                    error.item == AstError::expected(Expectation::Value, found)
                        && error.location == span_of(text, pattern)
                }),
                "for literal {text:?}, errors were {errors:?}",
            );
        }
    }

    #[test]
    fn an_object_entry_that_does_not_start_with_a_name_fails_that_entry() {
        let text = "T { 1: 2 }";
        let (items, errors) = parsed_values(
            text,
            &[
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "T",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::Integer, "1"),
                (IsographSemanticToken::Content, ":"),
                (IsographSemanticToken::Integer, "2"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors.len(), 1);
        assert!(
            as_record(as_argument(items[0].item.reference()).0.item.reference()).slots[0]
                .item
                .is_err()
        );
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::ObjectEntry,
                    Found::Token(NonBracketTokenKind::IntegerLiteral),
                )
                && error.location == span_of(text, "1")
        }));
    }
}
