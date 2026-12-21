use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::chunk_stream::ItemCursor;
use crate::types::parse_entity_name;
use crate::{
    AstError, BracketKind, ChunkContentItem, DeclarationOrReference, Expectation,
    IsographFieldDirectivePath, IsographResolutionNode, IsographSemanticToken, NonBracketToken,
    NonBracketTokenKind, RecordKeyDeclarationPath, SelectionPath, Slot, UnparsedChunkItems,
    VariableDeclarationPath,
};
use crate::{EntityNameWrapper, VariantNameWrapper};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ArgumentList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<Argument, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Debug)]
pub enum ArgumentListParent<'a> {
    Selection(SelectionPath<'a>),
    IsographFieldDirective(IsographFieldDirectivePath<'a>),
}

#[derive(Debug)]
pub enum ValueKeyNameWrapperParent<'a> {
    ObjectEntry(ObjectEntryPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityValuePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ObjectLiteral(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<ObjectEntry, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ListLiteral(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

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
    Number(NumberValue),
    Boolean(BooleanValue),
    List(ListLiteral),
    Entity(Box<EntityValue>),
    Variant(Box<VariantValue>),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ValueTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct ValueType {
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub name: WithSpan<EntityNameWrapper>,
}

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
    Wrapped(#[parent_variant(Entity)] WrappedValue),
    Record(ObjectLiteral),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedValue(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<PayloadValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = PayloadValueSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct PayloadValue(
    #[resolve_field]
    #[parent_variant(Payload)]
    pub WithSpan<NonConstantValue>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field(ok)]
    #[parent_variant(Value)]
    pub variant: Result<WithSpan<VariantNameWrapper>, ()>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}

#[derive(Debug)]
pub enum ValueTypeParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum WrappedValueParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

pub type ValueTypePath<'a> = PositionResolutionPath<&'a ValueType, ValueTypeParent<'a>>;
pub type EntityValuePath<'a> = PositionResolutionPath<&'a EntityValue, NonConstantValueParent<'a>>;
pub type VariantValuePath<'a> =
    PositionResolutionPath<&'a VariantValue, NonConstantValueParent<'a>>;
pub type WrappedValuePath<'a> = PositionResolutionPath<&'a WrappedValue, WrappedValueParent<'a>>;
pub type PayloadValueSlotPath<'a> =
    PositionResolutionPath<&'a Slot<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>>;
pub type PayloadValuePath<'a> = PositionResolutionPath<&'a PayloadValue, PayloadValueSlotPath<'a>>;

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
/// The original text, including the sign, fraction and exponent.
pub struct NumberValue(pub common_lang_types::NumberLiteralText);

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

pub type ListLiteralValueSlotPath<'a> =
    PositionResolutionPath<&'a Slot<ListLiteralValue, UnparsedChunkItems>, ListLiteralPath<'a>>;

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

pub type NumberValuePath<'a> = PositionResolutionPath<&'a NumberValue, NonConstantValueParent<'a>>;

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
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Reference),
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
        |cursor, children| {
            ArgumentList(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                parse_argument,
            ))
        },
    )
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

fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>> {
    let entity =
        cursor.spanning(|cursor| parse_entity_name(cursor).map(|name| ValueType { name }))?;
    if cursor
        .consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .is_some()
    {
        let variant = require_interned_identifier(
            cursor,
            IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            Expectation::Variant,
        )
        .map(|name| name.map(VariantNameWrapper))
        .map_err(|error| cursor.report_error(error));
        return NonConstantValue::Variant(
            VariantValue {
                entity,
                variant,
                payload: consume_wrapped_value(cursor),
            }
            .boxed(),
        )
        .wrap_ok();
    }
    let payload = consume_wrapped_value(cursor)
        .map(|wrapped| wrapped.map(ConstructorPayload::Wrapped))
        .or_else(|| {
            cursor.consume_group_if(
                BracketKind::Brace,
                IsographSemanticToken::Brace,
                |cursor, children| {
                    ConstructorPayload::Record(ObjectLiteral(children.item.parse_each_chunk(
                        cursor,
                        Expectation::Separator(BracketKind::Brace),
                        parse_object_entry,
                    )))
                },
            )
        })
        .ok_or_else(|| cursor.expected(Expectation::Constructor))?;
    NonConstantValue::Entity(EntityValue { entity, payload }.boxed()).wrap_ok()
}

fn consume_wrapped_value(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedValue>> {
    cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            WrappedValue(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                |cursor| parse_non_constant_value(cursor).map(PayloadValue),
            ))
        },
    )
}

