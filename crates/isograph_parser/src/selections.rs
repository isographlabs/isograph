use std::ops::Deref;

use common_lang_types::{Diagnostic, LayerName, LiteralSpan, SelectionName};
use intern::Lookup;
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::{PathLink, PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::chunk_stream::{GroupKind, ItemCursor};
use crate::layout::{Group, Layout};
use crate::parse_iso_literal::parse_fn;
use crate::types::consume_type_argument_list;
use crate::{
    ArgumentList, BracketKind, ChunkContentItem, CloseBracket, DeclarationKeyword,
    DeclarationOrReference, EntityNameWrapper, Expectation, IsographFieldDirectiveList,
    IsographResolutionNode, IsographSemanticToken, LoadableDeclaration, LoadableDeclarationParent,
    LoadableDeclarationPath, LoadableKeyword, NonBracketToken, NonBracketTokenKind, RecordedToken,
    Slot, TypeArgumentList, UnparsedChunkItems, VariantNameWrapper, VariantNameWrapperParent,
    consume_argument_list, consume_directives, items_that_parsed, require_interned_identifier,
};

const MATCH: &str = "match";

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSetParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionSet(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub Option<WithSpan<CloseBracket>>,
);

impl SelectionSet {
    pub(crate) fn nested_items(&self) -> impl Iterator<Item = &SelectionItem> {
        items_that_parsed(self.0.reference())
            .flat_map(|selection| selection.item.item.item.with_nested_items())
    }

    pub fn fields_on_record(&self) -> Box<dyn Iterator<Item = &Selection> + '_> {
        items_that_parsed(self.0.reference())
            .flat_map(|selection| selection.item.item.item.fields_on_record())
            .boxed()
    }

    pub fn response_names(&self) -> impl Iterator<Item = SelectionName> {
        items_that_parsed(self.0.reference())
            .filter_map(|selection| selection.item.response_name())
            .map(|name| name.item.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct AliasedSelection {
    #[resolve_field]
    #[parent_variant(AliasedSelection)]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    #[parent_variant(AliasedSelection, recursive)]
    pub item: WithSpan<SelectionItem>,
}

impl AliasedSelection {
    pub fn response_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        self.reader_alias.or_else(|| self.item.item.default_name())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    /// Its selections read the record that the item reads.
    SelectionSet(#[parent_variant(Item)] SelectionSet),
    Unwrapped(UnwrappedSelection),
    Loadable(#[parent_variant(Selection)] LoadableDeclaration),
}

impl SelectionItem {
    fn fields_on_record(&self) -> Box<dyn Iterator<Item = &Selection> + '_> {
        match self {
            Self::SelectionSet(set) => set.fields_on_record(),
            Self::Unwrapped(unwrapped) => unwrapped
                .selection
                .iter()
                .flat_map(|selection| selection.item.fields_on_record())
                .boxed(),
            Self::Field(field) => std::iter::once(field).boxed(),
            // The payload of a variant is another record. A `fn` runs later,
            // when somebody calls the function.
            Self::Variant(_) | Self::Loadable(_) => std::iter::empty().boxed(),
        }
    }

    fn with_nested_items(&self) -> Box<dyn Iterator<Item = &Self> + '_> {
        let nested: Box<dyn Iterator<Item = &Self>> = match self {
            Self::Field(field) => field
                .selection_set
                .iter()
                .flatten()
                .flat_map(|body| body.item.nested_items())
                .boxed(),
            Self::Variant(variant) => variant
                .selection_set
                .iter()
                .flat_map(|set| set.item.nested_items())
                .boxed(),
            Self::SelectionSet(set) => set.nested_items().boxed(),
            Self::Unwrapped(unwrapped) => unwrapped
                .selection
                .iter()
                .flat_map(|selection| selection.item.with_nested_items())
                .boxed(),
            Self::Loadable(loadable) => loadable.nested_items().boxed(),
        };
        std::iter::once(self).chain(nested).boxed()
    }

    pub fn default_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        match self {
            Self::Field(field) => field.name.wrap_some(),
            Self::Loadable(loadable) => loadable.selection.as_ref().ok()?.item.default_name(),
            Self::Unwrapped(unwrapped) => unwrapped.selection.as_ref().ok()?.item.default_name(),
            Self::Variant(variant) => variant
                .name
                .map(|name| SelectionNameWrapper(name.0.unchecked_conversion()))
                .wrap_some(),
            Self::SelectionSet(_) => None,
        }
    }

    pub fn directive_set(&self) -> Option<&WithSpan<IsographFieldDirectiveList>> {
        match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Loadable(loadable) => loadable.selection.as_ref().ok()?.item.directive_set(),
            Self::Unwrapped(unwrapped) => unwrapped.selection.as_ref().ok()?.item.directive_set(),
            Self::Variant(variant) => variant.directive_set.as_ref(),
            Self::SelectionSet(_) => None,
        }
    }

    pub(crate) fn outer_group(&self) -> Group {
        let selection = match self {
            Self::Field(Selection {
                selection_set: Some(Ok(_)),
                ..
            })
            | Self::Variant(VariantSelection {
                selection_set: Ok(_),
                ..
            })
            | Self::SelectionSet(_) => return Group::Block,
            Self::Field(_) | Self::Variant(_) => return Group::Compact,
            Self::Unwrapped(unwrapped) => unwrapped.selection.as_ref(),
            Self::Loadable(loadable) => loadable.selection.as_ref(),
        };
        selection.map_or(Group::Compact, |selection| selection.item.outer_group())
    }
}

/// The name of the field or of the variant that the alias is for. It can be
/// inside unwraps and nested `fn`s. `None` for a selection set.
pub fn aliased_name<'a>(
    selection: &'a AliasedSelectionPath<'a>,
) -> Option<IsographResolutionNode<'a>> {
    let parent = SelectionItemParent::AliasedSelection(PathLink::Borrowed(selection));
    name_of_item(selection.inner.item.item.reference(), parent)
}

