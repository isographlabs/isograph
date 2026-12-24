use std::ops::Deref;

use prelude::Postfix;
use resolve_position::{PathLink, PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::chunk_stream::{GroupKind, ItemCursor};
use crate::parse_iso_literal::{parse_fn, parse_loadable};
use crate::types::consume_type_argument_list;
use crate::{
    ArgumentList, AstError, BracketKind, Chunk, ChunkContentItem, DeclarationOrReference,
    Expectation, IsographFieldDirectiveList, IsographResolutionNode, IsographSemanticToken,
    LoadableDeclaration, LoadableDeclarationParent, LoadableDeclarationPath, LoadableKeyword,
    NonBracketToken, NonBracketTokenKind, Slot, TypeArgumentList, UnparsedChunkItems,
    VariantNameWrapper, consume_argument_list, consume_directives, require_interned_identifier,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionSetParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectionSet(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// A selection in a selection set, and the alias of its value there.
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
    /// `None` for a selection set without an alias, which is an error.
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
    Loadable(#[parent_variant(Selection)] LoadableDeclaration),
}

impl SelectionItem {
    /// The name of the value when the selection has no alias.
    pub fn default_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        match self {
            Self::Field(field) => field.name.wrap_some(),
            Self::Loadable(loadable) => loadable.selection.as_ref().ok()?.item.default_name(),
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
            Self::Variant(variant) => variant.directive_set.as_ref(),
            Self::SelectionSet(_) => None,
        }
    }

    /// The field, with or without `loadable` in front of it.
    pub fn selected_field(&self) -> Option<&Selection> {
        match self {
            Self::Field(field) => field.wrap_some(),
            Self::Loadable(loadable) => loadable.selection.as_ref().ok()?.item.selected_field(),
            Self::Variant(_) | Self::SelectionSet(_) => None,
        }
    }
}

/// The path of the `selected_field` of the item.
pub fn selected_field_path<'a>(
    selection: &'a AliasedSelectionPath<'a>,
) -> Option<SelectionPath<'a>> {
    let parent = SelectionItemParent::AliasedSelection(PathLink::Borrowed(selection));
    field_path(selection.inner.item.item.reference(), parent)
}

fn field_path<'a>(
    item: &'a SelectionItem,
    parent: SelectionItemParent<'a>,
) -> Option<SelectionPath<'a>> {
    match item {
        SelectionItem::Field(field) => field.path(parent).wrap_some(),
        SelectionItem::Loadable(loadable) => {
            let selection = loadable.selection.as_ref().ok()?.item.reference();
            let path = LoadableDeclarationPath {
                inner: loadable,
                parent: LoadableDeclarationParent::Selection(parent),
            };
            field_path(selection, SelectionItemParent::Loadable(path.to()))
        }
        SelectionItem::Variant(_) | SelectionItem::SelectionSet(_) => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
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

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionBodyParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchArms(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<MatchArm, UnparsedChunkItems>, UnparsedChunkItems>>>,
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
pub struct SelectionNameWrapper(pub common_lang_types::SelectionName);

#[derive(Debug)]
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(SelectionBodyParent<'a>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
    /// The set is itself the selection in this place.
    Item(SelectionItemParent<'a>),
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

/// The place where a selection stands, which decides the record it reads.
#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    /// The record is the one of the `loadable`.
    Loadable(PathLink<'a, LoadableDeclarationPath<'a>>),
}

impl<'a> SelectionItemParent<'a> {
    /// The item of a selection set that the selection is in. `Err` holds the
    /// `loadable` of a literal, which is in no selection set.
    pub fn enclosing_item(&self) -> Result<&AliasedSelectionPath<'a>, &'a LoadableDeclaration> {
        match self {
            Self::AliasedSelection(selection) => selection.deref().wrap_ok(),
            Self::Loadable(loadable) => match loadable.parent.reference() {
                LoadableDeclarationParent::Selection(parent) => parent.enclosing_item(),
                LoadableDeclarationParent::Literal(_) => loadable.inner.wrap_err(),
            },
        }
    }
}

pub type SelectionPath<'a> = PositionResolutionPath<&'a Selection, SelectionItemParent<'a>>;

pub type VariantSelectionPath<'a> =
    PositionResolutionPath<&'a VariantSelection, SelectionItemParent<'a>>;

pub type SelectionNameWrapperPath<'a> =
    PositionResolutionPath<&'a SelectionNameWrapper, SelectionNameWrapperParent<'a>>;

pub(crate) fn consume_selection_set(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<SelectionSet>> {
    cursor.consume_group_if(GroupKind::SelectionSet, |cursor, children| {
        SelectionSet(children.item.parse_each_chunk(
            cursor,
            Expectation::Separator(BracketKind::Brace),
            parse_selection,
        ))
    })
}

fn consume_match_arms(cursor: &mut ItemCursor<'_>) -> Result<WithSpan<SelectionBody>, ()> {
    cursor
        .require_group(GroupKind::Brace, |cursor, children| {
            SelectionBody::Match(MatchArms(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Brace),
                parse_match_arm,
            )))
        })
        .map_err(|()| cursor.expected(Expectation::MatchArms))
        .map_err(|error| cursor.report_error(error))
}

fn parse_match_arm(cursor: &mut ItemCursor<'_>) -> Result<MatchArm, WithSpan<AstError>> {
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
    let _ = require_arrow(cursor);
    let body = if cursor
        .consume_keyword("match", IsographSemanticToken::Keyword)
        .is_some()
    {
        consume_match_arms(cursor)
    } else {
        consume_selection_set(cursor)
            .map(|set| set.map(SelectionBody::Fields))
            .ok_or_else(|| cursor.expected(Expectation::SelectionSet))
            .map_err(|error| cursor.report_error(error))
    };
    MatchArm { pattern, body }.wrap_ok()
}

/// Reports a missing `=>`.
pub(crate) fn require_arrow(cursor: &mut ItemCursor<'_>) -> Result<(), ()> {
    cursor
        .require_token(NonBracketTokenKind::Arrow, IsographSemanticToken::Arrow)
        .map(|_| ())
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Arrow)))
        .map_err(|error| cursor.report_error(error))
}

