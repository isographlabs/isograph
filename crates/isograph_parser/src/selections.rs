use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::chunk_stream::ItemCursor;
use crate::types::consume_type_argument_list;
use crate::{
    ArgumentList, AstError, BracketKind, ChunkContentItem, DeclarationOrReference, Expectation,
    IsographFieldDirectiveList, IsographResolutionNode, IsographSemanticToken, NonBracketToken,
    NonBracketTokenKind, Slot, TypeArgumentList, UnparsedChunkItems, consume_argument_list,
    consume_directives,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSetParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionSet(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<SelectionChain, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionChain {
    #[resolve_field]
    #[parent_variant(Alias)]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    pub segments: NonEmpty<WithSpan<Selection>>,
    pub trailing_dot: Option<Span>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

impl SelectionChain {
    pub fn response_name(&self) -> &WithSpan<SelectionNameWrapper> {
        self.reader_alias
            .as_ref()
            .unwrap_or_else(|| self.segments.last().item.name.reference())
    }

    pub fn before(&self, offset: u32) -> impl Iterator<Item = &WithSpan<Selection>> {
        self.segments
            .iter()
            .take_while(move |segment| segment.location.end <= offset)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionChainPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Selection {
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<SelectionNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(Selection)]
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

#[derive(Debug)]
pub enum SelectionNameWrapperParent<'a> {
    Alias(SelectionChainPath<'a>),
    Selection(SelectionPath<'a>),
}

impl<'a> SelectionNameWrapperParent<'a> {
    pub fn chain(&self) -> &SelectionChainPath<'a> {
        match self {
            Self::Alias(chain) => chain,
            Self::Selection(selection) => selection.parent.reference(),
        }
    }

    pub fn selection(&self) -> &'a Selection {
        match self {
            Self::Alias(chain) => chain.inner.segments.last().item.reference(),
            Self::Selection(selection) => selection.inner,
        }
    }
}

impl SelectionSet {
    pub fn selections(&self) -> impl Iterator<Item = &SelectionChain> {
        crate::items_that_parsed(self.0.reference()).map(|item| item.item.reference())
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionNameWrapper(pub common_lang_types::SelectionName);

#[derive(Debug)]
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(Box<SelectionChainPath<'a>>),
}

pub type SelectionSetPath<'a> = PositionResolutionPath<&'a SelectionSet, SelectionSetParent<'a>>;

pub type SelectionSlotPath<'a> =
    PositionResolutionPath<&'a Slot<SelectionChain, UnparsedChunkItems>, SelectionSetPath<'a>>;

pub type SelectionChainPath<'a> = PositionResolutionPath<&'a SelectionChain, SelectionSlotPath<'a>>;

pub type SelectionPath<'a> = PositionResolutionPath<&'a Selection, SelectionChainPath<'a>>;

pub type SelectionNameWrapperPath<'a> =
    PositionResolutionPath<&'a SelectionNameWrapper, SelectionNameWrapperParent<'a>>;

pub(crate) fn consume_selection_set(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<SelectionSet>> {
    cursor.consume_group_if(
        BracketKind::Brace,
        IsographSemanticToken::Brace,
        |cursor, children| {
            SelectionSet(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Brace),
                parse_selection,
            ))
        },
    )
}

fn parse_selection(cursor: &mut ItemCursor<'_>) -> Result<SelectionChain, WithSpan<AstError>> {
    let reader_alias = if matches!(
        cursor.peek_kind_after_next(),
        Some(ChunkContentItem::NonBracket(NonBracketToken(
            NonBracketTokenKind::Colon
        )))
    ) {
        let alias = cursor
            .require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
            )
            .map_err(|()| cursor.expected(Expectation::Selection))?;
        cursor
            .require_token(NonBracketTokenKind::Colon, IsographSemanticToken::Colon)
            .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Colon)))?;
        alias.interned().map(SelectionNameWrapper).wrap_some()
    } else {
        None
    };
    let expected = if reader_alias.is_some() {
        Expectation::Token(NonBracketTokenKind::Identifier)
    } else {
        Expectation::Selection
    };
    let mut segments = NonEmpty::new(parse_segment(cursor, expected)?);
    let trailing_dot = loop {
        let Some(dot) =
            cursor.consume_token_if(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        else {
            break None;
        };
        let Ok(segment) =
            parse_segment(cursor, Expectation::Token(NonBracketTokenKind::Identifier))
                .map_err(|error| cursor.report_error(error))
        else {
            break dot.location.wrap_some();
        };
        segments.push(
            segment
                .item
                .with_span(Span::new(dot.location.start, segment.location.end)),
        );
    };
    SelectionChain {
        reader_alias,
        segments,
        trailing_dot,
        selection_set: consume_selection_set(cursor),
    }
    .wrap_ok()
}

fn parse_segment(
    cursor: &mut ItemCursor<'_>,
    expected: Expectation,
) -> Result<WithSpan<Selection>, WithSpan<AstError>> {
    cursor.spanning(|cursor| {
        let name = cursor
            .require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
            )
            .map_err(|()| cursor.expected(expected))?;
        Selection {
            name: name.interned().map(SelectionNameWrapper),
            type_arguments: consume_type_argument_list(cursor),
            arguments: consume_argument_list(cursor),
            directive_set: consume_directives(cursor),
        }
        .wrap_ok()
    })
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpan};

    use super::*;
    use crate::{
        AstError, DeclarationOrReference, Found, IsographSemanticToken, NonBracketTokenKind,
        OpenBracket,
        parsed_items::{as_parsed, parsed_items, span_of},
    };

    type ParsedSelections = (
        Vec<WithSpan<Result<Slot<SelectionChain, UnparsedChunkItems>, UnparsedChunkItems>>>,
        Vec<WithSpan<AstError>>,
    );

    fn parsed_selections(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedSelections {
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            expected_tokens,
        );
        assert_eq!(comma_errors, vec![], "for literal {text:?}");
        (items, errors)
    }

    fn as_chain(
        slot: &Result<Slot<SelectionChain, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &SelectionChain {
        slot.as_ref()
            .expect("the fixture's selection parses")
            .item
            .item
            .reference()
    }

    fn as_selection(
        slot: &Result<Slot<SelectionChain, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &Selection {
        as_chain(slot).segments.head.item.reference()
    }

    #[test]
    fn selections_without_a_nested_set() {
        let text = "bar, baz";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "baz",
                ),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[0].item.reference()).name.item,
            SelectionNameWrapper("bar".intern().to())
        );
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert_eq!(
            as_selection(items[1].item.reference()).name.location,
            span_of(text, "baz")
        );
        assert_eq!(items[0].location, span_of(text, "bar"));
    }

    #[test]
    fn a_single_selection_parses_without_a_trailing_separator() {
        let text = "bar";
        let (items, errors) = parsed_selections(
            text,
            &[(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "bar",
            )],
        );
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn empty_and_whitespace_levels_hold_zero_selections() {
        for text in ["", "   ", "\n"] {
            let (items, errors) = parsed_selections(text, &[]);
            assert_eq!(items.len(), 0, "for literal {text:?}");
            assert_eq!(errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn a_comma_before_the_first_selection_is_chunkings_error() {
        let text = ", bar";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "bar",
            )],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(items.len(), 1);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert_eq!(errors, vec![]);

        let lone = ",";
        let (items, errors, comma_errors) = parsed_items(
            lone,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(items.len(), 0);
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn an_alias_splits_from_the_name_at_the_colon() {
        let text = "b: bar";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "b",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
            ],
        );
        let scalar = as_chain(items[0].item.reference());
        let alias = scalar
            .reader_alias
            .as_ref()
            .expect("the fixture selects with an alias");
        let alias_anchor = span_of(text, "b:");
        assert_eq!(alias.item, SelectionNameWrapper("b".intern().to()));
        assert_eq!(
            alias.location,
            Span::new(alias_anchor.start, alias_anchor.start + 1)
        );
        assert_eq!(
            scalar.segments.head.item.name.location,
            span_of(text, "bar")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn selections_nest() {
        let text = "pet { name, age }";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pet",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "name",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "age",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let object = as_chain(items[0].item.reference());
        assert_eq!(
            object.segments.head.item.name.location,
            span_of(text, "pet")
        );
        let inner = &object
            .selection_set
            .as_ref()
            .expect("the fixture selects a nested set")
            .item;
        let inner = inner.0.reference();
        assert_eq!(inner.len(), 2);
        assert_eq!(
            as_selection(inner[0].item.reference()).name.location,
            span_of(text, "name")
        );
        assert_eq!(
            as_selection(inner[1].item.reference()).name.location,
            span_of(text, "age")
        );
        assert!(as_chain(inner[0].item.reference()).selection_set.is_none());
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn arguments_parse_on_selections() {
        let text = "pet(petId) { name(true) }";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pet",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "petId",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "name",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Boolean, "true"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let object = as_chain(items[0].item.reference());
        let outer = object
            .segments
            .head
            .item
            .arguments
            .as_ref()
            .expect("the fixture selects with arguments");
        assert_eq!(outer.location, span_of(text, "(petId)"));
        let inner = object
            .selection_set
            .as_ref()
            .expect("the fixture selects a nested set")
            .item
            .selections()
            .next()
            .expect("the fixture has a nested field")
            .segments
            .head
            .item
            .arguments
            .as_ref()
            .expect("the nested selection selects with arguments");
        assert_eq!(inner.location, span_of(text, "(true)"));
    }

    #[test]
    fn an_orphaned_group_after_a_line_break_is_a_failed_selection() {
        let text = "bar\n{ baz }";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "baz"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert!(items[1].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Selection,
                    Found::Group(OpenBracket(BracketKind::Brace)),
                )
                && error.location == span_of(text, "{ baz }")
        }));
    }

    #[test]
    fn a_doubled_comma_between_selections_is_chunkings_error() {
        let text = "a,, b";
        let (items, errors, comma_errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "a",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "b",
                ),
            ],
        );
        assert_eq!(comma_errors.len(), 1);
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "a")
        );
        assert_eq!(
            as_selection(items[1].item.reference()).name.location,
            span_of(text, "b")
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn leftover_after_a_selection_keeps_the_item() {
        let text = "bar baz\nqux";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Content, "baz"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "qux",
                ),
            ],
        );
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert!(as_parsed(items[0].item.reference()).extra.is_some());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Separator(BracketKind::Brace),
                    Found::Token(NonBracketTokenKind::Identifier),
                )
                && error.location == span_of(text, "baz")
        }));
        assert_eq!(
            as_selection(items[1].item.reference()).name.location,
            span_of(text, "qux")
        );
    }

    #[test]
    fn a_period_where_a_selection_should_start_is_a_selection_error() {
        let text = "...UserAvatar";
        let (items, errors) = parsed_selections(
            text,
            &[
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "UserAvatar"),
            ],
        );
        assert!(items[0].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == AstError::expected(
                    Expectation::Selection,
                    Found::Token(NonBracketTokenKind::Period),
                )
                && error.location == Span::from_usize(0, 1)
        }));
    }

    #[test]
    fn errors_collect_in_source_order_across_nesting() {
        let text = "a b\npet { c d }\ne f";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "a",
                ),
                (IsographSemanticToken::Content, "b"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pet",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "c",
                ),
                (IsographSemanticToken::Content, "d"),
                (IsographSemanticToken::Brace, "}"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "e",
                ),
                (IsographSemanticToken::Content, "f"),
            ],
        );
        assert_eq!(errors.len(), 3);
        assert_eq!(errors[0].location, span_of(text, "b"));
        assert_eq!(errors[1].location, span_of(text, "d"));
        assert_eq!(errors[2].location, span_of(text, "f"));
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "a")
        );
    }
}