fn name_of_item<'a>(
    item: &'a SelectionItem,
    parent: SelectionItemParent<'a>,
) -> Option<IsographResolutionNode<'a>> {
    match item {
        SelectionItem::Field(field) => {
            let parent = SelectionNameWrapperParent::Selection(field.path(parent));
            IsographResolutionNode::SelectionNameWrapper(field.name.item.path(parent)).wrap_some()
        }
        SelectionItem::Variant(variant) => {
            let parent = VariantNameWrapperParent::Selection(variant.path(parent));
            IsographResolutionNode::VariantNameWrapper(variant.name.item.path(parent)).wrap_some()
        }
        SelectionItem::Loadable(loadable) => {
            let selection = loadable.selection.as_ref().ok()?.item.reference();
            let path = LoadableDeclarationPath {
                inner: loadable,
                parent: LoadableDeclarationParent::Selection(parent),
            };
            name_of_item(selection, SelectionItemParent::Loadable(path.to()))
        }
        SelectionItem::Unwrapped(unwrapped) => {
            let selection = unwrapped.selection.as_ref().ok()?.item.reference();
            let path = unwrapped.path(parent);
            name_of_item(selection, SelectionItemParent::Unwrapped(path.to()))
        }
        SelectionItem::SelectionSet(_) => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Selection {
    /// In written order, so the last one is nearest to the field.
    #[resolve_field]
    pub entries: Vec<WithSpan<LayerEntry>>,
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
    #[resolve_field(ok)]
    #[parent_variant(Field, recursive)]
    pub selection_set: Option<Result<WithSpan<SelectionBody>, ()>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionBodyParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum SelectionBody {
    Fields(#[parent_variant(Selection)] SelectionSet),
    Match(MatchArms),
}

impl SelectionBody {
    fn nested_items(&self) -> Box<dyn Iterator<Item = &SelectionItem> + '_> {
        match self {
            Self::Fields(set) => set.nested_items().boxed(),
            Self::Match(arms) => items_that_parsed(arms.0.reference())
                .flat_map(|arm| arm.item.body.iter())
                .flat_map(|body| body.item.nested_items())
                .boxed(),
        }
    }
}

impl LoadableDeclaration {
    pub(crate) fn nested_items(&self) -> impl Iterator<Item = &SelectionItem> {
        self.selection
            .iter()
            .flat_map(|selection| selection.item.with_nested_items())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionBodyParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchArms(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<MatchArm, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub Option<WithSpan<CloseBracket>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = MatchArmSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchArm {
    #[resolve_field]
    pub pattern: WithSpan<ArmPattern>,
    #[resolve_field(ok)]
    #[parent_variant(MatchArm, recursive)]
    pub body: Result<WithSpan<SelectionBody>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = MatchArmPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum ArmPattern {
    Variant(#[parent_variant(MatchArm)] VariantNameWrapper),
    Wildcard(Wildcard),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = MatchArmPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Wildcard;

#[derive(Debug)]
pub enum SelectionBodyParent<'a> {
    Field(PathLink<'a, SelectionPath<'a>>),
    MatchArm(PathLink<'a, MatchArmPath<'a>>),
}

pub type MatchArmsPath<'a> = PositionResolutionPath<&'a MatchArms, SelectionBodyParent<'a>>;
pub type MatchArmSlotPath<'a> =
    PositionResolutionPath<&'a Slot<MatchArm, UnparsedChunkItems>, MatchArmsPath<'a>>;
pub type MatchArmPath<'a> = PositionResolutionPath<&'a MatchArm, MatchArmSlotPath<'a>>;
pub type WildcardPath<'a> = PositionResolutionPath<&'a Wildcard, MatchArmPath<'a>>;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantSelection {
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariantSelection)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field(ok)]
    #[parent_variant(VariantSelection, recursive)]
    pub selection_set: Result<WithSpan<SelectionSet>, ()>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionNameWrapper(pub SelectionName);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct UnwrappedSelection {
    #[resolve_field]
    #[parent_variant(UnwrappedSelection)]
    pub unwraps: NonEmpty<WithSpan<Unwrap>>,
    #[resolve_field(ok)]
    #[parent_variant(Unwrapped, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnwrapParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Unwrap {
    #[resolve_field]
    #[parent_variant(Unwrap)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub form: WithSpan<UnwrapForm>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnwrapPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum UnwrapForm {
    /// `Async*`
    Starred(Starred),
    /// `Async(*await)`
    Names(IntroducedNames),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnwrapPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Starred;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = UnwrapPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct IntroducedNames(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<LayerNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// Its span contains the `*`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LayerNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LayerNameWrapper(pub LayerName);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum LayerEntry {
    /// `*await`
    Name(#[parent_variant(Selection)] LayerNameWrapper),
    /// `*_`
    Stays(Stays),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Stays;

#[derive(Debug)]
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(SelectionBodyParent<'a>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
    Item(SelectionItemParent<'a>),
}

#[derive(Debug)]
pub enum UnwrapParent<'a> {
    UnwrappedSelection(UnwrappedSelectionPath<'a>),
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
}

#[derive(Debug, derive_more::From)]
pub enum LayerNameWrapperParent<'a> {
    #[from]
    IntroducedNameSlot(IntroducedNameSlotPath<'a>),
    Selection(SelectionPath<'a>),
}

#[derive(Debug)]
pub enum SelectionNameWrapperParent<'a> {
    Selection(SelectionPath<'a>),
    AliasedSelection(AliasedSelectionPath<'a>),
}

pub type SelectionSetPath<'a> = PositionResolutionPath<&'a SelectionSet, SelectionSetParent<'a>>;

pub type SelectionSlotPath<'a> =
    PositionResolutionPath<&'a Slot<AliasedSelection, UnparsedChunkItems>, SelectionSetPath<'a>>;

pub type AliasedSelectionPath<'a> =
    PositionResolutionPath<&'a AliasedSelection, SelectionSlotPath<'a>>;

#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    Loadable(PathLink<'a, LoadableDeclarationPath<'a>>),
    Unwrapped(PathLink<'a, UnwrappedSelectionPath<'a>>),
}

impl<'a> SelectionItemParent<'a> {
    /// `Err` holds the `fn` of a literal, which is in no selection set.
    pub fn enclosing_item(&self) -> Result<&AliasedSelectionPath<'a>, &'a LoadableDeclaration> {
        match self {
            Self::AliasedSelection(selection) => selection.deref().wrap_ok(),
            Self::Loadable(loadable) => match loadable.parent.reference() {
                LoadableDeclarationParent::Selection(parent) => parent.enclosing_item(),
                LoadableDeclarationParent::Literal(_) => loadable.inner.wrap_err(),
            },
            Self::Unwrapped(unwrapped) => unwrapped.parent.enclosing_item(),
        }
    }
}

pub type SelectionPath<'a> = PositionResolutionPath<&'a Selection, SelectionItemParent<'a>>;

pub type VariantSelectionPath<'a> =
    PositionResolutionPath<&'a VariantSelection, SelectionItemParent<'a>>;

pub type SelectionNameWrapperPath<'a> =
    PositionResolutionPath<&'a SelectionNameWrapper, SelectionNameWrapperParent<'a>>;

pub type UnwrappedSelectionPath<'a> =
    PositionResolutionPath<&'a UnwrappedSelection, SelectionItemParent<'a>>;
pub type UnwrapPath<'a> = PositionResolutionPath<&'a Unwrap, UnwrapParent<'a>>;
pub type StarredPath<'a> = PositionResolutionPath<&'a Starred, UnwrapPath<'a>>;
pub type IntroducedNamesPath<'a> = PositionResolutionPath<&'a IntroducedNames, UnwrapPath<'a>>;
pub type IntroducedNameSlotPath<'a> =
    PositionResolutionPath<&'a Slot<LayerNameWrapper, UnparsedChunkItems>, IntroducedNamesPath<'a>>;
pub type LayerNameWrapperPath<'a> =
    PositionResolutionPath<&'a LayerNameWrapper, LayerNameWrapperParent<'a>>;
pub type StaysPath<'a> = PositionResolutionPath<&'a Stays, SelectionPath<'a>>;

pub(crate) fn consume_selection_set(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<SelectionSet>> {
    let closing = closing_of_next_group(cursor);
    cursor.consume_group_if(GroupKind::Brace, |cursor, children| {
        SelectionSet(
            children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Brace),
                parse_selection,
            ),
            closing,
        )
    })
}

fn closing_of_next_group(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<CloseBracket>> {
    match cursor.peek()?.view().item.reference() {
        ChunkContentItem::Group(group) => group.closing,
        _ => None,
    }
}

fn consume_match_arms(cursor: &mut ItemCursor<'_>) -> Result<WithSpan<SelectionBody>, ()> {
    let closing = closing_of_next_group(cursor);
    cursor
        .require_group(GroupKind::Brace, |cursor, children| {
            SelectionBody::Match(MatchArms(
                children.item.parse_each_chunk(
                    cursor,
                    Expectation::Separator(BracketKind::Brace),
                    parse_match_arm,
                ),
                closing,
            ))
        })
        .map_err(|()| cursor.expected(Expectation::MatchArms))
        .map_err(|error| cursor.report_error(error))
}

fn parse_match_arm(cursor: &mut ItemCursor<'_>) -> Result<MatchArm, Diagnostic<LiteralSpan>> {
    let pattern = cursor.spanning(|cursor| {
        if cursor
            .consume_keyword("_", IsographSemanticToken::Keyword)
            .is_some()
        {
            return ArmPattern::Wildcard(Wildcard).wrap_ok();
        }
        cursor
            .require_token(
                NonBracketTokenKind::Identifier,
                IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            )
            .map(|token| ArmPattern::Variant(VariantNameWrapper(token.interned().item)))
            .map_err(|()| cursor.expected(Expectation::Variant))
    })?;
    let arrow = require_arrow(cursor);
    let body = if cursor
        .consume_keyword(MATCH, IsographSemanticToken::Keyword)
        .is_some()
    {
        consume_match_arms(cursor)
    } else {
        consume_selection_set(cursor)
            .map(|set| set.map(SelectionBody::Fields))
            .ok_or_else(|| {
                cursor.expected(Expectation::OneOf(&[
                    Expectation::Keyword(MATCH),
                    Expectation::SelectionSet,
                ]))
            })
            .map_err(|error| {
                if arrow.is_ok() {
                    cursor.report_error(error);
                }
            })
    };
    MatchArm { pattern, body }.wrap_ok()
}

pub(crate) fn require_arrow(cursor: &mut ItemCursor<'_>) -> Result<(), ()> {
    cursor
        .require_token(NonBracketTokenKind::Arrow, IsographSemanticToken::Arrow)
        .map(|_| ())
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Arrow)))
        .map_err(|error| cursor.report_error(error))
}

fn parse_selection(
    cursor: &mut ItemCursor<'_>,
) -> Result<AliasedSelection, Diagnostic<LiteralSpan>> {
    let reader_alias = match cursor.peek_kind_after_next() {
        Some(ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Colon))) => {
            let alias = require_interned_identifier(
                cursor,
                IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                Expectation::Selection,
            )?;
            cursor
                .require_token(NonBracketTokenKind::Colon, IsographSemanticToken::Colon)
                .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Colon)))?;
            alias.map(SelectionNameWrapper).wrap_some()
        }
        _ => None,
    };
    AliasedSelection {
        reader_alias,
        item: cursor.spanning(parse_selection_item)?,
    }
    .wrap_ok()
}

pub(crate) fn parse_selection_item(
    cursor: &mut ItemCursor<'_>,
) -> Result<SelectionItem, Diagnostic<LiteralSpan>> {
    if let Some(unwraps) = NonEmpty::from_vec(consume_unwraps(cursor)) {
        let selection = cursor
            .spanning(|cursor| parse_selection_item(cursor).map(Box::new))
            .map_err(|error| cursor.report_error(error));
        return SelectionItem::Unwrapped(UnwrappedSelection { unwraps, selection }).wrap_ok();
    }
    if let Some(selection_set) = consume_selection_set(cursor) {
        return SelectionItem::SelectionSet(selection_set.item).wrap_ok();
    }
    if let Some(keyword) = consume_fn_keyword(cursor) {
        return SelectionItem::Loadable(parse_fn(cursor, keyword)).wrap_ok();
    }
    if consume_keyword_before(cursor, "when", NonBracketTokenKind::Identifier).is_some() {
        let name = require_interned_identifier(
            cursor,
            IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
            Expectation::Variant,
        )?
        .map(VariantNameWrapper);
        let directive_set = consume_directives(cursor);
        let selection_set = consume_selection_set(cursor)
            .ok_or_else(|| cursor.expected(Expectation::SelectionSet))
            .map_err(|error| cursor.report_error(error));
        return SelectionItem::Variant(VariantSelection {
            name,
            directive_set,
            selection_set,
        })
        .wrap_ok();
    }
    parse_field(cursor).map(SelectionItem::Field)
}

pub(crate) fn consume_unwraps(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<Unwrap>> {
    std::iter::from_fn(|| consume_unwrap(cursor)).collect()
}

fn consume_unwrap(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<Unwrap>> {
    match cursor.peek_kind_after_next()? {
        ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Star))
            if cursor.peek_keyword(MATCH).is_none() => {}
        item @ ChunkContentItem::Group(group) if is_group(item, BracketKind::Parenthesis) => {
            token_of_kind(group.children.item.first_item()?, NonBracketTokenKind::Star)?;
        }
        _ => return None,
    }
    let name = cursor
        .consume_token_if(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::Type(DeclarationOrReference::Reference),
        )?
        .interned()
        .map(EntityNameWrapper);
    let form = match consume_star_of_unwrap(cursor) {
        Some(star) => UnwrapForm::Starred(Starred).with_span(star),
        None => cursor.consume_list_if(
            GroupKind::Parenthesis,
            |cursor| parse_layer_name(cursor, DeclarationOrReference::Declaration),
            |names| UnwrapForm::Names(IntroducedNames(names)),
        )?,
    };
    let span = Span::join(name.location, form.location);
    Unwrap { name, form }.with_span(span).wrap_some()
}

fn consume_star_of_unwrap(cursor: &mut ItemCursor<'_>) -> Option<Span> {
    let peek = cursor.peek()?;
    token_of_kind(peek.view().item.reference(), NonBracketTokenKind::Star)?;
    let location = peek.advance().location;
    cursor.tokens().push(RecordedToken::with_layout(
        IsographSemanticToken::Star,
        location,
        Layout::SpaceAfter,
    ));
    location.wrap_some()
}

fn parse_layer_name(
    cursor: &mut ItemCursor<'_>,
    role: DeclarationOrReference,
) -> Result<LayerNameWrapper, Diagnostic<LiteralSpan>> {
    cursor
        .require_token(NonBracketTokenKind::Star, IsographSemanticToken::Star)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Star)))?;
    require_interned_identifier(
        cursor,
        IsographSemanticToken::LayerName(role),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )
    .map(|name| LayerNameWrapper(name.item))
}