fn parse_selection(cursor: &mut ItemCursor<'_>) -> Result<AliasedSelection, WithSpan<AstError>> {
    let (reader_alias, expected_name) = match cursor.peek_kind_after_next() {
        Some(ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Colon))) => {
            let alias = require_interned_identifier(
                cursor,
                IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                Expectation::Selection,
            )?;
            cursor
                .require_token(NonBracketTokenKind::Colon, IsographSemanticToken::Colon)
                .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Colon)))?;
            (
                alias.map(SelectionNameWrapper).wrap_some(),
                Expectation::OneOf(&[
                    Expectation::Token(NonBracketTokenKind::Identifier),
                    Expectation::SelectionSet,
                ]),
            )
        }
        _ => (None, Expectation::Selection),
    };
    AliasedSelection {
        reader_alias,
        item: cursor.spanning(|cursor| parse_selection_item(cursor, expected_name))?,
    }
    .wrap_ok()
}

pub(crate) fn parse_selection_item(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<SelectionItem, WithSpan<AstError>> {
    if let Some(selection_set) = consume_selection_set(cursor) {
        return SelectionItem::SelectionSet(selection_set.item).wrap_ok();
    }
    if let Some(keyword) = consume_loadable_keyword(cursor) {
        return SelectionItem::Loadable(parse_loadable(cursor, keyword)).wrap_ok();
    }
    if let Some(keyword) = consume_fn_keyword(cursor) {
        return SelectionItem::Loadable(parse_fn(cursor, keyword)).wrap_ok();
    }
    if consume_keyword_before_name(cursor, "as").is_some() {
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
    parse_field(cursor, expected_name).map(SelectionItem::Field)
}

/// Consumes nothing when the next word is the name of a field.
fn consume_loadable_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>> {
    let mut following = cursor.peek_kinds_after_next();
    let next = following.next()?;
    if let ChunkContentItem::Group(group) = next
        && matches!(group.opening.item.0, BracketKind::Parenthesis)
    {
        let chunks = group.children.item.0.as_slice();
        if chunks.is_empty() {
            name_or_braces(following.next()?)?;
        } else {
            chunks
                .iter()
                .find_map(|chunk| name_and_colon(chunk.item.reference()))?;
        }
    } else {
        name_or_braces(next)?;
    }
    cursor
        .consume_keyword("loadable", IsographSemanticToken::Keyword)
        .map(|location| LoadableKeyword.with_span(location))
}

/// Consumes nothing when no `=>` follows, because `fn` is then the name of a
/// field.
fn consume_fn_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>> {
    let mut following = cursor.peek_kinds_after_next().peekable();
    following.next_if(|item| is_group(item, BracketKind::Angle));
    following.next_if(|item| is_group(item, BracketKind::Parenthesis));
    token_of_kind(following.next()?, NonBracketTokenKind::Arrow)?;
    cursor
        .consume_keyword("fn", IsographSemanticToken::Keyword)
        .map(|location| LoadableKeyword.with_span(location))
}

fn is_group(item: &ChunkContentItem, kind: BracketKind) -> bool {
    matches!(item, ChunkContentItem::Group(group) if group.opening.item.0 == kind)
}

/// `Some` when `item` is a name or a pair of braces.
fn name_or_braces(item: &ChunkContentItem) -> Option<()> {
    if let ChunkContentItem::Group(group) = item {
        matches!(group.opening.item.0, BracketKind::Brace).to_option()
    } else {
        token_of_kind(item, NonBracketTokenKind::Identifier)
    }
}

/// `Some` when the chunk starts with `name:`.
fn name_and_colon(chunk: &Chunk) -> Option<()> {
    let mut items = chunk.contents().iter().map(|item| item.item.reference());
    token_of_kind(items.next()?, NonBracketTokenKind::Identifier)?;
    token_of_kind(items.next()?, NonBracketTokenKind::Colon)
}

fn token_of_kind(item: &ChunkContentItem, kind: NonBracketTokenKind) -> Option<()> {
    matches!(item, ChunkContentItem::NonBracket(token) if token.0 == kind).to_option()
}

/// `word` is the name of a field when no name follows it.
fn consume_keyword_before_name(cursor: &mut ItemCursor<'_>, word: &'static str) -> Option<Span> {
    token_of_kind(
        cursor.peek_kind_after_next()?,
        NonBracketTokenKind::Identifier,
    )?;
    cursor.consume_keyword(word, IsographSemanticToken::Keyword)
}

/// `foo<User>(id) @bar { ... }` or `match foo<User>(id) @bar { ... }`
fn parse_field(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<Selection, WithSpan<AstError>> {
    let match_keyword = consume_keyword_before_name(cursor, "match");
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
        expected_name,
    )?
    .map(SelectionNameWrapper);
    Selection {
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
        AstError, DeclarationOrReference, Found, IsoLiteralItem, IsographSemanticToken,
        NonBracketTokenKind, OpenBracket, parse_iso_literal,
        parsed_items::{as_parsed, as_selection, parsed_items, span_of},
    };

    type ParsedSelections = (
        Vec<WithSpan<Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>>>,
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

    fn first_item_and_error_count(set: &str) -> (SelectionItem, usize) {
        let parsed = parse_iso_literal(format!("field A.b {set}").as_str());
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
    fn loadable_is_a_keyword_before_a_field_a_set_and_declared_parameters() {
        for text in [
            "{ loadable foo }",
            "{ loadable(id: FooId) foo(id) }",
            "{ loadable() foo }",
            "{ loadable loadable }",
            "{ loadable { foo } }",
            "{ loadable() { foo } }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Loadable(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
        for text in [
            "{ loadable }",
            "{ loadable(id) }",
            "{ loadable() }",
            "{ loadable, foo }",
        ] {
            let (item, errors) = first_item_and_error_count(text);
            assert!(
                matches!(item, SelectionItem::Field(_)) && errors == 0,
                "{text}: {item:?}"
            );
        }
        let (item, errors) = first_item_and_error_count("{ loadable(id: FooId) }");
        assert!(
            matches!(item.reference(), SelectionItem::Loadable(loadable) if loadable.selection.is_err()),
            "{item:?}"
        );
        assert_eq!(errors, 1);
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
            let errors = |name| parse_iso_literal(&format!("field A.b {{ {name}{rest} }}")).errors;
            assert_ne!(errors("fn"), vec![], "{rest}");
            assert_eq!(errors("fn"), errors("ab"), "{rest}");
        }
    }

    fn error_messages(text: &str) -> Vec<String> {
        parse_iso_literal(text)
            .errors
            .iter()
            .map(|error| error.item.to_string())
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
        let messages = error_messages("field A.b { fn => foo }");
        assert!(
            matches!(messages.as_slice(), [found] if found.starts_with(PARAMETERS)),
            "{messages:?}"
        );
    }

    #[test]
    fn each_start_of_a_function_parses_without_a_panic() {
        for text in [
            "fn<T>(id: Option<T>) => fn() => foo<T>(id) { a }",
            "field A.b { x: fn<T>(id: Option<T>) => fn() => foo<T>(id) { a } }",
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
            let indent = "field A.b { ".len();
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
            "loadable foo",
            "loadable { foo }",
            "loadable(id: Option<FooId>, size: Number) foo<Bar>({ id: id }, size) @baz",
            "loadable(id: FooId, 3) foo(id)",
        ] {
            let in_field = first_item_and_error_count(format!("{{ {text} }}").as_str());
            let indent = "field A.b { ".len();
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
            AstError::expected(Expectation::MatchArms, Found::EndOfChunk)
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
        let text = "field Root.page { match result { Ok { name } } }";
        let parsed = crate::parse_iso_literal(text);
        let expected = AstError::expected(
            Expectation::Token(NonBracketTokenKind::Arrow),
            Found::Group(OpenBracket(BracketKind::Brace)),
        );
        assert!(matches!(parsed.errors.as_slice(), [error]
            if error.item == crate::ParseError::Ast(expected)));
        assert!(matches!(
            crate::resolve_offset(parsed.reference(), span_of(text, "name")),
            Some(IsographResolutionNode::SelectionNameWrapper(_)),
        ));
    }

    #[test]
    fn as_is_a_keyword_only_before_a_variant_in_the_same_selection() {
        let (_, errors) = parsed_selections(
            "as\nas Some {}",
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "as",
                ),
                (IsographSemanticToken::Keyword, "as"),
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
            "as Some, label",
            &[
                (IsographSemanticToken::Keyword, "as"),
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
            AstError::expected(Expectation::SelectionSet, Found::EndOfChunk)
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
    fn as_after_an_alias_can_be_a_field_name() {
        let text = "label: as";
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
                    "as",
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
        assert_eq!(scalar.name.location, span_of(text, "as"));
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