fn parse_non_constant_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<NonConstantValue>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        if let Some(span) = cursor.consume_token_if(
            NonBracketTokenKind::StringLiteral,
            IsographSemanticToken::String,
        ) {
            return NonConstantValue::String(StringLiteralValueWrapper(
                span.exclude_ends(1).interned().item,
            ))
            .wrap_ok();
        }
        if let Some(span) = cursor.consume_token_if(
            NonBracketTokenKind::NumberLiteral,
            IsographSemanticToken::Number,
        ) {
            return NonConstantValue::Number(NumberValue(span.interned().item)).wrap_ok();
        }
        if let Some(ChunkContentItem::NonBracket(NonBracketToken(
            NonBracketTokenKind::Identifier,
        ))) = cursor.peek().map(|peek| peek.view().item.reference())
        {
            return match cursor.peek_kind_after_next() {
                Some(ChunkContentItem::Group(group))
                    if matches!(
                        group.opening.item.0,
                        BracketKind::Parenthesis | BracketKind::Brace
                    ) =>
                {
                    parse_constructed_value(cursor)
                }
                Some(ChunkContentItem::NonBracket(NonBracketToken(
                    NonBracketTokenKind::Period,
                ))) => parse_constructed_value(cursor),
                _ => parse_identifier_value(cursor),
            };
        }
        if let Some(list) = cursor.consume_group_if(
            BracketKind::Bracket,
            IsographSemanticToken::Bracket,
            |cursor, children| {
                ListLiteral(children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Bracket),
                    parse_list_literal_value,
                ))
            },
        ) {
            return NonConstantValue::List(list.item).wrap_ok();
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
                (IsographSemanticToken::Number, "1"),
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
            &[(IsographSemanticToken::Number, "1")],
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
                (IsographSemanticToken::Number, "42"),
                (IsographSemanticToken::Number, "-7"),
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
            NonConstantValue::Number(NumberValue("42".intern().to())).reference()
        );
        assert_eq!(
            values[3],
            NonConstantValue::Number(NumberValue("-7".intern().to())).reference()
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
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Number, "1")]);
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
                (IsographSemanticToken::Number, "99999999999999999999"),
                (IsographSemanticToken::Number, "-99999999999999999999"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("99999999999999999999".intern().to()))
        );
        assert_eq!(
            as_argument(items[1].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("-99999999999999999999".intern().to()))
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
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Number, "2"),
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
        assert_eq!(list.item.0.len(), 1);
        assert_eq!(
            as_argument(list.item.0[0].item.reference()).0.location,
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
        assert_eq!(list.item.0.len(), 0);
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
                (IsographSemanticToken::Number, "1"),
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
            NonConstantValue::Number(NumberValue("1".intern().to()))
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
    fn a_list_value_parses_nested_lists() {
        let text = "[[1], 2]";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Value,
            |cursor| parse_non_constant_value(cursor).map(|wrapped| wrapped.item),
            &[
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Bracket, "]"),
                (IsographSemanticToken::Number, "2"),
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
        assert_eq!(list.0.len(), 2);
        assert!(matches!(
            as_list_value(list.0[0].item.reference()).value.item,
            NonConstantValue::List(_)
        ));
        assert!(matches!(
            as_list_value(list.0[1].item.reference()).value.item,
            NonConstantValue::Number(_)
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
                    assert_eq!(list.0.len(), 0, "for literal {text:?}");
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
            &[(IsographSemanticToken::Number, "1")],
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
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Content, "junk"),
            ],
        );
        assert_eq!(comma_errors, vec![]);
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_list_value(items[0].item.reference()).value.item,
            NonConstantValue::Number(NumberValue("1".intern().to()))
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
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Number, "2"),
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
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Number, "2"),
                (IsographSemanticToken::Bracket, "]"),
            ],
        );
        assert_eq!(errors, vec![]);
        match as_argument(items[0].item.reference()).0.item.reference() {
            NonConstantValue::List(list) => {
                assert_eq!(list.0.len(), 2);
            }
            value => panic!("expected a list argument, got {value:?}"),
        }
    }

    #[test]
    fn zero_parses_as_a_number() {
        let text = "0";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Number, "0")]);
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("0".intern().to()))
        );
    }

    #[test]
    fn i64_min_parses() {
        let text = "-9223372036854775808";
        let (items, errors) = parsed_values(
            text,
            &[(IsographSemanticToken::Number, "-9223372036854775808")],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("-9223372036854775808".intern().to()))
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
    fn a_number_keeps_its_fraction_and_exponent() {
        for text in ["1.5", "1e2", "-1.50E+2", "-0.0", "1e309"] {
            let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Number, text)]);
            assert!(errors.is_empty());
            assert_eq!(
                as_argument(items[0].item.reference()).0.item,
                NonConstantValue::Number(NumberValue(text.intern().to()))
            );
        }
    }

    #[test]
    fn an_empty_object_is_not_a_value() {
        let text = "{}";
        let (items, errors) = parsed_values(
            text,
            &[
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert!(items[0].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Value,
                    Found::Group(OpenBracket(BracketKind::Brace)),
                )
                && error.location == span_of(text, text)
        }));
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
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::String, text)]);
        assert!(items[0].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Value,
                    Found::Token(NonBracketTokenKind::BlockStringLiteral),
                )
                && error.location == span_of(text, text)
        }));
    }

    #[test]
    fn i64_max_parses() {
        let text = "9223372036854775807";
        let (items, errors) = parsed_values(
            text,
            &[(IsographSemanticToken::Number, "9223372036854775807")],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("9223372036854775807".intern().to()))
        );
    }

    #[test]
    fn negative_zero_keeps_its_sign() {
        let text = "-0";
        let (items, errors) = parsed_values(text, &[(IsographSemanticToken::Number, "-0")]);
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_argument(items[0].item.reference()).0.item,
            NonConstantValue::Number(NumberValue("-0".intern().to()))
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
                "Expected a value, found error.".to_owned(),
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
}