fn consume_layer_entries(
    cursor: &mut ItemCursor<'_>,
) -> Result<Vec<WithSpan<LayerEntry>>, Diagnostic<LiteralSpan>> {
    let mut entries = Vec::new();
    while cursor.peek().is_some_and(|peek| {
        token_of_kind(peek.view().item.reference(), NonBracketTokenKind::Star).is_some()
    }) {
        let name = cursor
            .spanning(|cursor| parse_layer_name(cursor, DeclarationOrReference::Reference))?;
        entries.push(name.map(|name| match name.0.lookup() {
            "_" => LayerEntry::Stays(Stays),
            _ => LayerEntry::Name(name),
        }));
    }
    entries.wrap_ok()
}

/// Consumes nothing when no `=>` follows, because `fn` is then the name of a
/// field.
fn consume_fn_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>> {
    let mut following = cursor.peek_kinds_after_next().peekable();
    following.next_if(|item| is_group(item, BracketKind::Angle));
    following.next_if(|item| is_group(item, BracketKind::Parenthesis));
    token_of_kind(following.next()?, NonBracketTokenKind::Arrow)?;
    cursor
        .consume_keyword(
            DeclarationKeyword::Fn.into_str(),
            IsographSemanticToken::Keyword,
        )
        .map(|location| LoadableKeyword.with_span(location))
}

pub(crate) fn is_group(item: &ChunkContentItem, kind: BracketKind) -> bool {
    matches!(item, ChunkContentItem::Group(group) if group.opening.item.0 == kind)
}

pub(crate) fn token_of_kind(item: &ChunkContentItem, kind: NonBracketTokenKind) -> Option<()> {
    matches!(item, ChunkContentItem::NonBracket(token) if token.0 == kind).to_option()
}

/// `word` is the name of a field when no `following` comes after it.
fn consume_keyword_before(
    cursor: &mut ItemCursor<'_>,
    word: &'static str,
    following: NonBracketTokenKind,
) -> Option<Span> {
    token_of_kind(cursor.peek_kind_after_next()?, following)?;
    cursor.consume_keyword(word, IsographSemanticToken::Keyword)
}

fn parse_field(cursor: &mut ItemCursor<'_>) -> Result<Selection, Diagnostic<LiteralSpan>> {
    let match_keyword = consume_keyword_before(cursor, MATCH, NonBracketTokenKind::Identifier)
        .or_else(|| consume_keyword_before(cursor, MATCH, NonBracketTokenKind::Star));
    let entries = consume_layer_entries(cursor)?;
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
        Expectation::Selection,
    )?
    .map(SelectionNameWrapper);
    Selection {
        entries,
        name,
        type_arguments: consume_type_argument_list(cursor),
        arguments: consume_argument_list(cursor),
        directive_set: consume_directives(cursor),
        selection_set: match match_keyword {
            Some(_) => consume_match_arms(cursor).wrap_some(),
            None => {
                consume_selection_set(cursor).map(|set| set.map(SelectionBody::Fields).wrap_ok())
            }
        },
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpan, WithSpanPostfix};

    use super::*;
    use crate::{
        DeclarationOrReference, Found, IsoLiteralItem, IsographSemanticToken, NonBracketTokenKind,
        OpenBracket, parse_iso_literal,
        parsed_items::{as_parsed, as_selection, error_texts, expected, parsed_items, span_of},
    };

    type ParsedSelections = (
        Vec<WithSpan<Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>>>,
        Vec<WithSpan<String>>,
    );

    fn parsed_selections(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedSelections {
        let (items, errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            expected_tokens,
        );
        (items, errors)
    }

    #[test]
    fn match_is_a_keyword_only_before_a_field_in_the_same_selection() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Arrow, Brace, EnumMember, FieldName, Keyword};
        let (_, errors) = parsed_selections(
            "match\nmatch item { Ready => {}, _ => {} }",
            &[
                (FieldName(Reference), "match"),
                (Keyword, "match"),
                (FieldName(Reference), "item"),
                (Brace, "{"),
                (EnumMember(Reference), "Ready"),
                (Arrow, "=>"),
                (Brace, "{"),
                (Brace, "}"),
                (Keyword, "_"),
                (Arrow, "=>"),
                (Brace, "{"),
                (Brace, "}"),
                (Brace, "}"),
            ],
        );
        assert!(errors.is_empty());
    }

    #[test]
    fn a_selection_has_its_unwraps_and_a_field_has_its_entries() {
        use DeclarationOrReference::{Declaration, Reference};
        use IsographSemanticToken::{FieldName, LayerName, Parenthesis, Star, Type};
        let (items, errors) = parsed_selections(
            "Async(*await) Cell* *await *_ name",
            &[
                (Type(Reference), "Async"),
                (Parenthesis, "("),
                (Star, "*"),
                (LayerName(Declaration), "await"),
                (Parenthesis, ")"),
                (Type(Reference), "Cell"),
                (Star, "*"),
                (Star, "*"),
                (LayerName(Reference), "await"),
                (Star, "*"),
                (LayerName(Reference), "_"),
                (FieldName(Reference), "name"),
            ],
        );
        assert_eq!(errors, vec![]);
        let await_ = LayerNameWrapper("await".intern().to());
        let selection = as_parsed(items[0].item.reference()).item.item.reference();
        let SelectionItem::Unwrapped(unwrapped) = selection.item.item.reference() else {
            panic!("expected an unwrapped selection, got {selection:?}");
        };
        let named = unwrapped.unwraps.first().item.reference();
        assert_eq!(named.name.item, EntityNameWrapper("Async".intern().to()));
        let UnwrapForm::Names(names) = named.form.item.reference() else {
            panic!("expected an introduced name, got {named:?}");
        };
        assert_eq!(as_parsed(names.0[0].item.reference()).item.item, await_);
        let starred = unwrapped.unwraps.last().item.reference();
        assert_eq!(starred.name.item, EntityNameWrapper("Cell".intern().to()));
        assert_eq!(starred.form.item, UnwrapForm::Starred(Starred));
        let inner = unwrapped.selection.as_ref();
        let SelectionItem::Field(field) = inner.expect("a field follows").item.as_ref() else {
            panic!("expected a field, got {selection:?}");
        };
        let entries = field.entries.iter().map(|entry| entry.item.clone());
        assert_eq!(
            entries.collect::<Vec<_>>(),
            [LayerEntry::Name(await_), LayerEntry::Stays(Stays)]
        );
    }

    #[test]
    fn unwraps_stand_before_a_selection_of_any_kind() {
        for text in [
            "{ Cell* name }",
            "{ other: Cell* Async(*await) name<T>(id) @foo { a } }",
            "{ Cell* match name { _ => {} } }",
            "{ Cell* when Some { name } }",
            "{ Cell* fn() => Async* name }",
            "{ other: Cell* { name } }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Unwrapped(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
    }

    #[test]
    fn a_field_with_the_name_of_a_type_is_not_an_unwrap() {
        for text in [
            "{ Async }",
            "{ Async\n Cell* name }",
            "{ Async(1) }",
            "{ Async() }",
            "{ Async { name } }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Field(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
    }

    #[test]
    fn unwraps_without_a_selection_are_an_error() {
        assert_eq!(
            error_messages("field Foo.bar => { Cell* Async(*await) }"),
            ["Expected a selection, found nothing more."]
        );
    }

    #[test]
    fn match_is_a_keyword_before_an_entry() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Arrow, Brace, FieldName, Keyword, LayerName, Star};
        let (items, errors) = parsed_selections(
            "match *await chart { _ => {} }",
            &[
                (Keyword, "match"),
                (Star, "*"),
                (LayerName(Reference), "await"),
                (FieldName(Reference), "chart"),
                (Brace, "{"),
                (Keyword, "_"),
                (Arrow, "=>"),
                (Brace, "{"),
                (Brace, "}"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(as_selection(items[0].item.reference()).entries.len(), 1);
    }

    fn first_item_and_error_count(set: &str) -> (SelectionItem, usize) {
        let parsed = parse_iso_literal(format!("field A.b => {set}").as_str());
        let IsoLiteralItem::Selectable(field) =
            parsed.item.expect("the fixture parses").item.item.item
        else {
            panic!("the fixture is a field");
        };
        let slot = field
            .selection_set
            .expect("the fixture has a selection set")
            .item
            .0
            .swap_remove(0);
        let item = slot.item.expect("the fixture's selection parses").item;
        (item.item.item.item, parsed.errors.len())
    }

    #[test]
    fn fn_is_a_keyword_only_before_an_arrow() {
        for text in [
            "{ fn() => foo }",
            "{ fn(id: FooId) => foo(id) }",
            "{ fn<T>(id: T) => foo<T>(id) }",
            "{ fn() => { foo } }",
            "{ fn() => match foo { fn => {} } }",
            "{ fn() => fn }",
            "{ fn: fn() => fn(id: FooId) => foo(id) }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Loadable(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
        for text in [
            "{ fn }",
            "{ fn() }",
            "{ fn(id) }",
            "{ fn<User>(id) }",
            "{ fn { foo } }",
            "{ fn, foo }",
            "{ fn: foo }",
            "{ match fn(id) { fn => {} } }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Field(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
    }

    #[test]
    fn without_an_arrow_fn_has_the_errors_of_any_other_field() {
        for rest in ["(id: FooId)", "(id: FooId) foo(id)", "() foo", " foo", "("] {
            let errors =
                |name| parse_iso_literal(&format!("field A.b => {{ {name}{rest} }}")).errors;
            assert_ne!(errors("fn"), vec![], "{rest}");
            assert_eq!(errors("fn"), errors("ab"), "{rest}");
        }
    }

    fn error_messages(text: &str) -> Vec<String> {
        error_texts(parse_iso_literal(text).errors.reference())
            .into_iter()
            .map(|error| error.item)
            .collect()
    }

    #[test]
    fn a_function_reports_its_first_missing_part_and_keeps_its_selection() {
        const PARAMETERS: &str =
            "Expected the parameters of the function, like '()' or '(id: Number)', found";
        const ARROW: &str = "Expected arrow ('=>'), found";
        const SELECTION: &str = "Expected a selection, found";
        for (text, message, has_selection) in [
            ("fn", PARAMETERS, false),
            ("fn foo", PARAMETERS, true),
            ("fn => foo", PARAMETERS, true),
            ("fn\nfoo", PARAMETERS, false),
            ("fn 42", PARAMETERS, false),
            ("fn()", ARROW, false),
            ("fn() foo", ARROW, true),
            ("fn(id: FooId)", ARROW, false),
            ("fn(id: FooId) foo(id)", ARROW, true),
            ("fn() =>", SELECTION, false),
            ("fn() =>\nfoo", SELECTION, false),
        ] {
            let messages = error_messages(text);
            assert!(
                matches!(messages.as_slice(), [found] if found.starts_with(message)),
                "{text}: {messages:?}"
            );
            let parsed = parse_iso_literal(text);
            let function = parsed.loadable().expect("the fixture is a function");
            assert_eq!(function.selection.is_ok(), has_selection, "{text}");
        }
        let messages = error_messages("field A.b => { fn => foo }");
        assert!(
            matches!(messages.as_slice(), [found] if found.starts_with(PARAMETERS)),
            "{messages:?}"
        );
    }

    #[test]
    fn each_start_of_a_function_parses_without_a_panic() {
        for text in [
            "fn<T>(id: Option<T>) => fn() => foo<T>(id) { a }",
            "field A.b => { x: fn<T>(id: Option<T>) => fn() => foo<T>(id) { a } }",
        ] {
            (0..text.len()).for_each(|end| {
                parse_iso_literal(&text[..end]);
            });
        }
    }

    #[test]
    fn both_places_of_a_function_have_the_same_node() {
        for text in [
            "fn() => foo",
            "fn<T>(id: Option<T>, size: Number) => foo<Bar>({ id: id }, size) @baz",
            "fn(id: FooId, 3) => { foo(id) }",
            "fn => foo",
        ] {
            let in_field = first_item_and_error_count(format!("{{ {text} }}").as_str());
            let indent = "field A.b => { ".len();
            let parsed = parse_iso_literal(format!("{:indent$}{text}", "").as_str());
            let function = parsed
                .loadable()
                .expect("the fixture is a function")
                .clone();
            assert_eq!(
                in_field,
                (SelectionItem::Loadable(function), parsed.errors.len())
            );
        }
    }

    #[test]
    fn a_function_has_a_token_for_each_part() {
        use DeclarationOrReference::{Declaration, Reference};
        use IsographSemanticToken::{
            Arrow, Colon, FieldName, Keyword, Parenthesis, Type, Variable,
        };
        let (_, errors) = parsed_selections(
            "fn(id: T) => foo",
            &[
                (Keyword, "fn"),
                (Parenthesis, "("),
                (Variable(Declaration), "id"),
                (Colon, ":"),
                (Type(Reference), "T"),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (FieldName(Reference), "foo"),
            ],
        );
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn both_places_of_a_loadable_have_the_same_node() {
        for text in [
            "fn() => foo",
            "fn() => { foo }",
            "fn(id: Option<FooId>, size: Number) => foo<Bar>({ id: id }, size) @baz",
            "fn(id: FooId, 3) => foo(id)",
        ] {
            let in_field = first_item_and_error_count(format!("{{ {text} }}").as_str());
            let indent = "field A.b => { ".len();
            let parsed = parse_iso_literal(format!("{:indent$}{text}", "").as_str());
            let declaration = parsed
                .loadable()
                .expect("the fixture is a loadable")
                .clone();
            assert_eq!(
                in_field,
                (SelectionItem::Loadable(declaration), parsed.errors.len())
            );
        }
    }

    #[test]
    fn a_missing_match_body_keeps_the_field() {
        let (items, errors) = parsed_selections(
            "match item",
            &[
                (IsographSemanticToken::Keyword, "match"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "item",
                ),
            ],
        );
        assert_eq!(
            errors[0].item,
            expected(Expectation::MatchArms, Found::EndOfChunk)
        );
        let selection = as_selection(items[0].item.reference());
        assert_eq!(
            selection.name.item,
            SelectionNameWrapper("item".intern().to())
        );
        assert!(matches!(selection.selection_set, Some(Err(()))));
    }

    #[test]
    fn a_missing_arrow_keeps_the_payload_selection() {
        let text = "field Root.page => { match result { Ok { name } } }";
        let parsed = crate::parse_iso_literal(text);
        assert_eq!(
            error_messages(text),
            expected(
                Expectation::Token(NonBracketTokenKind::Arrow),
                Found::Group(OpenBracket(BracketKind::Brace)),
            )
            .wrap_vec()
        );
        assert!(matches!(
            crate::resolve_offset(parsed.reference(), span_of(text, "name")),
            Some(IsographResolutionNode::SelectionNameWrapper(_)),
        ));
    }

    #[test]
    fn a_missing_arm_body_can_be_a_match_or_a_selection_set() {
        assert_eq!(
            error_messages("field Root.page => { match result { Ok => } }"),
            [
                "Expected the keyword `match` or a selection set, like '{ name }' or '{}', found nothing more."
            ]
        );
    }

    #[test]
    fn an_arm_without_an_arrow_and_without_a_body_has_one_error() {
        assert_eq!(
            error_messages("field Root.page => { match result { Ok foo } }"),
            ["Expected arrow ('=>'), found identifier (e.g. 'x' or 'Foo')."]
        );
    }

    #[test]
    fn when_is_a_keyword_only_before_a_variant_in_the_same_selection() {
        let (_, errors) = parsed_selections(
            "when\nwhen Some {}",
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "when",
                ),
                (IsographSemanticToken::Keyword, "when"),
                (
                    IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
                    "Some",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert!(errors.is_empty());
    }

    #[test]
    fn a_missing_variant_selection_set_leaves_the_next_field_intact() {
        let (items, errors) = parsed_selections(
            "when Some, label",
            &[
                (IsographSemanticToken::Keyword, "when"),
                (
                    IsographSemanticToken::EnumMember(DeclarationOrReference::Reference),
                    "Some",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "label",
                ),
            ],
        );
        assert_eq!(errors.len(), 1);
        assert_eq!(
            errors[0].item,
            expected(Expectation::SelectionSet, Found::EndOfChunk)
        );
        assert_eq!(
            as_selection(items[1].item.reference()).name.item,
            SelectionNameWrapper("label".intern().to())
        );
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
    fn a_comma_before_the_first_selection_is_an_error() {
        let text = ", bar";
        let (items, errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[
                (IsographSemanticToken::Content, ","),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
            ],
        );
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[1].item.reference()).name.location,
            span_of(text, "bar")
        );
        assert_eq!(
            errors,
            expected(
                Expectation::Selection,
                Found::Token(NonBracketTokenKind::Comma)
            )
            .with_span(span_of(text, ","))
            .wrap_vec()
        );

        let lone = ",";
        let (items, errors) = parsed_items(
            lone,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[(IsographSemanticToken::Content, ",")],
        );
        assert_eq!(items.len(), 1);
        assert_eq!(
            errors,
            expected(
                Expectation::Selection,
                Found::Token(NonBracketTokenKind::Comma)
            )
            .with_span(Span::new(0, 1))
            .wrap_vec()
        );
    }

    #[test]
    fn when_after_an_alias_can_be_a_field_name() {
        let text = "label: when";
        let (items, errors) = parsed_selections(
            text,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "label",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "when",
                ),
            ],
        );
        let scalar = as_selection(items[0].item.reference());
        let alias = as_parsed(items[0].item.reference())
            .item
            .item
            .reader_alias
            .as_ref()
            .expect("the fixture selects with an alias");
        assert_eq!(alias.item, SelectionNameWrapper("label".intern().to()));
        assert_eq!(alias.location, span_of(text, "label"));
        assert_eq!(scalar.name.location, span_of(text, "when"));
        assert_eq!(errors, vec![]);
    }

    fn nested_fields(selection: &Selection) -> &SelectionSet {
        let Some(Ok(body)) = selection.selection_set.as_ref() else {
            panic!("the fixture selects a nested set")
        };
        let SelectionBody::Fields(fields) = body.item.reference() else {
            panic!("the fixture selects ordinary fields")
        };
        fields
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
        let object = as_selection(items[0].item.reference());
        assert_eq!(object.name.location, span_of(text, "pet"));
        let inner = nested_fields(object).0.reference();
        assert_eq!(inner.len(), 2);
        assert_eq!(
            as_selection(inner[0].item.reference()).name.location,
            span_of(text, "name")
        );
        assert_eq!(
            as_selection(inner[1].item.reference()).name.location,
            span_of(text, "age")
        );
        assert!(
            as_selection(inner[0].item.reference())
                .selection_set
                .is_none()
        );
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
        let object = as_selection(items[0].item.reference());
        let outer = object
            .arguments
            .as_ref()
            .expect("the fixture selects with arguments");
        assert_eq!(outer.location, span_of(text, "(petId)"));
        let inner = as_selection(nested_fields(object).0[0].item.reference())
            .arguments
            .as_ref()
            .expect("the nested selection selects with arguments");
        assert_eq!(inner.location, span_of(text, "(true)"));
    }

    #[test]
    fn an_alias_before_a_brace_is_a_selection_set() {
        use DeclarationOrReference::{Declaration, Reference};
        use IsographSemanticToken::{Brace, Colon, FieldName};
        let text = "details: { name }";
        let (items, errors) = parsed_selections(
            text,
            &[
                (FieldName(Declaration), "details"),
                (Colon, ":"),
                (Brace, "{"),
                (FieldName(Reference), "name"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let selection = as_parsed(items[0].item.reference()).item.item.reference();
        assert_eq!(
            selection.response_name(),
            SelectionNameWrapper("details".intern().to())
                .with_span(span_of(text, "details"))
                .wrap_some()
        );
        assert_eq!(selection.item.location, span_of(text, "{ name }"));
        let SelectionItem::SelectionSet(set) = selection.item.item.reference() else {
            panic!("the test selects a selection set");
        };
        assert_eq!(
            as_selection(set.0[0].item.reference()).name.location,
            span_of(text, "name")
        );
    }

    #[test]
    fn a_brace_on_the_line_after_a_field_is_a_selection_set_without_an_alias() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Brace, FieldName};
        let text = "bar\n{ baz }";
        let (items, errors) = parsed_selections(
            text,
            &[
                (FieldName(Reference), "bar"),
                (Brace, "{"),
                (FieldName(Reference), "baz"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(as_selection(items[0].item.reference()).selection_set, None);
        let selection = as_parsed(items[1].item.reference()).item.item.reference();
        assert_eq!(selection.response_name(), None);
        assert_eq!(selection.item.location, span_of(text, "{ baz }"));
        assert!(matches!(
            selection.item.item,
            SelectionItem::SelectionSet(_)
        ));
    }

    #[test]
    fn a_doubled_comma_between_selections_is_an_error() {
        let text = "a,, b";
        let (items, errors) = parsed_items(
            text,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "a",
                ),
                (IsographSemanticToken::Content, ","),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "b",
                ),
            ],
        );
        assert_eq!(items.len(), 3);
        assert_eq!(
            as_selection(items[0].item.reference()).name.location,
            span_of(text, "a")
        );
        assert_eq!(
            as_selection(items[2].item.reference()).name.location,
            span_of(text, "b")
        );
        assert_eq!(
            errors,
            expected(
                Expectation::Selection,
                Found::Token(NonBracketTokenKind::Comma)
            )
            .with_span(Span::new(2, 3))
            .wrap_vec()
        );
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
                == expected(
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
                == expected(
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
