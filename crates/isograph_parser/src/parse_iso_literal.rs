use common_lang_types::{Diagnostic, LiteralSpan, SelectableName};
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::{PositionResolutionPath, ResolvePosition};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::DeclarationKeyword;
use crate::chunk_stream::{ChunkStream, GroupKind, ItemCursor};
use crate::layout::{Group, Layout};
use crate::string_value::intern_quoted_string;
use crate::{
    BracketError, ChunkedLevel, ChunkedRoot, Comment, DECLARATION_KEYWORD, DeclarationOrReference,
    Expectation, ExpectedFound, Found, IsographFieldDirectiveList, IsographResolutionNode,
    IsographSemanticToken, NonBracketTokenKind, RecordDeclaration, RecordKeyDeclarationPath,
    RecordedToken, Selection, SelectionItem, SelectionItemParent, SelectionSet, Slot, Spacing,
    TypeAnnotation, TypeAnnotationPath, TypeParameterList, UNCLOSED_COMMENT, UnparsedChunkItems,
    UnparsedChunkItemsParent, VariableDeclarationList, VariableDeclarationPath,
    VariantDeclarationPath, VariantList, VariantSelection, WrappedType, chunk, comments,
    consume_directives, consume_selection_set, consume_type_parameter_list,
    consume_variable_declaration_list, consume_wrapped_type, declaration_keyword, first_token,
    intern_block_string_value, match_brackets, parse_record_declaration, parse_selection_item,
    parse_stream, parse_type_annotation, parse_variant_list, require_arrow,
    require_interned_identifier, tokenize,
};

pub type IsoLiteralParse = Slot<IsoLiteralItem, UnparsedChunkItems>;

pub type IsoLiteralParsePath<'a> = PositionResolutionPath<&'a IsoLiteralParse, ()>;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum IsoLiteralItem {
    Entity(EntityDeclaration),
    Loadable(#[parent_variant(Literal)] LoadableDeclaration),
    Selectable(SelectableDeclaration),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(EntityDeclaration)]
    pub type_parameters: Option<Result<WithSpan<TypeParameterList>, ()>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub description: Option<WithSpan<Description>>,
    /// `None` for `entity`, which has no payload.
    #[resolve_field(ok)]
    pub body: Option<Result<WithSpan<EntityBody>, MissingBody>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingBody {
    Struct,
    Enum,
}

/// The payload of a `struct` and the variants of an `enum`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum EntityBody {
    /// `(String)` after `struct Cursor`
    Wrapper(#[parent_variant(Struct)] WrappedType),
    /// `{ from: Number, to: Number }` after `struct Range`
    Record(RecordDeclaration),
    /// `{ Compact, Full }` after `enum Size`
    Enum(VariantList),
}

/// `fn(id: FooId) => foo(id)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableDeclarationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableDeclaration {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub variable_definitions: Result<WithSpan<VariableDeclarationList>, ()>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}

impl LoadableDeclaration {
    fn outer_group(&self) -> Group {
        let selection = self.selection.as_ref();
        match selection.map(|selection| selection.item.as_ref()) {
            Ok(
                SelectionItem::Field(Selection {
                    selection_set: Some(Ok(_)),
                    ..
                })
                | SelectionItem::Variant(VariantSelection {
                    selection_set: Ok(_),
                    ..
                })
                | SelectionItem::SelectionSet(_),
            ) => Group::Block,
            Ok(SelectionItem::Loadable(loadable)) => loadable.outer_group(),
            Ok(SelectionItem::Field(_) | SelectionItem::Variant(_)) | Err(()) => Group::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableKeyword;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectableDeclaration {
    #[resolve_field(ok)]
    #[parent_variant(SelectableDeclaration)]
    pub parent_type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(FieldParent)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(SelectableDeclaration)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field(ok)]
    #[parent_variant(SelectableDeclaration)]
    pub target_type: Option<Result<WithSpan<TypeAnnotation>, ()>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub description: Option<WithSpan<Description>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

impl SelectableDeclaration {
    pub fn parent_name(&self) -> WithSpan<EntityNameWrapper> {
        self.parent_type.item.name
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, derive_more::Display, ResolvePosition)]
#[resolve_position(parent_type = EntityNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityNameWrapper(pub common_lang_types::EntityName);

#[derive(Copy, Clone, Debug, PartialEq, Eq, derive_more::Display, ResolvePosition)]
#[resolve_position(parent_type = SelectableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct SelectableNameWrapper(pub common_lang_types::SelectableName);

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = DescriptionParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Description(pub common_lang_types::DescriptionValue);

#[derive(Debug)]
pub enum DescriptionParent<'a> {
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    VariantDeclaration(VariantDeclarationPath<'a>),
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum EntityNameWrapperParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    TypeAnnotation(TypeAnnotationPath<'a>),
}

pub type EntityDeclarationPath<'a> =
    PositionResolutionPath<&'a EntityDeclaration, IsoLiteralParsePath<'a>>;

/// The place of a `fn`, which decides the record that it reads.
#[derive(Debug)]
pub enum LoadableDeclarationParent<'a> {
    /// The record is `Root`.
    Literal(IsoLiteralParsePath<'a>),
    /// The record is the one that the selection set reads.
    Selection(SelectionItemParent<'a>),
}

pub type LoadableDeclarationPath<'a> =
    PositionResolutionPath<&'a LoadableDeclaration, LoadableDeclarationParent<'a>>;

pub type LoadableKeywordPath<'a> =
    PositionResolutionPath<&'a LoadableKeyword, LoadableDeclarationPath<'a>>;

pub type SelectableDeclarationPath<'a> =
    PositionResolutionPath<&'a SelectableDeclaration, IsoLiteralParsePath<'a>>;

pub type DescriptionPath<'a> = PositionResolutionPath<&'a Description, DescriptionParent<'a>>;

pub type EntityNameWrapperPath<'a> =
    PositionResolutionPath<&'a EntityNameWrapper, EntityNameWrapperParent<'a>>;

pub type SelectableNameWrapperPath<'a> =
    PositionResolutionPath<&'a SelectableNameWrapper, SelectableDeclarationPath<'a>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedIsoLiteral {
    pub item: Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral>,
    pub errors: Vec<Diagnostic<LiteralSpan>>,
    pub tokens: Vec<RecordedToken>,
}

impl ParsedIsoLiteral {
    /// Visits the root first, then each subtree in depth-first preorder.
    /// Empty literals have no root. A failed parse exposes its recovery tree.
    pub fn for_each_path(
        &self,
        mut visit: impl for<'a> FnMut(WithSpan<IsographResolutionNode<'a>>),
    ) {
        match self.item.reference() {
            Ok(parse) => parse.item.for_each_path(&|| (), parse.location, &mut visit),
            Err(UnparsedIsoLiteral::Empty) => {}
            Err(UnparsedIsoLiteral::Tokens(tokens)) => tokens.for_each_path(
                &|| UnparsedChunkItemsParent::IsoLiteral,
                tokens.span(),
                &mut visit,
            ),
        }
    }

    pub fn loadable(&self) -> Option<&LoadableDeclaration> {
        match self.item.as_ref().ok()?.item.item.item.reference() {
            IsoLiteralItem::Loadable(declaration) => declaration.wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        }
    }

    /// The items after the declaration that did not parse.
    pub fn extra(&self) -> Option<&WithSpan<UnparsedChunkItems>> {
        self.item.as_ref().ok()?.item.extra.as_ref()
    }

    pub(crate) fn outer_group(&self) -> Group {
        match self
            .item
            .as_ref()
            .map(|parsed| parsed.item.item.item.reference())
        {
            Ok(IsoLiteralItem::Loadable(loadable)) => loadable.outer_group(),
            Ok(IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_)) | Err(_) => Group::Block,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnparsedIsoLiteral {
    /// The grammar received no content other than line breaks.
    Empty,
    /// The tokens that the failed parse did not read, or every token of the
    /// literal when the parse read them all.
    Tokens(UnparsedChunkItems),
}

pub fn parse_iso_literal(text: &str) -> ParsedIsoLiteral {
    let (brackets, bracket_errors) = match_brackets(tokenize(text), text.len() as u32);
    let (tree, comma_errors) = chunk(brackets.reference());
    let mut ast_errors = Vec::new();
    let mut tokens = Vec::new();
    let location = tree.location;
    let item = parse_chunked_iso_literal(text, tree, &mut ast_errors, &mut tokens);
    let comments = comments(text);
    if matches!(item, Err(UnparsedIsoLiteral::Empty))
        && bracket_errors.is_empty()
        && comments
            .iter()
            .all(|comment| comment.item == Comment::Closed)
    {
        ast_errors.push(Diagnostic::new(
            "Expected a declaration. An isograph literal cannot be empty.",
            LiteralSpan(location),
        ));
    }
    record_unmatched_closes(&mut tokens, bracket_errors.as_slice());
    insert_tokens(
        &mut tokens,
        comments.iter().map(|comment| {
            let spacing = Spacing::before(&text[comment.location.as_usize_range().end..]);
            RecordedToken::with_layout(
                IsographSemanticToken::Comment,
                comment.location,
                Layout::Comment(spacing),
            )
        }),
    );
    let allowed_before = comments_allowed_before(text);
    let comment_errors = comments.into_iter().filter_map(|comment| {
        let message = match comment.item {
            Comment::Closed if comment.location.start < allowed_before => return None,
            Comment::Closed => MISPLACED_COMMENT,
            Comment::Unclosed => UNCLOSED_COMMENT,
        };
        Diagnostic::new(message, LiteralSpan(comment.location)).wrap_some()
    });
    let bracket_errors = bracket_errors.into_iter().map(|error| {
        let location = match error.reference() {
            BracketError::UnmatchedOpen(open) => open.location,
            BracketError::UnmatchedClose(close) => close.location,
        };
        Diagnostic::new(error.to_string(), LiteralSpan(location))
    });
    let comma_errors = comma_errors
        .into_iter()
        .map(|error| Diagnostic::new(error.to_string(), LiteralSpan(error.0)));
    let mut errors = bracket_errors
        .chain(comma_errors)
        .chain(comment_errors)
        .chain(ast_errors)
        .collect::<Vec<_>>();
    errors.sort_by_key(|error| error.location.0.start);
    ParsedIsoLiteral {
        item,
        errors,
        tokens,
    }
}

const MISPLACED_COMMENT: &str = "A comment is not allowed here. Comments can stand only outside of the declarations of a `.iso` file and in front of a top-level `fn`.";

/// A comment is an error if it starts at this offset or after it. A literal
/// without a keyword already has an error, so a comment in front adds none.
fn comments_allowed_before(text: &str) -> u32 {
    match declaration_keyword(text).map(|keyword| keyword.item) {
        Some(
            DeclarationKeyword::Entity
            | DeclarationKeyword::Struct
            | DeclarationKeyword::Enum
            | DeclarationKeyword::Field,
        ) => 0,
        Some(DeclarationKeyword::Fn) | None => {
            first_token(text).map_or(text.len() as u32, |token| token.location.start)
        }
    }
}

fn record_unmatched_closes(tokens: &mut Vec<RecordedToken>, errors: &[BracketError]) {
    let closes = errors.iter().filter_map(|error| match error {
        BracketError::UnmatchedClose(close) => {
            RecordedToken::new(IsographSemanticToken::Bracket, close.location).wrap_some()
        }
        BracketError::UnmatchedOpen(_) => None,
    });
    insert_tokens(tokens, closes);
}

/// Adds tokens at their places in the source. Both lists are in source order.
fn insert_tokens(tokens: &mut Vec<RecordedToken>, added: impl Iterator<Item = RecordedToken>) {
    let start = |token: &RecordedToken| token.location.map(|location| location.start);
    let mut added = added.peekable();
    if added.peek().is_none() {
        return;
    }
    let mut merged = Vec::with_capacity(tokens.len());
    tokens.drain(..).for_each(|recorded| {
        if let Some(recorded) = start(recorded.reference()) {
            while let Some(token) = added.next_if(|token| start(token) < recorded.wrap_some()) {
                merged.push(token);
            }
        }
        merged.push(recorded);
    });
    merged.extend(added);
    *tokens = merged;
}

/// `span` is relative to the start of the literal. Returns `None` for an empty
/// or whitespace-only literal.
pub fn resolve_offset(parsed: &ParsedIsoLiteral, span: Span) -> Option<IsographResolutionNode<'_>> {
    match parsed.item.reference() {
        Ok(parse) => parse.resolve((), span).wrap_some(),
        Err(UnparsedIsoLiteral::Empty) => None,
        Err(UnparsedIsoLiteral::Tokens(tokens)) => tokens
            .resolve(UnparsedChunkItemsParent::IsoLiteral, span)
            .wrap_some(),
    }
}

pub(crate) fn parse_chunked_iso_literal(
    text: &str,
    root: WithSpan<ChunkedRoot>,
    errors: &mut Vec<Diagnostic<LiteralSpan>>,
    tokens: &mut Vec<RecordedToken>,
) -> Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral> {
    let location = root.location;
    let Some((head, tail)) = root.item.0.split_first() else {
        return UnparsedIsoLiteral::Empty.wrap_err();
    };
    let mut stream = ChunkStream::new(root.item.0.as_slice(), text, tokens, errors);
    stream.cursor().consume_line_breaks();
    if stream.require_end().is_ok() {
        return UnparsedIsoLiteral::Empty.wrap_err();
    }
    parse_stream(
        &mut stream,
        Expectation::EndOfDeclaration,
        parse_iso_literal_item,
        || NonEmpty {
            head: head.clone(),
            tail: tail.to_vec(),
        },
    )
    .item
    .map(|parse| parse.with_span(location))
    .map_err(UnparsedIsoLiteral::Tokens)
}

fn parse_iso_literal_item(
    cursor: &mut ItemCursor<'_>,
) -> Result<IsoLiteralItem, Diagnostic<LiteralSpan>> {
    cursor.consume_line_breaks();
    let keyword = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::Keyword,
        )
        .map_err(|()| cursor.expected(DECLARATION_KEYWORD))?;
    match keyword.text().parse::<DeclarationKeyword>() {
        Ok(DeclarationKeyword::Entity) => IsoLiteralItem::Entity(parse_entity(cursor)?).wrap_ok(),
        Ok(DeclarationKeyword::Struct) => IsoLiteralItem::Entity(parse_struct(cursor)?).wrap_ok(),
        Ok(DeclarationKeyword::Enum) => IsoLiteralItem::Entity(parse_enum(cursor)?).wrap_ok(),
        Ok(DeclarationKeyword::Fn) => {
            let keyword = LoadableKeyword.with_span(keyword.location);
            IsoLiteralItem::Loadable(parse_fn(cursor, keyword)).wrap_ok()
        }
        Ok(DeclarationKeyword::Field) => {
            IsoLiteralItem::Selectable(parse_selectable_declaration(cursor)?).wrap_ok()
        }
        Err(_) => {
            let found = Found::Token(NonBracketTokenKind::Identifier);
            Diagnostic::new(
                ExpectedFound::new(DECLARATION_KEYWORD, found).to_string(),
                LiteralSpan(keyword.location),
            )
            .wrap_err()
        }
    }
}

fn parse_type_dot_name(
    cursor: &mut ItemCursor<'_>,
) -> Result<(WithSpan<TypeAnnotation>, WithSpan<SelectableName>), Diagnostic<LiteralSpan>> {
    let parent_type = parse_type_annotation(cursor)?;
    cursor
        .require_token(NonBracketTokenKind::Period, IsographSemanticToken::Period)
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Period)))?;
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    (parent_type, name).wrap_ok()
}

fn parse_entity(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, Diagnostic<LiteralSpan>> {
    let (name, type_parameters) = parse_entity_name_and_parameters(cursor)?;
    let (directive_set, description) = consume_directives_and_description(cursor);
    EntityDeclaration {
        name,
        type_parameters,
        directive_set,
        description,
        body: None,
    }
    .wrap_ok()
}

fn parse_struct(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, Diagnostic<LiteralSpan>> {
    let (name, type_parameters) = parse_entity_name_and_parameters(cursor)?;
    let wrapped = consume_wrapped_type(cursor);
    let (directive_set, description) = consume_directives_and_description(cursor);
    let body = match wrapped {
        Some(wrapped) => wrapped.map(EntityBody::Wrapper).wrap_ok(),
        None => consume_entity_braces(cursor, Expectation::StructPayload, |cursor, children| {
            EntityBody::Record(parse_record_declaration(cursor, children))
        })
        .map_err(|()| MissingBody::Struct),
    };
    EntityDeclaration {
        name,
        type_parameters,
        directive_set,
        description,
        body: body.wrap_some(),
    }
    .wrap_ok()
}

fn parse_enum(cursor: &mut ItemCursor<'_>) -> Result<EntityDeclaration, Diagnostic<LiteralSpan>> {
    let (name, type_parameters) = parse_entity_name_and_parameters(cursor)?;
    let (directive_set, description) = consume_directives_and_description(cursor);
    let body = consume_entity_braces(cursor, Expectation::EnumVariants, |cursor, children| {
        EntityBody::Enum(parse_variant_list(cursor, children))
    })
    .map_err(|()| MissingBody::Enum);
    EntityDeclaration {
        name,
        type_parameters,
        directive_set,
        description,
        body: body.wrap_some(),
    }
    .wrap_ok()
}

type EntityNameAndParameters = (
    WithSpan<EntityNameWrapper>,
    Option<Result<WithSpan<TypeParameterList>, ()>>,
);

fn parse_entity_name_and_parameters(
    cursor: &mut ItemCursor<'_>,
) -> Result<EntityNameAndParameters, Diagnostic<LiteralSpan>> {
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Declaration),
        Expectation::Token(NonBracketTokenKind::Identifier),
    )?;
    let type_parameters = consume_type_parameter_list(cursor);
    (name.map(EntityNameWrapper), type_parameters).wrap_ok()
}

fn consume_entity_braces(
    cursor: &mut ItemCursor<'_>,
    expected: Expectation,
    parse_inside: impl FnOnce(&mut ItemCursor<'_>, &WithSpan<ChunkedLevel>) -> EntityBody,
) -> Result<WithSpan<EntityBody>, ()> {
    let body = cursor
        .require_group(GroupKind::Brace, parse_inside)
        .map_err(|()| cursor.expected(expected))
        .map_err(|error| cursor.report_error(error));
    cursor.consume_line_breaks();
    body
}

/// The rest of `fn(id: FooId) => foo(id)` after `keyword`.
///
/// Without the `=>`, a selection is read for the editor, and its absence is not
/// a second error.
///
/// Consumes line breaks only after a selection, so that `fn() =>`, a line
/// break and `foo` report one error.
pub(crate) fn parse_fn(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> LoadableDeclaration {
    let type_parameters = consume_field_type_parameter_list(cursor);
    let variable_definitions = consume_variable_declaration_list(cursor)
        .ok_or_else(|| cursor.expected(Expectation::FunctionParameters))
        .map_err(|error| cursor.report_error(error));
    let arrow = match variable_definitions {
        Ok(_) => require_arrow(cursor),
        Err(()) => cursor
            .require_token(NonBracketTokenKind::Arrow, IsographSemanticToken::Arrow)
            .map(|_| ()),
    };
    let selection = cursor
        .spanning(|cursor| parse_selection_item(cursor, Expectation::Selection).map(Box::new))
        .map_err(|error| {
            if arrow.is_ok() {
                cursor.report_error(error);
            }
        });
    if selection.is_ok() {
        cursor.consume_line_breaks();
    }
    LoadableDeclaration {
        keyword,
        type_parameters,
        variable_definitions,
        selection,
    }
}

fn parse_selectable_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<SelectableDeclaration, Diagnostic<LiteralSpan>> {
    let parent_type_parameters = consume_field_type_parameter_list(cursor);
    let (parent_type, name) = parse_type_dot_name(cursor)?;
    let type_parameters = consume_field_type_parameter_list(cursor);
    let variable_definitions = consume_variable_declaration_list(cursor);
    let target_type = consume_to_target(cursor);
    let (directive_set, description) = consume_directives_and_description(cursor);
    let selection_set = consume_selection_set(cursor);
    cursor.consume_line_breaks();
    SelectableDeclaration {
        parent_type_parameters,
        parent_type,
        name: name.map(SelectableNameWrapper),
        type_parameters,
        variable_definitions,
        target_type,
        directive_set,
        description,
        selection_set,
    }
    .wrap_ok()
}

fn consume_field_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<Box<TypeParameterList>>, ()>> {
    consume_type_parameter_list(cursor).map(|list| list.map(|spanned| spanned.map(Box::new)))
}

fn consume_to_target(cursor: &mut ItemCursor<'_>) -> Option<Result<WithSpan<TypeAnnotation>, ()>> {
    cursor.consume_keyword("to", IsographSemanticToken::Keyword)?;
    parse_type_annotation(cursor)
        .map_err(|error| cursor.report_error(error))
        .wrap_some()
}

/// The directives are on the line of the text before them. Line breaks can
/// precede and follow the description.
fn consume_directives_and_description(
    cursor: &mut ItemCursor<'_>,
) -> (
    Option<WithSpan<IsographFieldDirectiveList>>,
    Option<WithSpan<Description>>,
) {
    let directive_set = consume_directives(cursor);
    cursor.consume_line_breaks();
    let description = consume_description(cursor);
    cursor.consume_line_breaks();
    (directive_set, description)
}

pub(crate) fn consume_description(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<Description>> {
    if let Some(span) = cursor.consume_description_token(NonBracketTokenKind::StringLiteral) {
        return intern_quoted_string(span)
            .map(|value| Description(value).with_span(span.location))
            .map_err(|error| cursor.report_error(error))
            .ok();
    }
    let Some(span) = cursor.consume_description_token(NonBracketTokenKind::BlockStringLiteral)
    else {
        cursor.accepts(Expectation::Description);
        return None;
    };
    Description(intern_block_string_value(span.exclude_ends(3).text()))
        .with_span(span.location)
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use prelude::Postfix;
    use resolve_position::ResolvePosition;
    use span::{Span, WithSpan, WithSpanPostfix};

    use super::*;
    use crate::{
        AliasedSelection, BracketKind, ChunkContentItemParent, DECLARATION_KEYWORD, Expectation,
        Found, IsographDirectiveNameWrapper, IsographFieldDirectiveListParent,
        IsographResolutionNode, NonBracketTokenKind, OpenBracket, SelectionBody,
        SelectionNameWrapper, SelectionNameWrapperParent, SelectionSet, SelectionSetParent, Slot,
        UnparsedChunkItems, UnparsedChunkItemsParent, VariableDeclaration, VariableDeclarationList,
        VariableNameWrapper, VariableNameWrapperParent,
        assert_semantic_tokens::assert_semantic_tokens,
        chunk, match_brackets,
        parsed_items::{as_parsed, as_selection, description_or, error_texts, expected, span_of},
        tokenize,
    };
    use Expectation::EndOfDeclaration;
    use NonBracketTokenKind::{At, Comma, Identifier, LineBreak, NumberLiteral, Period};

    fn parsed_root(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> (
        Result<WithSpan<IsoLiteralParse>, UnparsedIsoLiteral>,
        Vec<WithSpan<String>>,
    ) {
        // This panics when a bracket or a comma of the text is an error.
        chunked(text);
        let parsed = parse_iso_literal(text);
        assert_semantic_tokens(text, &parsed.tokens, expected_tokens);
        (parsed.item, error_texts(parsed.errors.reference()))
    }

    fn parsed(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> (WithSpan<IsoLiteralParse>, Vec<WithSpan<String>>) {
        let (item, errors) = parsed_root(text, expected_tokens);
        (item.expect("the fixture's declaration parses"), errors)
    }

    fn unparsed_declaration(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> (UnparsedChunkItems, Vec<WithSpan<String>>) {
        match parsed_root(text, expected_tokens) {
            (Err(UnparsedIsoLiteral::Tokens(unparsed)), errors) => (unparsed, errors),
            (item, _) => panic!("the fixture's declaration does not parse, got {item:?}"),
        }
    }

    fn tokens_span(unparsed: &UnparsedChunkItems) -> Span {
        Span::join(unparsed.0.first().location, unparsed.0.last().location)
    }

    fn unparsed_tokens(parsed: &ParsedIsoLiteral) -> &UnparsedChunkItems {
        match parsed.item.reference() {
            Err(UnparsedIsoLiteral::Tokens(unparsed)) => unparsed,
            item => panic!("the fixture's declaration does not parse, got {item:?}"),
        }
    }

    fn resolved(parsed: &ParsedIsoLiteral, span: Span) -> IsographResolutionNode<'_> {
        resolve_offset(parsed, span).expect("the fixture is not an empty literal")
    }

    fn parsed_with_errors(
        text: &str,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) -> ParsedIsoLiteral {
        let parsed = parse_iso_literal(text);
        assert_semantic_tokens(text, &parsed.tokens, expected_tokens);
        parsed
    }

    fn token(kind: NonBracketTokenKind) -> Expectation {
        Expectation::Token(kind)
    }

    fn chunked(text: &str) -> WithSpan<ChunkedRoot> {
        let (brackets, bracket_errors) = match_brackets(tokenize(text), text.len() as u32);
        assert!(bracket_errors.is_empty(), "for literal {text:?}");
        let (tree, comma_errors) = chunk(brackets.reference());
        assert_eq!(comma_errors, vec![], "for literal {text:?}");
        tree
    }

    fn stream_of<'a>(
        tree: &'a WithSpan<ChunkedRoot>,
        text: &'a str,
        tokens: &'a mut Vec<RecordedToken>,
        errors: &'a mut Vec<Diagnostic<LiteralSpan>>,
    ) -> crate::chunk_stream::ChunkStream<'a> {
        crate::chunk_stream::ChunkStream::new(tree.item.0.as_slice(), text, tokens, errors)
    }

    fn first_slot(parse: &WithSpan<IsoLiteralParse>) -> &Slot<IsoLiteralItem, UnparsedChunkItems> {
        parse.item.reference()
    }

    fn parsed_item(parse: &WithSpan<IsoLiteralParse>) -> &IsoLiteralItem {
        first_slot(parse).item.item.reference()
    }

    fn as_loadable(parse: &WithSpan<IsoLiteralParse>) -> &LoadableDeclaration {
        match parsed_item(parse) {
            IsoLiteralItem::Loadable(declaration) => declaration,
            item => panic!("expected a loadable declaration, got {item:?}"),
        }
    }

    fn loaded_item(parse: &WithSpan<IsoLiteralParse>) -> &SelectionItem {
        as_loadable(parse)
            .selection
            .as_ref()
            .expect("the fixture has a selection")
            .item
            .reference()
    }

    fn loaded_selection(parse: &WithSpan<IsoLiteralParse>) -> &Selection {
        let SelectionItem::Field(selection) = loaded_item(parse) else {
            panic!("the fixture selects a field")
        };
        selection
    }

    fn set_parent<'a, 'b>(selection: &'b crate::SelectionPath<'a>) -> &'b SelectionSetParent<'a> {
        let crate::SelectionItemParent::AliasedSelection(selection) = selection.parent.reference()
        else {
            panic!("the fixture selects the field in a set")
        };
        selection.parent.parent.parent.reference()
    }

    fn as_selectable(parse: &WithSpan<IsoLiteralParse>) -> &SelectableDeclaration {
        match parsed_item(parse) {
            IsoLiteralItem::Selectable(declaration) => declaration,
            item => panic!("expected a selectable declaration, got {item:?}"),
        }
    }

    fn variables_of(parse: &WithSpan<IsoLiteralParse>) -> &WithSpan<VariableDeclarationList> {
        as_selectable(parse)
            .variable_definitions
            .as_ref()
            .expect("the fixture's declaration carries variable definitions")
    }

    fn as_declared(
        slot: &Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>,
    ) -> &VariableDeclaration {
        slot.as_ref()
            .expect("the fixture's variable declaration parses")
            .item
            .item
            .reference()
    }

    fn selections(
        selection_set: &WithSpan<SelectionSet>,
    ) -> &[WithSpan<Result<Slot<AliasedSelection, UnparsedChunkItems>, UnparsedChunkItems>>] {
        selection_set.item.0.reference()
    }

    fn selection_set_of(declaration: &SelectableDeclaration) -> &WithSpan<SelectionSet> {
        declaration
            .selection_set
            .as_ref()
            .expect("the fixture writes a selection set")
    }

    fn assert_no_declaration(
        text: &str,
        reason: String,
        reason_span: Span,
        expected_tokens: &[(IsographSemanticToken, &str)],
    ) {
        let (_, errors) = unparsed_declaration(text, expected_tokens);
        assert!(
            errors
                .iter()
                .any(|error| error.item == reason && error.location == reason_span),
            "for literal {text:?}, errors were {errors:?}",
        );
    }

    #[test]
    fn a_loadable_declaration_parses_with_tight_spans() {
        let text = "fn() => foo";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
            ],
        );
        let selection = loaded_selection(parse.reference());
        assert_eq!(
            selection.name.item,
            SelectionNameWrapper("foo".intern().to())
        );
        assert_eq!(selection.name.location, span_of(text, "foo"));
        assert_eq!(errors, vec![]);
        assert_eq!(parse.location, Span::from_usize(0, text.len()));
    }

    #[test]
    fn surrounding_line_breaks_and_interior_spaces_are_insignificant() {
        for text in ["\n  fn() => foo\n", "\n\nfn() => foo", "fn()   =>   foo"] {
            let (parse, errors) = parsed(
                text,
                &[
                    (IsographSemanticToken::Keyword, "fn"),
                    (IsographSemanticToken::Parenthesis, "("),
                    (IsographSemanticToken::Parenthesis, ")"),
                    (IsographSemanticToken::Arrow, "=>"),
                    (
                        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                        "foo",
                    ),
                ],
            );
            assert_eq!(
                loaded_selection(parse.reference()).name.location,
                span_of(text, "foo"),
                "for literal {text:?}"
            );
            assert_eq!(errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn empty_literal_is_empty_with_empty_literal_error() {
        let parsed = parsed_with_errors("", &[]);
        assert_eq!(parsed.item, UnparsedIsoLiteral::Empty.wrap_err());
        assert!(
            parsed.errors.iter().any(|error| error.message
                == "Expected a declaration. An isograph literal cannot be empty.")
        );
    }

    #[test]
    fn empty_and_whitespace_only_literals_are_empty_literal_errors() {
        for text in ["", "   ", "\n\n"] {
            let parsed = parsed_with_errors(text, &[]);
            assert_eq!(
                parsed.item,
                UnparsedIsoLiteral::Empty.wrap_err(),
                "for literal {text:?}"
            );
            assert_eq!(
                error_texts(parsed.errors.reference()),
                "Expected a declaration. An isograph literal cannot be empty."
                    .to_owned()
                    .with_span(Span::from_usize(0, text.len()))
                    .wrap_vec(),
                "for literal {text:?}",
            );
        }
    }

    #[test]
    fn a_comma_before_loadable_is_not_skipped() {
        let text = ",fn() => foo";
        let (_, errors) = unparsed_declaration(
            text,
            &[
                (IsographSemanticToken::Content, ","),
                (IsographSemanticToken::Content, "fn"),
                (IsographSemanticToken::Bracket, "("),
                (IsographSemanticToken::Bracket, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (IsographSemanticToken::Content, "foo"),
            ],
        );
        assert_eq!(
            errors,
            expected(DECLARATION_KEYWORD, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn two_leading_commas_fail_at_the_first() {
        let text = ",,fn() => foo";
        let (unparsed, errors) = unparsed_declaration(
            text,
            &[
                (IsographSemanticToken::Content, ","),
                (IsographSemanticToken::Content, ","),
                (IsographSemanticToken::Content, "fn"),
                (IsographSemanticToken::Bracket, "("),
                (IsographSemanticToken::Bracket, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (IsographSemanticToken::Content, "foo"),
            ],
        );
        assert_eq!(
            errors,
            expected(DECLARATION_KEYWORD, Found::Token(Comma))
                .with_span(Span::new(0, 1))
                .wrap_vec(),
        );
        assert_eq!(
            tokens_span(unparsed.reference()),
            Span::from_usize(0, text.len()),
        );
    }

    #[test]
    fn a_lone_comma_is_a_failed_declaration() {
        let text = ",";
        let (_, errors) = unparsed_declaration(text, &[(IsographSemanticToken::Content, ",")]);
        assert_eq!(
            errors,
            expected(DECLARATION_KEYWORD, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn an_unclosed_group_after_a_loadable_keeps_its_name() {
        let text = "fn() => foo {";
        let parsed = parsed_with_errors(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Brace, "{"),
            ],
        );
        assert_eq!(
            error_texts(parsed.errors.reference()),
            "Unclosed '{'"
                .to_owned()
                .with_span(span_of(text, "{"))
                .wrap_vec()
        );
        let parse = parsed.item.expect("the fixture has a loadable");
        assert_eq!(
            loaded_selection(parse.reference()).name.location,
            span_of(text, "foo")
        );
    }

    #[test]
    fn a_stray_close_is_a_parse_error_and_the_declaration_parses() {
        let text = "field Query.foo { a ), b }";
        let parsed = parsed_with_errors(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "a",
                ),
                (IsographSemanticToken::Bracket, ")"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "b",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let parse = parsed.item.expect("the fixture has a field");
        assert_eq!(
            selections(selection_set_of(as_selectable(parse.reference()))).len(),
            2
        );
        let close = span_of(text, ")");
        assert_eq!(
            error_texts(parsed.errors.reference()),
            "Unexpected ')'".to_owned().with_span(close).wrap_vec(),
        );
    }

    #[test]
    fn a_final_comma_after_the_declaration_is_an_error() {
        for text in ["fn() => foo,", "\nfn() => foo,\n"] {
            let (parse, errors) = parsed(
                text,
                &[
                    (IsographSemanticToken::Keyword, "fn"),
                    (IsographSemanticToken::Parenthesis, "("),
                    (IsographSemanticToken::Parenthesis, ")"),
                    (IsographSemanticToken::Arrow, "=>"),
                    (
                        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                        "foo",
                    ),
                    (IsographSemanticToken::Content, ","),
                ],
            );
            as_loadable(parse.reference());
            assert_eq!(
                errors,
                expected(EndOfDeclaration, Found::Token(Comma))
                    .with_span(span_of(text, ","))
                    .wrap_vec(),
                "for literal {text:?}",
            );
        }
    }

    #[test]
    fn a_comma_then_a_second_declaration_is_leftover_at_the_comma() {
        let text = "fn() => foo, field User.name";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, ","),
                (IsographSemanticToken::Content, "field"),
                (IsographSemanticToken::Content, "User"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "name"),
            ],
        );
        as_loadable(parse.reference());
        assert_eq!(
            first_slot(parse.reference())
                .extra
                .as_ref()
                .expect("comma and the second declaration")
                .location,
            span_of(text, ", field User.name"),
        );
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_second_declaration_on_the_next_line_is_leftover() {
        let text = "fn() => foo\nfield User.name";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "field"),
                (IsographSemanticToken::Content, "User"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "name"),
            ],
        );
        as_loadable(parse.reference());
        assert!(first_slot(parse.reference()).extra.is_some());
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "field"))
                .wrap_vec(),
        );
    }

    #[test]
    fn loadable_name_on_the_next_line_fails_at_the_line_break() {
        let text = "fn() =>\nfoo";
        let arrow_end = span_of(text, "=>").end;
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (IsographSemanticToken::Content, "foo"),
            ],
        );
        assert_eq!(
            errors,
            expected(Expectation::Selection, Found::Token(LineBreak))
                .with_span(Span::new(arrow_end, arrow_end + 1))
                .wrap_vec(),
        );
        assert!(as_loadable(parse.reference()).selection.is_err());
    }

    #[test]
    fn an_unknown_keyword_is_an_error_at_the_keyword() {
        let text = "fieldd Query.foo { bar }";
        assert_no_declaration(
            text,
            expected(DECLARATION_KEYWORD, Found::Token(Identifier)),
            span_of(text, "fieldd"),
            &[
                (IsographSemanticToken::Keyword, "fieldd"),
                (IsographSemanticToken::Content, "Query"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "foo"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
    }

    #[test]
    fn a_literal_opening_with_a_group_expects_a_keyword() {
        let text = "{ bar }";
        assert_no_declaration(
            text,
            expected(
                DECLARATION_KEYWORD,
                Found::Group(OpenBracket(BracketKind::Brace)),
            ),
            span_of(text, "{ bar }"),
            &[
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
    }

    #[test]
    fn a_pointer_keyword_is_not_a_declaration() {
        let text = "pointer Pet.BestFriend to Owner { id }";
        assert_no_declaration(
            text,
            expected(DECLARATION_KEYWORD, Found::Token(Identifier)),
            span_of(text, "pointer"),
            &[
                (IsographSemanticToken::Keyword, "pointer"),
                (IsographSemanticToken::Content, "Pet"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "BestFriend"),
                (IsographSemanticToken::Content, "to"),
                (IsographSemanticToken::Content, "Owner"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
    }

    #[test]
    fn a_loadable_without_a_name_expects_a_selection() {
        let bare = "fn() =>";
        let arrow_end = span_of(bare, "=>").end;
        let (parse, errors) = parsed(
            bare,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
            ],
        );
        assert_eq!(
            errors,
            expected(Expectation::Selection, Found::EndOfChunk)
                .with_span(Span::new(arrow_end, arrow_end))
                .wrap_vec(),
        );
        let declaration = as_loadable(parse.reference());
        assert_eq!(declaration.keyword.location, span_of(bare, "fn"));
        assert!(declaration.selection.is_err());

        let numeric = "fn() => 42";
        let (_, errors) = parsed(
            numeric,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (IsographSemanticToken::Number, "42"),
            ],
        );
        assert_eq!(
            errors,
            expected(Expectation::Selection, Found::Token(NumberLiteral))
                .with_span(span_of(numeric, "42"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_loadable_declares_parameters_and_passes_arguments() {
        use DeclarationOrReference::{Declaration, Reference};
        use IsographSemanticToken::{
            Arrow, Colon, FieldName, Keyword, Parenthesis, Type, Variable,
        };
        let text = "fn(id: FooId) => foo(id)";
        let (parse, errors) = parsed(
            text,
            &[
                (Keyword, "fn"),
                (Parenthesis, "("),
                (Variable(Declaration), "id"),
                (Colon, ":"),
                (Type(Reference), "FooId"),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (FieldName(Reference), "foo"),
                (Parenthesis, "("),
                (Variable(Reference), "id"),
                (Parenthesis, ")"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_loadable(parse.reference());
        let parameters = declaration
            .variable_definitions
            .as_ref()
            .expect("the fixture declares a parameter");
        assert_eq!(parameters.location, span_of(text, "(id: FooId)"));
        let selection = declaration
            .selection
            .as_ref()
            .expect("the fixture selects a field");
        assert_eq!(selection.location, span_of(text, "foo(id)"));
    }

    #[test]
    fn a_loadable_without_a_selection_keeps_its_parameters() {
        let text = "fn(n: Number) =>";
        let parsed = parse_iso_literal(text);
        let end = text.len() as u32;
        assert_eq!(
            error_texts(parsed.errors.reference()),
            expected(Expectation::Selection, Found::EndOfChunk)
                .with_span(Span::new(end, end))
                .wrap_vec(),
        );
        let declaration = parsed.loadable().expect("the fixture is a loadable");
        assert!(declaration.variable_definitions.is_ok());
    }

    #[test]
    fn a_type_after_loadable_is_read_as_the_name() {
        let text = "fn() => Root.foo";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "Root",
                ),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "foo"),
            ],
        );
        assert_eq!(
            loaded_selection(parse.reference()).name.location,
            span_of(text, "Root")
        );
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Period))
                .with_span(span_of(text, "."))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_trailing_comma_after_a_loadable_is_extra() {
        let text = "fn() => foo,";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, ","),
            ],
        );
        as_loadable(parse.reference());
        let extra = first_slot(parse.reference())
            .extra
            .as_ref()
            .expect("the comma is extra");
        assert_eq!(extra.location, span_of(text, ","));
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn leftover_dollars_after_loadable_are_extra() {
        let text = "fn() => $ $";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (IsographSemanticToken::Error, "$"),
                (IsographSemanticToken::Error, "$"),
            ],
        );
        let extra = first_slot(parse.reference())
            .extra
            .as_ref()
            .expect("the dollars are extra");
        assert_eq!(extra.location, span_of(text, "$ $"));
        assert!(errors.iter().any(|error| {
            error.item
                == expected(
                    Expectation::Selection,
                    Found::Token(NonBracketTokenKind::Error),
                )
        }));
    }

    #[test]
    fn leftover_then_a_trailing_comma_are_both_extra() {
        let text = "fn() => foo bar,";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Content, ","),
            ],
        );
        as_loadable(parse.reference());
        let extra = first_slot(parse.reference())
            .extra
            .as_ref()
            .expect("bar and the comma are extra");
        assert_eq!(extra.location, span_of(text, "bar,"));
        assert!(errors.iter().any(|error| {
            error.item == expected(EndOfDeclaration, Found::Token(Identifier))
                && error.location == span_of(text, "bar")
        }));
    }

    #[test]
    fn a_failed_form_that_consumed_every_item_still_has_extra() {
        let text = "field";
        let (unparsed, _) =
            unparsed_declaration(text, &[(IsographSemanticToken::Keyword, "field")]);
        assert_eq!(tokens_span(unparsed.reference()), span_of(text, "field"));
    }

    #[test]
    fn a_failed_form_puts_unread_remainder_in_extra() {
        let text = "field Foo.$ asdf";
        let (unparsed, errors) = unparsed_declaration(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Foo",
                ),
                (IsographSemanticToken::Period, "."),
                (IsographSemanticToken::Error, "$"),
                (IsographSemanticToken::Content, "asdf"),
            ],
        );
        assert_eq!(tokens_span(unparsed.reference()), span_of(text, "$ asdf"));
        assert!(errors.iter().any(|error| {
            error.item == expected(token(Identifier), Found::Token(NonBracketTokenKind::Error))
                && error.location == span_of(text, "$")
        }));
    }

    #[test]
    fn a_trailing_comma_after_a_loadable_resolves_to_the_comma() {
        let text = "fn() => foo,";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, ","),
            ],
        );
        match parse.resolve((), span_of(text, ",")) {
            IsographResolutionNode::NonBracketToken(_) => {}
            node => panic!("expected the leftover comma, got {node:?}"),
        }
    }

    #[test]
    fn tokens_after_a_complete_loadable_are_leftover() {
        let text = "fn() => foo bar";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "bar"),
            ],
        );
        as_loadable(parse.reference());
        assert!(first_slot(parse.reference()).extra.as_ref().is_some());
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "bar"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_selection_set_on_a_loadable_belongs_to_its_field() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Arrow, Brace, FieldName, Keyword, Parenthesis};
        let (parse, errors) = parsed(
            "fn() => foo { bar }",
            &[
                (Keyword, "fn"),
                (Parenthesis, "("),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (FieldName(Reference), "foo"),
                (Brace, "{"),
                (FieldName(Reference), "bar"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert!(matches!(
            loaded_selection(parse.reference())
                .selection_set
                .as_ref()
                .map(|body| body.as_ref().map(|body| body.item.reference())),
            Some(Ok(SelectionBody::Fields(set))) if set.0.len() == 1
        ));
    }

    #[test]
    fn a_loadable_can_have_a_set_as_its_selection() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Arrow, Brace, FieldName, Keyword, Parenthesis};
        let (parse, errors) = parsed(
            "fn() => { foo, bar }",
            &[
                (Keyword, "fn"),
                (Parenthesis, "("),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (Brace, "{"),
                (FieldName(Reference), "foo"),
                (FieldName(Reference), "bar"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert!(matches!(
            loaded_item(parse.reference()),
            SelectionItem::SelectionSet(set) if set.0.len() == 2
        ));
    }

    #[test]
    fn a_loadable_declares_type_parameters_after_its_keyword() {
        use DeclarationOrReference::{Declaration, Reference};
        use IsographSemanticToken::{
            AngleBracket, Arrow, Colon, FieldName, Keyword, Parenthesis, Type,
        };
        let (parse, errors) = parsed(
            "fn<T>(item: T) => foo<T>(item)",
            &[
                (Keyword, "fn"),
                (AngleBracket, "<"),
                (IsographSemanticToken::TypeParameter, "T"),
                (AngleBracket, ">"),
                (Parenthesis, "("),
                (IsographSemanticToken::Variable(Declaration), "item"),
                (Colon, ":"),
                (Type(Reference), "T"),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (FieldName(Reference), "foo"),
                (AngleBracket, "<"),
                (Type(Reference), "T"),
                (AngleBracket, ">"),
                (Parenthesis, "("),
                (IsographSemanticToken::Variable(Reference), "item"),
                (Parenthesis, ")"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert!(matches!(
            as_loadable(parse.reference()).type_parameters.as_ref(),
            Some(Ok(list)) if list.item.0.len() == 1
        ));
    }

    #[test]
    fn a_match_after_loadable_belongs_to_its_field() {
        use DeclarationOrReference::Reference;
        use IsographSemanticToken::{Arrow, Brace, EnumMember, FieldName, Keyword, Parenthesis};
        let (parse, errors) = parsed(
            "fn() => match foo { Some => { bar } }",
            &[
                (Keyword, "fn"),
                (Parenthesis, "("),
                (Parenthesis, ")"),
                (Arrow, "=>"),
                (Keyword, "match"),
                (FieldName(Reference), "foo"),
                (Brace, "{"),
                (EnumMember(Reference), "Some"),
                (Arrow, "=>"),
                (Brace, "{"),
                (FieldName(Reference), "bar"),
                (Brace, "}"),
                (Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert!(matches!(
            loaded_selection(parse.reference())
                .selection_set
                .as_ref()
                .map(|body| body.as_ref().map(|body| body.item.reference())),
            Some(Ok(SelectionBody::Match(arms))) if arms.0.len() == 1
        ));
    }

    #[test]
    fn a_field_directive_sits_between_the_target_and_the_description() {
        let text = "field Pet.BestFriend to Owner @updatable \"x\" { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Owner",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "updatable"),
                (IsographSemanticToken::Description, "\"x\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let field = as_selectable(parse.reference());
        assert!(field.target_type.is_some());
        assert_eq!(
            field
                .directive_set
                .as_ref()
                .expect("the fixture carries a directive")
                .location,
            span_of(text, "@updatable")
        );
        assert!(field.description.is_some());
    }

    #[test]
    fn two_directives_on_one_selection_stay_in_one_list() {
        let text = "field Query.Foo { bar @loadable @updatable }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "updatable"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let directives = as_selection(
            selections(selection_set_of(as_selectable(parse.reference())))[0]
                .item
                .reference(),
        )
        .directive_set
        .as_ref()
        .expect("the fixture selects with directives");
        assert_eq!(directives.item.0.len(), 2);
        assert_eq!(directives.location, span_of(text, "@loadable @updatable"));
    }

    #[test]
    fn a_directive_on_the_next_line_is_its_own_failed_selection() {
        let text = "field Query.Foo { bar\n@loadable }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Content, "@"),
                (IsographSemanticToken::Content, "loadable"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let items = selections(selection_set_of(as_selectable(parse.reference())));
        assert_eq!(items.len(), 2);
        as_selection(items[0].item.reference());
        assert!(items[1].item.is_err());
        assert!(errors.iter().any(|error| {
            error.item
                == expected(
                    Expectation::Selection,
                    Found::Token(NonBracketTokenKind::At),
                )
                && error.location == span_of(text, "@")
        }));
    }

    #[test]
    fn an_unknown_directive_name_parses() {
        let text = "fn() => foo @notARealDirective";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "notARealDirective"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            loaded_selection(parse.reference())
                .directive_set
                .as_ref()
                .expect("the fixture carries a directive")
                .item
                .0
                .first()
                .as_ref()
                .expect("the fixture names the directive")
                .item
                .name
                .item,
            IsographDirectiveNameWrapper("notARealDirective".intern().to())
        );
    }

    #[test]
    fn a_field_directive_before_the_description_parses_with_the_rest() {
        let text = "field Query.Foo(id: ID) @component \"the route\" { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "id",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "ID",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (IsographSemanticToken::Description, "\"the route\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let field = as_selectable(parse.reference());
        assert!(field.variable_definitions.is_some());
        assert!(field.description.is_some());
        assert_eq!(selections(selection_set_of(field)).len(), 1);
    }

    #[test]
    fn a_loadable_selection_with_arguments_parses() {
        let text = "field Query.Foo { bar @loadable(true), baz }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Boolean, "true"),
                (IsographSemanticToken::Parenthesis, ")"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "baz",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let items = selections(selection_set_of(as_selectable(parse.reference())));
        assert_eq!(items.len(), 2);
        assert_eq!(
            as_selection(items[1].item.reference()).name.location,
            span_of(text, "baz")
        );
    }

    #[test]
    fn several_directives_parse() {
        let text = "field Query.Foo @a @b(1) { bar @c @d }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "a"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "b"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "c"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "d"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let field = as_selectable(parse.reference());
        assert_eq!(
            field
                .directive_set
                .as_ref()
                .expect("the fixture carries directives")
                .item
                .0
                .len(),
            2
        );
    }

    #[test]
    fn a_loadable_directive_parses() {
        let text = "fn() => foo @lazyLoad";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "lazyLoad"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            loaded_selection(parse.reference()).name.location,
            span_of(text, "foo")
        );
    }

    #[test]
    fn a_directive_with_an_argument_error_reports_the_argument_error() {
        let text = "field Query.Foo { bar @loadable(x zz) }";
        let (_, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "x",
                ),
                (IsographSemanticToken::Content, "zz"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(
            errors,
            expected(
                Expectation::Separator(BracketKind::Parenthesis),
                Found::Token(NonBracketTokenKind::Identifier),
            )
            .with_span(span_of(text, "zz"))
            .wrap_vec()
        );
    }

    #[test]
    fn at_without_a_name_keeps_the_loadable() {
        let text = "fn() => foo @";
        let end = span_of(text, "@").end;
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::At, "@"),
            ],
        );
        let directives = loaded_selection(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture writes @");
        assert!(directives.item.0.first().is_err());
        assert_eq!(
            errors,
            expected(token(Identifier), Found::EndOfChunk)
                .with_span(Span::new(end, end))
                .wrap_vec()
        );
    }

    #[test]
    fn directive_names_resolve_through_the_host() {
        let text = "field Query.Foo { bar @loadable }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "loadable")) {
            IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
                match name.parent.parent.parent {
                    IsographFieldDirectiveListParent::Selection(_) => {}
                    parent => panic!("expected a selection directive list, got {parent:?}"),
                }
            }
            node => panic!("expected the directive name leaf, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "@")) {
            IsographResolutionNode::IsographFieldDirective(_) => {}
            node => panic!("expected the directive, got {node:?}"),
        }
    }

    #[test]
    fn leftover_after_a_loadable_resolves_to_the_leftover_token() {
        let text = "fn() => foo bar";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "bar"),
            ],
        );
        match parse.resolve((), span_of(text, "bar")) {
            IsographResolutionNode::NonBracketToken(_) => {}
            node => panic!("expected the leftover token, got {node:?}"),
        }
    }

    #[test]
    fn a_gap_after_the_item_resolves_to_the_slot() {
        let text = "fn() => foo bar";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::Content, "bar"),
            ],
        );
        let gap = Span::new(span_of(text, "foo").end, span_of(text, "bar").start);
        match parse.resolve((), gap) {
            IsographResolutionNode::IsoLiteralSlot(path) => {
                assert!(path.inner.extra.is_some());
            }
            node => panic!("expected IsoLiteralSlot, got {node:?}"),
        }
    }

    #[test]
    fn names_resolve_to_their_leaves_and_the_rest_to_the_declaration() {
        let text = "fn() => foo";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
            ],
        );
        match parse.resolve((), span_of(text, "foo")) {
            IsographResolutionNode::SelectionNameWrapper(_) => {}
            node => panic!("expected the selection name leaf, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "fn")) {
            IsographResolutionNode::LoadableKeyword(_) => {}
            node => panic!("expected the keyword leaf, got {node:?}"),
        }
        let gap = Span::new(span_of(text, "fn").end, span_of(text, "foo").start);
        match parse.resolve((), gap) {
            IsographResolutionNode::LoadableDeclaration(_) => {}
            node => panic!("expected the declaration leaf, got {node:?}"),
        }
    }

    #[test]
    fn positions_inside_a_failed_first_chunk_resolve_through_the_cloned_chunk() {
        let text = "fieldd Query.foo { bar }";
        let parsed = parsed_with_errors(
            text,
            &[
                (IsographSemanticToken::Keyword, "fieldd"),
                (IsographSemanticToken::Content, "Query"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "foo"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        match resolved(parsed.reference(), span_of(text, "bar")) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::Identifier);
            }
            node => panic!("expected the token leaf, got {node:?}"),
        }
    }

    #[test]
    fn the_unrecognized_keyword_resolves_to_the_unparsed_tokens_of_the_literal() {
        let text = "fieldd Query.foo { bar }";
        let parsed = parsed_with_errors(
            text,
            &[
                (IsographSemanticToken::Keyword, "fieldd"),
                (IsographSemanticToken::Content, "Query"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "foo"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(
            tokens_span(unparsed_tokens(parsed.reference())),
            span_of(text, "Query.foo { bar }"),
        );
        match resolved(parsed.reference(), span_of(text, "fieldd")) {
            IsographResolutionNode::UnparsedChunkItems(path) => {
                assert!(matches!(path.parent, UnparsedChunkItemsParent::IsoLiteral));
            }
            node => panic!("expected UnparsedChunkItems, got {node:?}"),
        }
    }

    #[test]
    fn a_selectable_declaration_parses_with_selections() {
        let text = "field Query.Foo {\n  bar,\n  baz\n}";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "baz",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let declaration = as_selectable(parse.reference());
        assert_eq!(
            declaration.parent_name().item,
            EntityNameWrapper("Query".intern().to())
        );
        assert_eq!(
            declaration.name.item,
            SelectableNameWrapper("Foo".intern().to())
        );
        assert_eq!(declaration.parent_type.location, span_of(text, "Query"));
        assert_eq!(declaration.name.location, span_of(text, "Foo"));
        assert_eq!(
            selection_set_of(declaration).location,
            Span::new(span_of(text, "{").start, span_of(text, "}").end)
        );
        let items = selections(selection_set_of(declaration));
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
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn empty_selection_sets_hold_zero_selections() {
        for text in [
            "field Query.Foo {}",
            "field Query.Foo { }",
            "field Query.Foo {\n}",
        ] {
            let (parse, errors) = parsed(
                text,
                &[
                    (IsographSemanticToken::Keyword, "field"),
                    (
                        IsographSemanticToken::Type(DeclarationOrReference::Reference),
                        "Query",
                    ),
                    (IsographSemanticToken::Period, "."),
                    (
                        IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                        "Foo",
                    ),
                    (IsographSemanticToken::Brace, "{"),
                    (IsographSemanticToken::Brace, "}"),
                ],
            );
            assert_eq!(
                selections(selection_set_of(as_selectable(parse.reference()))).len(),
                0,
                "for literal {text:?}"
            );
            assert_eq!(errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn a_field_declaration_without_a_selection_set_parses() {
        let text = "field Query.Foo";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(as_selectable(parse.reference()).selection_set, None);
    }

    #[test]
    fn a_description_and_selection_set_on_following_lines_attach() {
        let text = "\n  field Query.HomeRoute @component\n  \"\"\"\n  Show a list of pets\n  \"\"\"\n  {\n    pets {\n      id\n    }\n  }\n";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "HomeRoute",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (
                    IsographSemanticToken::Description,
                    "\"\"\"\n  Show a list of pets\n  \"\"\"",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pets",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let field = as_selectable(parse.reference());
        assert!(field.description.is_some());
        assert!(field.selection_set.is_some());
    }

    #[test]
    fn to_on_the_next_line_does_not_attach() {
        let text = "field Query.Foo\nto User { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Content, "to"),
                (IsographSemanticToken::Content, "User"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(as_selectable(parse.reference()).target_type, None);
        assert!(first_slot(parse.reference()).extra.is_some());
        assert!(errors.iter().any(|error| {
            error.item == description_or(EndOfDeclaration, Found::Token(Identifier))
                && error.location == span_of(text, "to")
        }));
    }

    #[test]
    fn a_directive_on_the_next_line_does_not_attach() {
        let text = "field Query.Foo\n@loadable { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Content, "@"),
                (IsographSemanticToken::Content, "loadable"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(as_selectable(parse.reference()).directive_set, None);
        assert!(first_slot(parse.reference()).extra.is_some());
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(At))
                .with_span(span_of(text, "@"))
                .wrap_vec(),
        );
    }

    #[test]
    fn variables_on_the_next_line_do_not_attach() {
        let text = "field Query.Foo\n(id: ID) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Bracket, "("),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Content, ":"),
                (IsographSemanticToken::Content, "ID"),
                (IsographSemanticToken::Bracket, ")"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(as_selectable(parse.reference()).variable_definitions, None);
        assert!(first_slot(parse.reference()).extra.is_some());
        assert_eq!(
            errors,
            description_or(
                EndOfDeclaration,
                Found::Group(OpenBracket(BracketKind::Parenthesis))
            )
            .with_span(span_of(text, "(id: ID)"))
            .wrap_vec(),
        );
    }

    #[test]
    fn a_comma_between_the_name_and_the_selection_set_does_not_attach() {
        let text = "field Query.Foo,\n{ bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Content, ","),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        assert_eq!(as_selectable(parse.reference()).selection_set, None);
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_failed_keyword_that_consumed_every_item_is_extra() {
        let text = "fieldd";
        let parsed = parsed_with_errors(text, &[(IsographSemanticToken::Keyword, "fieldd")]);
        assert_eq!(
            tokens_span(unparsed_tokens(parsed.reference())),
            span_of(text, "fieldd")
        );
        match resolved(parsed.reference(), span_of(text, "fieldd")) {
            IsographResolutionNode::NonBracketToken(_) => {}
            node => panic!("expected the leftover token, got {node:?}"),
        }
    }

    #[test]
    fn a_failed_keyword_after_a_consumed_line_break_puts_the_line_break_in_extra() {
        let text = "\nfieldd";
        let parsed = parsed_with_errors(text, &[(IsographSemanticToken::Keyword, "fieldd")]);
        assert_eq!(
            tokens_span(unparsed_tokens(parsed.reference())),
            Span::from_usize(0, text.len())
        );
        match resolved(parsed.reference(), Span::new(0, 1)) {
            IsographResolutionNode::NonBracketToken(token) => {
                assert_eq!(token.inner.0, NonBracketTokenKind::LineBreak);
            }
            node => panic!("expected the leftover line break, got {node:?}"),
        }
    }

    #[test]
    fn consume_line_breaks_does_not_record_them() {
        let text = "\nfn() => foo\n";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
            ],
        );
        assert_eq!(errors, vec![]);
        as_loadable(parse.reference());
    }

    #[test]
    fn a_final_comma_after_the_selectable_declaration_is_an_error() {
        let text = "field Query.Foo { bar },";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Content, ","),
            ],
        );
        as_selectable(parse.reference());
        assert_eq!(
            errors,
            expected(Expectation::EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn tokens_after_the_selection_set_are_leftover() {
        let text = "field Query.Foo { bar } junk";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Content, "junk"),
            ],
        );
        as_selectable(parse.reference());
        assert!(first_slot(parse.reference()).extra.is_some());
        assert_eq!(
            errors,
            expected(Expectation::EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "junk"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_field_without_a_description_has_none() {
        let text = "field Query.Foo { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(as_selectable(parse.reference()).description, None);
    }

    #[test]
    fn a_single_line_description_parses_with_its_quotes() {
        let text = "field Query.Foo \"the home route\" { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Description, "\"the home route\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let description = as_selectable(parse.reference())
            .description
            .as_ref()
            .expect("the fixture carries a description");
        assert_eq!(description.location, span_of(text, "\"the home route\""));
        assert_eq!(
            description.item,
            Description("the home route".intern().to())
        );
    }

    #[test]
    fn a_block_string_description_spans_lines_without_splitting_the_chunk() {
        let text = "field Query.Foo \"\"\"\n  the home\n  route\n\"\"\" { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (
                    IsographSemanticToken::Description,
                    "\"\"\"\n  the home\n  route\n\"\"\"",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        let description = declaration
            .description
            .as_ref()
            .expect("the fixture carries a description");
        assert_eq!(
            description.location,
            span_of(text, "\"\"\"\n  the home\n  route\n\"\"\"")
        );
        assert_eq!(selections(selection_set_of(declaration)).len(), 1);
    }

    #[test]
    fn a_description_after_the_selection_set_is_leftover() {
        let text = "field Query.Foo { bar } \"too late\"";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::String, "\"too late\""),
            ],
        );
        as_selectable(parse.reference());
        assert!(first_slot(parse.reference()).extra.is_some());
        assert_eq!(
            errors,
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(NonBracketTokenKind::StringLiteral)
            )
            .with_span(span_of(text, "\"too late\""))
            .wrap_vec(),
        );
    }

    #[test]
    fn a_loadable_carries_no_description() {
        let text = "fn() => foo \"nope\"";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::String, "\"nope\""),
            ],
        );
        as_loadable(parse.reference());
        assert_eq!(
            errors,
            expected(
                Expectation::EndOfDeclaration,
                Found::Token(NonBracketTokenKind::StringLiteral)
            )
            .with_span(span_of(text, "\"nope\""))
            .wrap_vec(),
        );
    }

    #[test]
    fn a_field_declaration_with_only_a_description_parses() {
        let text = "field Query.Foo \"the home route\"";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Description, "\"the home route\""),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert!(declaration.description.is_some());
        assert_eq!(declaration.selection_set, None);
    }

    #[test]
    fn a_field_without_to_has_no_target_type() {
        let text = "field Query.Foo { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(as_selectable(parse.reference()).target_type, None);
    }

    #[test]
    fn a_field_with_to_parses_the_target_type() {
        let text = "field Pet.BestFriend to Owner { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Owner",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert_eq!(
            declaration.name.item,
            SelectableNameWrapper("BestFriend".intern().to())
        );
        assert_eq!(declaration.name.location, span_of(text, "BestFriend"));
        let target = declaration
            .target_type
            .as_ref()
            .expect("the fixture writes to Owner")
            .as_ref()
            .expect("the fixture has a valid target");
        assert_eq!(target.location, span_of(text, "Owner"));
        assert_eq!(
            target.item.name.item,
            EntityNameWrapper("Owner".intern().to())
        );
        assert_eq!(selections(selection_set_of(declaration)).len(), 1);
    }

    #[test]
    fn a_full_field_parses_in_order() {
        let text = "field Pet.Owner(limit: Int) to Person \"the owner\" { name }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Owner",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "limit",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Person",
                ),
                (IsographSemanticToken::Description, "\"the owner\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "name",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert!(declaration.variable_definitions.is_some());
        assert_eq!(
            declaration
                .target_type
                .as_ref()
                .expect("the fixture writes to Person")
                .as_ref()
                .expect("the fixture has a valid target")
                .location,
            span_of(text, "Person")
        );
        assert!(declaration.description.is_some());
    }

    #[test]
    fn a_non_to_identifier_is_not_consumed_as_to() {
        let text = "field Query.Foo Owner { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Content, "Owner"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        as_selectable(parse.reference());
        assert_eq!(as_selectable(parse.reference()).selection_set, None);
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "Owner"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_missing_target_type_reports_after_to() {
        let text = "field Pet.BestFriend to { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(
            errors,
            expected(
                Expectation::TypeAnnotation,
                Found::Group(OpenBracket(BracketKind::Brace))
            )
            .with_span(span_of(text, "{ id }"))
            .wrap_vec()
        );
        let field = as_selectable(parse.reference());
        assert!(matches!(field.target_type, Some(Err(()))));
        assert!(field.selection_set.is_some());
    }

    #[test]
    fn a_to_at_the_end_of_the_chunk_expects_a_type() {
        let text = "field Pet.BestFriend to";
        let end = span_of(text, "to").end;
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
            ],
        );
        assert_eq!(
            errors,
            expected(Expectation::TypeAnnotation, Found::EndOfChunk)
                .with_span(Span::new(end, end))
                .wrap_vec()
        );
        let field = as_selectable(parse.reference());
        assert!(matches!(field.target_type, Some(Err(()))));
    }

    #[test]
    fn a_to_after_the_description_is_not_a_target() {
        let text = "field Query.Foo \"x\" to Owner { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Description, "\"x\""),
                (IsographSemanticToken::Content, "to"),
                (IsographSemanticToken::Content, "Owner"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        let declaration = as_selectable(parse.reference());
        assert!(declaration.description.is_some());
        assert_eq!(declaration.target_type, None);
        assert_eq!(
            errors,
            expected(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "to"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_final_comma_after_a_field_with_to_is_an_error() {
        let text = "field Pet.BestFriend to Owner { id },";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Owner",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Content, ","),
            ],
        );
        as_selectable(parse.reference());
        assert_eq!(
            errors,
            expected(Expectation::EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn to_and_the_target_resolve_with_their_ancestry() {
        let text = "field Pet.BestFriend to Owner { id }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "BestFriend",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Owner",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "to")) {
            IsographResolutionNode::SelectableDeclaration(_) => {}
            node => panic!("expected the declaration at `to`, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "BestFriend")) {
            IsographResolutionNode::SelectableNameWrapper(name) => {
                assert_eq!(
                    name.parent
                        .inner
                        .target_type
                        .as_ref()
                        .and_then(|target| target.as_ref().ok())
                        .map(|target| target.location),
                    span_of(text, "Owner").wrap_some(),
                );
            }
            node => panic!("expected the field name leaf, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "Owner")) {
            IsographResolutionNode::EntityNameWrapper(name) => match name.parent {
                EntityNameWrapperParent::TypeAnnotation(annotation) => assert!(matches!(
                    annotation.parent,
                    crate::TypeAnnotationParent::SelectableDeclaration(_)
                )),
                parent @ EntityNameWrapperParent::EntityDeclaration(_) => {
                    panic!("expected the field as type parent, got {parent:?}")
                }
            },
            node => panic!("expected the type name leaf, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "id")) {
            IsographResolutionNode::SelectionNameWrapper(name) => {
                let SelectionNameWrapperParent::Selection(field) = name.parent else {
                    panic!("expected a field")
                };
                assert!(matches!(
                    set_parent(field.reference()),
                    SelectionSetParent::SelectableDeclaration(_)
                ));
            }
            node => panic!("expected the selection name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_description_resolves_to_its_leaf() {
        let text = "field Query.Foo \"the home route\" { bar }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Description, "\"the home route\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "home")) {
            IsographResolutionNode::Description(description) => {
                assert!(matches!(
                    description.parent,
                    crate::DescriptionParent::SelectableDeclaration(field)
                        if field.inner.name.location == span_of(text, "Foo")
                ));
            }
            node => panic!("expected the description leaf, got {node:?}"),
        }
    }

    #[test]
    fn selection_names_resolve_with_their_ancestry() {
        let text = "field Query.Foo { pet { name } }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pet",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "name",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "name")) {
            IsographResolutionNode::SelectionNameWrapper(name) => {
                let SelectionNameWrapperParent::Selection(field) = name.parent else {
                    panic!("expected a field")
                };
                assert_eq!(field.inner.name.location, span_of(text, "name"));
                let SelectionSetParent::Selection(crate::SelectionBodyParent::Field(object)) =
                    set_parent(field.reference())
                else {
                    panic!("expected a nested-selection parent")
                };
                assert_eq!(object.inner.name.location, span_of(text, "pet"));
                let crate::SelectionItemParent::AliasedSelection(pet) = object.parent.reference()
                else {
                    panic!("expected a selection in a set")
                };
                let SelectionSetParent::SelectableDeclaration(declaration) =
                    pet.parent.parent.parent.reference()
                else {
                    panic!("expected the declaration at the top")
                };
                assert_eq!(declaration.inner.name.location, span_of(text, "Foo"));
            }
            node => panic!("expected the selection name leaf, got {node:?}"),
        }
    }

    #[test]
    fn leftover_positions_resolve_to_the_leftover_token() {
        let text = "field Query.Foo { bar baz }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Content, "baz"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "baz")) {
            IsographResolutionNode::NonBracketToken(_) => {}
            node => panic!("expected the leftover token, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "bar")) {
            IsographResolutionNode::SelectionNameWrapper(_) => {}
            node => panic!("expected the selection name leaf, got {node:?}"),
        }
    }

    #[test]
    fn positions_inside_a_failed_selection_resolve_through_unparsed_items() {
        let text = "field Query.Foo { 42 }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::Number, "42"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "42")) {
            IsographResolutionNode::NonBracketToken(token) => match token.parent {
                ChunkContentItemParent::Unparsed(unparsed) => match unparsed.parent {
                    UnparsedChunkItemsParent::SelectionSet(_) => {}
                    parent => panic!("expected a selection-set parent, got {parent:?}"),
                },
                parent => panic!("expected an unparsed parent, got {parent:?}"),
            },
            node => panic!("expected the token leaf, got {node:?}"),
        }
    }

    #[test]
    fn whitespace_and_separators_inside_a_selection_set_resolve_to_the_set() {
        let text = "field Query.Foo { bar, baz }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "baz",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, ",")) {
            IsographResolutionNode::SelectionSet(_) => {}
            node => panic!("expected the selection set, got {node:?}"),
        }
    }

    #[test]
    fn a_variable_resolves_to_its_name_with_a_usage_parent() {
        let text = "field Query.Foo { bar(x) }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "x",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "x")) {
            IsographResolutionNode::VariableNameWrapper(name) => {
                assert_eq!(
                    name.inner.dereference(),
                    VariableNameWrapper("x".intern().to())
                );
                assert!(matches!(name.parent, VariableNameWrapperParent::Usage(_)));
            }
            node => panic!("expected the name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_definition_name_resolves_to_its_name_with_a_declaration_parent() {
        let text = "field Query.Foo(id: ID) { bar }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "id",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "ID",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "id")) {
            IsographResolutionNode::VariableNameWrapper(name) => {
                assert!(matches!(
                    name.parent,
                    VariableNameWrapperParent::Declaration(_)
                ));
            }
            node => panic!("expected the name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_single_line_description_decodes_escapes() {
        let text = r#""the \u0068ome\nroute""#;
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let description =
            consume_description(stream.cursor()).expect("the fixture is a string description");
        assert_eq!(description.location, span_of(text, text));
        assert_eq!(
            description.item,
            Description("the home\nroute".intern().to())
        );
        assert_eq!(errors, vec![]);
        assert_semantic_tokens(text, &tokens, &[(IsographSemanticToken::Description, text)]);
    }

    #[test]
    fn an_invalid_description_leaves_the_selection_set_available() {
        let text = r#"field Query.page "\uDD1E" { id }"#;
        let parsed = parse_iso_literal(text);
        assert_eq!(
            error_texts(parsed.errors.reference()),
            "This escape sequence does not encode a Unicode scalar value."
                .to_owned()
                .with_span(span_of(text, r"\uDD1E"))
                .wrap_vec()
        );
        let parse = parsed.item.expect("the fixture declares a field");
        let field = as_selectable(parse.reference());
        assert_eq!(field.description, None);
        assert_eq!(selections(selection_set_of(field)).len(), 1);
    }

    #[test]
    fn an_empty_string_is_a_description() {
        let text = "\"\"";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let description =
            consume_description(stream.cursor()).expect("the fixture is a string description");
        assert_eq!(description.location, span_of(text, "\"\""));
        assert_eq!(description.item, Description("".intern().to()));
        assert_semantic_tokens(
            text,
            &tokens,
            &[(IsographSemanticToken::Description, "\"\"")],
        );
    }

    #[test]
    fn a_block_string_description_is_one_token_including_line_breaks() {
        let text = "\"\"\"\n  the home\n  route\n\"\"\"";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 1);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let description = consume_description(stream.cursor())
            .expect("the fixture is a block-string description");
        assert_eq!(
            description.location,
            span_of(text, "\"\"\"\n  the home\n  route\n\"\"\"")
        );
        assert_eq!(
            description.item,
            Description("the home\nroute".intern().to())
        );
        assert_eq!(errors, vec![]);
        assert_semantic_tokens(
            text,
            &tokens,
            &[(
                IsographSemanticToken::Description,
                "\"\"\"\n  the home\n  route\n\"\"\"",
            )],
        );
    }

    #[test]
    fn a_block_string_with_line_breaks_does_not_split_the_chunk() {
        let text = "Foo \"\"\"\n  the home\n  route\n\"\"\" Bar";
        let tree = chunked(text);
        assert_eq!(tree.item.0.len(), 3);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(
            cursor
                .consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                )
                .map(|token| token.location),
            span_of(text, "Foo").wrap_some(),
        );
        let description =
            consume_description(cursor).expect("the fixture carries a block-string description");
        assert_eq!(
            description.location,
            span_of(text, "\"\"\"\n  the home\n  route\n\"\"\"")
        );
        assert_eq!(
            cursor
                .consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                )
                .map(|token| token.location),
            span_of(text, "Bar").wrap_some(),
        );
        assert_semantic_tokens(
            text,
            &tokens,
            &[
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "Foo",
                ),
                (
                    IsographSemanticToken::Description,
                    "\"\"\"\n  the home\n  route\n\"\"\"",
                ),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "Bar",
                ),
            ],
        );
    }

    #[test]
    fn a_description_does_not_consume_the_following_item() {
        let text = "\"hi\" Foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        let description =
            consume_description(cursor).expect("the fixture starts with a description");
        assert_eq!(description.location, span_of(text, "\"hi\""));
        assert_eq!(
            cursor
                .consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                )
                .map(|token| token.location),
            span_of(text, "Foo").wrap_some(),
        );
        assert_semantic_tokens(
            text,
            &tokens,
            &[
                (IsographSemanticToken::Description, "\"hi\""),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "Foo",
                ),
            ],
        );
    }

    #[test]
    fn a_non_string_is_not_a_description() {
        let text = "Foo";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(consume_description(stream.cursor()), None);
        }
        assert_semantic_tokens(text, &tokens, &[]);
        assert_eq!(errors, vec![]);
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(consume_description(cursor), None);
        assert_eq!(
            cursor
                .consume_token_if(
                    NonBracketTokenKind::Identifier,
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference)
                )
                .map(|token| token.location),
            span_of(text, "Foo").wrap_some(),
        );
        assert_semantic_tokens(
            text,
            &tokens,
            &[(
                IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                "Foo",
            )],
        );
    }

    #[test]
    fn a_brace_group_is_not_a_description() {
        let text = "{ bar }";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(consume_description(stream.cursor()), None);
        }
        assert_semantic_tokens(text, &tokens, &[]);
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(consume_description(cursor), None);
        assert_eq!(
            cursor
                .consume_group_if(GroupKind::Brace, |_, _| ())
                .map(|group| group.location),
            span_of(text, "{ bar }").wrap_some(),
        );
        assert_semantic_tokens(
            text,
            &tokens,
            &[
                (IsographSemanticToken::Brace, "{"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
    }

    #[test]
    fn an_unterminated_string_is_not_a_description() {
        let text = "\"unterminated";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        {
            let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
            assert_eq!(consume_description(stream.cursor()), None);
        }
        assert_semantic_tokens(text, &tokens, &[]);
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let cursor = stream.cursor();
        assert_eq!(consume_description(cursor), None);
        assert_eq!(
            cursor
                .consume_token_if(
                    NonBracketTokenKind::ErrorUnterminatedString,
                    IsographSemanticToken::Error
                )
                .map(|token| token.location),
            span_of(text, "\"unterminated").wrap_some(),
        );
        assert_semantic_tokens(
            text,
            &tokens,
            &[(IsographSemanticToken::Error, "\"unterminated")],
        );
    }

    #[test]
    fn an_empty_block_string_is_a_description() {
        let text = "\"\"\"\"\"\"";
        let tree = chunked(text);
        let mut tokens = Vec::new();
        let mut errors = Vec::new();
        let mut stream = stream_of(tree.reference(), text, &mut tokens, &mut errors);
        let description = consume_description(stream.cursor())
            .expect("the fixture is a block-string description");
        assert_eq!(description.location, span_of(text, "\"\"\"\"\"\""));
        assert_eq!(description.item, Description("".intern().to()));
        assert_semantic_tokens(
            text,
            &tokens,
            &[(IsographSemanticToken::Description, "\"\"\"\"\"\"")],
        );
    }

    #[test]
    fn a_multi_line_variable_list_parses_in_the_demo_style() {
        let text = "field Query.PetCheckinListRoute(\n  id: ID\n) {\n  pets\n}";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "PetCheckinListRoute",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "id",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "ID",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "pets",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let variables = variables_of(parse.reference());
        assert_eq!(variables.item.0.len(), 1);
        let declared = as_declared(variables.item.0[0].item.reference());
        assert_eq!(declared.name.item, VariableNameWrapper("id".intern().to()));
        assert_eq!(declared.name.location, span_of(text, "id"));
        assert_eq!(
            declared.type_.item.name.item,
            EntityNameWrapper("ID".intern().to())
        );
        assert_eq!(declared.type_.location, span_of(text, "ID"));
    }

    #[test]
    fn each_malformed_variable_declaration_degrades_alone() {
        let text = "field Query.Foo(a Int, b: , 42: ID, c: Float) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "a",
                ),
                (IsographSemanticToken::Content, "Int"),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "b",
                ),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Number, "42"),
                (IsographSemanticToken::Content, ":"),
                (IsographSemanticToken::Content, "ID"),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "c",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Float",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let variables = variables_of(parse.reference());
        assert_eq!(variables.item.0.len(), 4);
        assert!(variables.item.0[0].item.is_err());
        assert!(variables.item.0[1].item.is_err());
        assert!(variables.item.0[2].item.is_err());
        as_declared(variables.item.0[3].item.reference());
        assert_eq!(errors.len(), 3);
        assert_eq!(errors[0].location, span_of(text, "Int"));
        assert_eq!(
            errors[1].item,
            expected(Expectation::TypeAnnotation, Found::EndOfChunk)
        );
        assert_eq!(errors[2].location, span_of(text, "42"));
    }

    #[test]
    fn type_names_resolve_through_their_annotation_ancestry() {
        let text = "field Query.Foo(pets: Pet) { bar }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "pets",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "Pet")) {
            IsographResolutionNode::EntityNameWrapper(name) => match name.parent {
                EntityNameWrapperParent::TypeAnnotation(annotation) => {
                    let crate::TypeAnnotationParent::VariableDeclaration(variable) =
                        annotation.parent
                    else {
                        panic!("the fixture declares the type of a variable");
                    };
                    assert_eq!(variable.inner.name.location, span_of(text, "pets"));
                }
                parent @ EntityNameWrapperParent::EntityDeclaration(_) => {
                    panic!("expected the declared variable, got {parent:?}")
                }
            },
            node => panic!("expected the type name leaf, got {node:?}"),
        }
        match parse.resolve((), span_of(text, "pets")) {
            IsographResolutionNode::VariableNameWrapper(name) => {
                assert!(matches!(
                    name.parent,
                    VariableNameWrapperParent::Declaration(_)
                ));
            }
            node => panic!("expected the variable name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_non_null_or_list_type_is_a_parse_error() {
        let text = "field Query.Foo(a: Int!, b: [Int]) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "a",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Error, "!"),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "b",
                ),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Bracket, "["),
                (IsographSemanticToken::Content, "Int"),
                (IsographSemanticToken::Bracket, "]"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(
            errors
                .into_iter()
                .map(|error| (error.item, error.location))
                .collect::<Vec<_>>(),
            vec![
                (
                    "Expected a quoted description, a comma, a line break, or ')', found error.".to_owned(),
                    span_of(text, "!")
                ),
                (
                    "Expected a type, like 'Number' or 'Option<Cursor>', found a group opened by '['.".to_owned(),
                    span_of(text, "[Int]")
                ),
            ]
        );
        assert!(as_selectable(parse.reference()).selection_set.is_some());
    }

    #[test]
    fn an_empty_variable_list_is_some_and_empty() {
        let text = "field Query.Foo() { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let variables = as_selectable(parse.reference())
            .variable_definitions
            .as_ref()
            .expect("() is a present list");
        assert_eq!(variables.item.0.len(), 0);
        assert!(as_selectable(parse.reference()).selection_set.is_some());
    }

    #[test]
    fn a_to_without_a_selection_set_parses() {
        let text = "field Query.Foo to Pet";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert_eq!(
            declaration
                .target_type
                .as_ref()
                .expect("the fixture writes to Pet")
                .as_ref()
                .expect("the fixture has a valid target")
                .location,
            span_of(text, "Pet")
        );
        assert_eq!(declaration.selection_set, None);
    }

    #[test]
    fn a_directive_without_vars_or_to_parses() {
        let text = "field Query.Foo @component { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let field = as_selectable(parse.reference());
        assert!(field.variable_definitions.is_none());
        assert_eq!(field.target_type, None);
        assert_eq!(
            field
                .directive_set
                .as_ref()
                .expect("the fixture carries a directive")
                .location,
            span_of(text, "@component")
        );
    }

    #[test]
    fn a_full_header_includes_directives() {
        let text = "field Pet.Owner(limit: Int) to Person @updatable \"the owner\" { name }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Pet",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Owner",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "limit",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Person",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "updatable"),
                (IsographSemanticToken::Description, "\"the owner\""),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "name",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert!(declaration.variable_definitions.is_some());
        assert!(declaration.target_type.is_some());
        assert!(declaration.directive_set.is_some());
        assert!(declaration.description.is_some());
        assert!(declaration.selection_set.is_some());
    }

    #[test]
    fn two_directives_on_a_field_stay_in_one_list() {
        let text = "field Query.Foo @a @b { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "a"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "b"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let directives = as_selectable(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture carries directives");
        assert_eq!(directives.item.0.len(), 2);
        assert_eq!(directives.location, span_of(text, "@a @b"));
    }

    #[test]
    fn two_directives_on_a_loadable_stay_in_one_list() {
        let text = "fn() => foo @a @b";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "a"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "b"),
            ],
        );
        assert_eq!(errors, vec![]);
        let directives = loaded_selection(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture carries directives");
        assert_eq!(directives.item.0.len(), 2);
    }

    #[test]
    fn a_directive_after_the_description_is_leftover() {
        let text = "field Query.Foo \"x\" @component { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Description, "\"x\""),
                (IsographSemanticToken::Content, "@"),
                (IsographSemanticToken::Content, "component"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        let declaration = as_selectable(parse.reference());
        assert!(declaration.description.is_some());
        assert_eq!(declaration.directive_set, None);
        assert_eq!(
            errors[0],
            expected(EndOfDeclaration, Found::Token(At)).with_span(span_of(text, "@")),
        );
    }

    #[test]
    fn a_to_after_a_directive_is_leftover() {
        let text = "field Query.Foo @component to Pet { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (IsographSemanticToken::Content, "to"),
                (IsographSemanticToken::Content, "Pet"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        let declaration = as_selectable(parse.reference());
        assert!(declaration.directive_set.is_some());
        assert_eq!(declaration.target_type, None);
        assert_eq!(
            errors[0],
            description_or(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "to")),
        );
    }

    #[test]
    fn a_dollar_in_a_definition_is_an_error_at_the_dollar() {
        let text = "field Query.Foo($a: Int) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Error, "$"),
                (IsographSemanticToken::Content, "a"),
                (IsographSemanticToken::Content, ":"),
                (IsographSemanticToken::Content, "Int"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert!(variables_of(parse.reference()).item.0[0].item.is_err());
        assert_eq!(
            errors
                .into_iter()
                .map(|error| (error.item, error.location))
                .collect::<Vec<_>>(),
            (
                "Expected a variable declaration, like 'id: ID', found error.".to_owned(),
                span_of(text, "$")
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_definition_named_true_parses() {
        let text = "field Query.Foo(true: Int) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "true",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_declared(variables_of(parse.reference()).item.0[0].item.reference())
                .name
                .item,
            VariableNameWrapper("true".intern().to())
        );
    }

    #[test]
    fn an_equals_after_a_type_is_the_leftover_of_that_variable_alone() {
        let text = "field Query.Foo(a: Int = 1, b: Int) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "a",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Error, "="),
                (IsographSemanticToken::Number, "1"),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "b",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Int",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(
            errors
                .into_iter()
                .map(|error| (error.item, error.location))
                .collect::<Vec<_>>(),
            (
                "Expected a quoted description, a comma, a line break, or ')', found error."
                    .to_owned(),
                span_of(text, "=")
            )
                .wrap_vec()
        );
        let variables = variables_of(parse.reference());
        let first = variables.item.0[0]
            .item
            .as_ref()
            .expect("the fixture's first definition parses");
        assert_eq!(
            first.item.item.name.item,
            VariableNameWrapper("a".intern().to())
        );
        assert_eq!(
            first.extra.as_ref().map(|extra| extra.location),
            span_of(text, "= 1").wrap_some()
        );
        assert_eq!(
            as_declared(variables.item.0[1].item.reference()).name.item,
            VariableNameWrapper("b".intern().to())
        );
    }

    #[test]
    fn an_alias_without_a_name_fails_that_selection() {
        let text = "field Query.Foo { b: }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "b",
                ),
                (IsographSemanticToken::Colon, ":"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let items = selections(selection_set_of(as_selectable(parse.reference())));
        assert!(items[0].item.is_err());
        let colon_end = span_of(text, ":").end;
        assert!(errors.iter().any(|error| {
            error.item
                == expected(
                    Expectation::OneOf(&[
                        Expectation::Token(Identifier),
                        Expectation::SelectionSet,
                    ]),
                    Found::EndOfChunk,
                )
                && error.location == Span::new(colon_end, colon_end)
        }));
    }

    #[test]
    fn to_as_a_selectable_name_is_the_name() {
        let text = "field Query.to { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "to",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_selectable(parse.reference()).name.location,
            span_of(text, "to")
        );
        assert_eq!(as_selectable(parse.reference()).target_type, None);
    }

    #[test]
    fn to_as_a_target_type_name_parses() {
        let text = "field Query.Foo to to { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Keyword, "to"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "to",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_selectable(parse.reference()).name.location,
            span_of(text, "Foo")
        );
        assert_eq!(
            as_selectable(parse.reference())
                .target_type
                .as_ref()
                .and_then(|target| target.as_ref().ok())
                .map(|target| target.item.name.item),
            EntityNameWrapper("to".intern().to()).wrap_some()
        );
    }

    #[test]
    fn uppercase_to_is_not_the_keyword() {
        let text = "field Query.Foo TO Pet { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Content, "TO"),
                (IsographSemanticToken::Content, "Pet"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        as_selectable(parse.reference());
        assert_eq!(as_selectable(parse.reference()).target_type, None);
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "TO"))
                .wrap_vec(),
        );
    }

    #[test]
    fn true_and_false_as_selection_names_are_selections() {
        for name in ["true", "false"] {
            let text = format!("field Query.Foo {{ {name} }}");
            let (parse, errors) = parsed(
                text.reference(),
                &[
                    (IsographSemanticToken::Keyword, "field"),
                    (
                        IsographSemanticToken::Type(DeclarationOrReference::Reference),
                        "Query",
                    ),
                    (IsographSemanticToken::Period, "."),
                    (
                        IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                        "Foo",
                    ),
                    (IsographSemanticToken::Brace, "{"),
                    (
                        IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                        name,
                    ),
                    (IsographSemanticToken::Brace, "}"),
                ],
            );
            assert_eq!(errors, vec![], "for literal {text:?}");
            assert_eq!(
                as_selection(
                    selections(selection_set_of(as_selectable(parse.reference())))[0]
                        .item
                        .reference()
                )
                .name
                .item,
                SelectionNameWrapper(name.intern().to()),
                "for literal {text:?}",
            );
        }
    }

    #[test]
    fn a_directive_with_empty_arguments_parses() {
        let text = "field Query.Foo { bar @loadable() }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let arguments = as_selection(
            selections(selection_set_of(as_selectable(parse.reference())))[0]
                .item
                .reference(),
        )
        .directive_set
        .as_ref()
        .expect("the fixture selects with a directive")
        .item
        .0
        .first()
        .as_ref()
        .expect("the fixture names the directive")
        .item
        .arguments
        .as_ref()
        .expect("() is a present list");
        assert_eq!(arguments.item.0.len(), 0);
    }

    #[test]
    fn a_selection_with_alias_arguments_directives_and_a_nested_set_parses() {
        let text = "field Query.Foo { a: bar(id) @loadable { baz } }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "a",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Reference),
                    "id",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "loadable"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "baz",
                ),
                (IsographSemanticToken::Brace, "}"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let slot = selections(selection_set_of(as_selectable(parse.reference())))[0]
            .item
            .reference();
        let selection = as_selection(slot);
        assert!(as_parsed(slot).item.item.reader_alias.is_some());
        assert!(selection.arguments.is_some());
        assert!(selection.directive_set.is_some());
        assert!(selection.selection_set.is_some());
    }

    #[test]
    fn field_directive_names_resolve_through_the_declaration() {
        let text = "field Query.Foo @component { bar }";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        match parse.resolve((), span_of(text, "component")) {
            IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
                match name.parent.parent.parent {
                    IsographFieldDirectiveListParent::SelectableDeclaration(_) => {}
                    parent => panic!("expected a field directive list, got {parent:?}"),
                }
            }
            node => panic!("expected the directive name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_field_with_only_variables_parses() {
        let text = "field Query.Foo(id: ID)";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Parenthesis, "("),
                (
                    IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                    "id",
                ),
                (IsographSemanticToken::Colon, ":"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "ID",
                ),
                (IsographSemanticToken::Parenthesis, ")"),
            ],
        );
        assert_eq!(errors, vec![]);
        let declaration = as_selectable(parse.reference());
        assert_eq!(variables_of(parse.reference()).item.0.len(), 1);
        assert_eq!(declaration.selection_set, None);
    }

    #[test]
    fn to_as_a_parent_type_name_is_the_parent() {
        let text = "field to.Foo { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "to",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        assert_eq!(
            as_selectable(parse.reference()).parent_name().item,
            EntityNameWrapper("to".intern().to())
        );
        assert_eq!(
            as_selectable(parse.reference()).parent_type.location,
            span_of(text, "to")
        );
        assert_eq!(as_selectable(parse.reference()).target_type, None);
    }

    #[test]
    fn uppercase_field_is_not_the_keyword() {
        let text = "FIELD Query.Foo { bar }";
        assert_no_declaration(
            text,
            expected(DECLARATION_KEYWORD, Found::Token(Identifier)),
            span_of(text, "FIELD"),
            &[
                (IsographSemanticToken::Keyword, "FIELD"),
                (IsographSemanticToken::Content, "Query"),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "Foo"),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "bar"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
    }

    #[test]
    fn at_without_a_name_keeps_the_selection() {
        let text = "field Query.Foo { bar @ }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        let items = selections(selection_set_of(as_selectable(parse.reference())));
        assert_eq!(items.len(), 1);
        let directives = as_selection(items[0].item.reference())
            .directive_set
            .as_ref()
            .expect("the fixture writes @");
        assert!(directives.item.0.first().is_err());
        let at_end = span_of(text, "@").end;
        assert!(errors.iter().any(|error| {
            error.item == expected(token(Identifier), Found::EndOfChunk)
                && error.location == Span::new(at_end, at_end)
        }));
    }

    #[test]
    fn a_loadable_directive_with_arguments_parses() {
        let text = "fn() => foo @lazyLoad(1)";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "lazyLoad"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Parenthesis, ")"),
            ],
        );
        assert_eq!(errors, vec![]);
        let arguments = loaded_selection(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture carries a directive")
            .item
            .0
            .first()
            .as_ref()
            .expect("the fixture names the directive")
            .item
            .arguments
            .as_ref()
            .expect("the fixture passes arguments");
        assert_eq!(arguments.item.0.len(), 1);
        assert_eq!(arguments.location, span_of(text, "(1)"));
    }

    #[test]
    fn a_field_directive_with_arguments_parses() {
        let text = "field Query.Foo @component(1) { bar }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "field"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Reference),
                    "Query",
                ),
                (IsographSemanticToken::Period, "."),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Declaration),
                    "Foo",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "component"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Number, "1"),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Brace, "{"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "bar",
                ),
                (IsographSemanticToken::Brace, "}"),
            ],
        );
        assert_eq!(errors, vec![]);
        let arguments = as_selectable(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture carries a directive")
            .item
            .0
            .first()
            .as_ref()
            .expect("the fixture names the directive")
            .item
            .arguments
            .as_ref()
            .expect("the fixture passes arguments");
        assert_eq!(arguments.item.0.len(), 1);
        assert_eq!(arguments.location, span_of(text, "(1)"));
    }

    fn resolved_name(text: &str, span: Span) -> Option<String> {
        resolve_offset(parse_iso_literal(text).reference(), span).map(|node| node.to_string())
    }

    #[test]
    fn a_walk_starts_at_the_root_and_keeps_nodes_with_equal_spans() {
        let text = "field Root.page { user { name } }";
        let mut names = Vec::new();
        let mut root = None;
        parse_iso_literal(text).for_each_path(|path| {
            root.get_or_insert_with(|| path.item.to_string());
            if path.location == span_of(text, "name") {
                names.push(path.item.to_string());
            }
        });
        assert_eq!(root.as_deref(), "IsoLiteralSlot".wrap_some());
        assert_eq!(
            names,
            [
                "SelectionSlot",
                "AliasedSelection",
                "Selection",
                "SelectionNameWrapper"
            ]
        );
    }

    #[test]
    fn a_nested_walk_borrows_its_parent_and_returns_to_the_outer_set() {
        use resolve_position::PathLink;

        let text = "field Root.page { user { name }, second }";
        let mut names = Vec::new();
        parse_iso_literal(text).for_each_path(|path| {
            if let IsographResolutionNode::SelectionNameWrapper(name) = path.item
                && let SelectionNameWrapperParent::Selection(field) = name.parent
            {
                let owner = match set_parent(field.reference()) {
                    SelectionSetParent::SelectableDeclaration(declaration) => {
                        declaration.inner.name.location
                    }
                    SelectionSetParent::Selection(crate::SelectionBodyParent::Field(
                        PathLink::Borrowed(parent),
                    )) => parent.inner.name.location,
                    other => panic!("unexpected parent {other:?}"),
                };
                names.push((
                    &text[path.location.as_usize_range()],
                    &text[owner.as_usize_range()],
                ));
            }
        });
        assert_eq!(
            names,
            [("user", "page"), ("name", "user"), ("second", "page")]
        );
    }

    #[test]
    fn a_walk_keeps_unparsed_input_and_continues_into_later_siblings() {
        let text = "field Root.page { a extra, 1, b }";
        let mut items = Vec::new();
        parse_iso_literal(text).for_each_path(|path| {
            if matches!(
                path.item,
                IsographResolutionNode::UnparsedChunkItems(_)
                    | IsographResolutionNode::SelectionNameWrapper(_)
            ) {
                items.push(&text[path.location.as_usize_range()]);
            }
        });
        assert_eq!(items, ["a", "extra", "1", "b"]);
    }

    #[test]
    fn a_failed_literal_walk_starts_with_the_recovered_span() {
        let text = "unknown";
        let mut items = Vec::new();
        parse_iso_literal(text)
            .for_each_path(|path| items.push((path.item.to_string(), path.location)));
        let span = span_of(text, text);
        assert_eq!(
            items,
            [
                ("UnparsedChunkItems".to_owned(), span),
                ("NonBracketToken".to_owned(), span)
            ]
        );
    }

    #[test]
    fn an_empty_literal_has_no_paths() {
        parse_iso_literal(" ").for_each_path(|_| panic!("unexpected root"));
    }

    #[test]
    fn resolve_offset_of_a_loadable() {
        let text = "fn() => HomeRoute";
        assert_eq!(
            resolved_name(text, span_of(text, "HomeRoute")),
            "SelectionNameWrapper".to_owned().wrap_some()
        );
        assert_eq!(
            resolved_name(text, span_of(text, "fn")),
            "LoadableKeyword".to_owned().wrap_some()
        );
    }

    #[test]
    fn resolve_offset_of_a_selection_name() {
        let text = "field Query.x{id}";
        assert_eq!(
            resolved_name(text, span_of(text, "id")),
            "SelectionNameWrapper".to_owned().wrap_some()
        );
    }

    #[test]
    fn resolve_offset_of_an_empty_or_whitespace_only_literal_is_none() {
        assert_eq!(resolved_name("", Span::new(0, 0)), None);
        assert_eq!(resolved_name("  ", Span::new(0, 1)), None);
    }

    #[test]
    fn resolve_offset_of_an_unknown_keyword_is_the_unparsed_tokens() {
        let text = "fieldd Query.foo";
        assert_eq!(
            resolved_name(text, span_of(text, "fieldd")),
            "UnparsedChunkItems".to_owned().wrap_some()
        );
        assert_eq!(
            resolved_name(text, span_of(text, "Query")),
            "NonBracketToken".to_owned().wrap_some()
        );
    }

    fn as_entity(parse: &WithSpan<IsoLiteralParse>) -> &EntityDeclaration {
        match parsed_item(parse) {
            IsoLiteralItem::Entity(declaration) => declaration,
            item => panic!("expected an entity declaration, got {item:?}"),
        }
    }

    const ENTITY_PET_TOKENS: &[(IsographSemanticToken, &str)] = &[
        (IsographSemanticToken::Keyword, "entity"),
        (
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
            "Pet",
        ),
    ];

    #[test]
    fn an_entity_declaration_parses_with_tight_spans() {
        let text = "entity Pet";
        let (parse, errors) = parsed(text, ENTITY_PET_TOKENS);
        let declaration = as_entity(parse.reference());
        assert_eq!(
            declaration.name.item,
            EntityNameWrapper("Pet".intern().to())
        );
        assert_eq!(declaration.name.location, span_of(text, "Pet"));
        assert_eq!(declaration.directive_set, None);
        assert_eq!(first_slot(parse.reference()).extra, None);
        assert_eq!(errors, vec![]);
        assert_eq!(parse.location, Span::from_usize(0, text.len()));
    }

    #[test]
    fn entity_surrounding_line_breaks_and_interior_spaces_are_insignificant() {
        for text in [
            "\n  entity Pet\n",
            "\n\nentity Pet",
            "entity    Pet",
            "entity Pet\n\n",
        ] {
            let (parse, errors) = parsed(text, ENTITY_PET_TOKENS);
            assert_eq!(
                as_entity(parse.reference()).name.location,
                span_of(text, "Pet"),
                "for literal {text:?}"
            );
            assert_eq!(
                first_slot(parse.reference()).extra,
                None,
                "for literal {text:?}"
            );
            assert_eq!(errors, vec![], "for literal {text:?}");
        }
    }

    #[test]
    fn an_entity_may_be_named_entity() {
        let text = "entity entity";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "entity",
                ),
            ],
        );
        let declaration = as_entity(parse.reference());
        assert_eq!(
            declaration.name.item,
            EntityNameWrapper("entity".intern().to())
        );
        assert_eq!(declaration.name.location, Span::new(7, 13));
        assert_eq!(errors, vec![]);
    }

    #[test]
    fn a_bare_entity_expects_an_identifier_at_the_end() {
        let text = "entity";
        let keyword_end = span_of(text, "entity").end;
        assert_no_declaration(
            text,
            expected(token(Identifier), Found::EndOfChunk),
            Span::new(keyword_end, keyword_end),
            &[(IsographSemanticToken::Keyword, "entity")],
        );
        let (unparsed, _) =
            unparsed_declaration(text, &[(IsographSemanticToken::Keyword, "entity")]);
        assert_eq!(tokens_span(unparsed.reference()), span_of(text, "entity"));
    }

    #[test]
    fn entity_name_on_the_next_line_fails_at_the_line_break() {
        let text = "entity\nPet";
        let keyword_end = span_of(text, "entity").end;
        let (unparsed, errors) = unparsed_declaration(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (IsographSemanticToken::Content, "Pet"),
            ],
        );
        assert_eq!(
            errors,
            expected(token(Identifier), Found::Token(LineBreak))
                .with_span(Span::new(keyword_end, keyword_end + 1))
                .wrap_vec(),
        );
        assert_eq!(
            tokens_span(unparsed.reference()),
            Span::new(keyword_end, text.len() as u32),
        );
    }

    #[test]
    fn a_non_identifier_entity_name_fails_at_that_token() {
        let text = "entity $Pet";
        let (unparsed, errors) = unparsed_declaration(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (IsographSemanticToken::Error, "$"),
                (IsographSemanticToken::Content, "Pet"),
            ],
        );
        assert_eq!(
            errors,
            expected(token(Identifier), Found::Token(NonBracketTokenKind::Error))
                .with_span(span_of(text, "$"))
                .wrap_vec(),
        );
        assert_eq!(tokens_span(unparsed.reference()), span_of(text, "$Pet"),);
    }

    #[test]
    fn a_token_after_an_entity_is_leftover() {
        let text = "entity Pet extra";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::Content, "extra"),
            ],
        );
        assert_eq!(
            as_entity(parse.reference()).name.location,
            span_of(text, "Pet")
        );
        assert_eq!(
            first_slot(parse.reference())
                .extra
                .as_ref()
                .expect("extra is leftover")
                .location,
            span_of(text, "extra"),
        );
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "extra"))
                .wrap_vec(),
        );
    }

    #[test]
    fn an_entity_directive_parses() {
        let text = "entity Pet @bar";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "bar"),
            ],
        );
        assert_eq!(errors, vec![]);
        let directives = as_entity(parse.reference())
            .directive_set
            .as_ref()
            .expect("the fixture writes a directive list");
        assert_eq!(
            directives
                .item
                .0
                .iter()
                .map(|directive| {
                    let directive = directive.as_ref().expect("the fixture names the directive");
                    (directive.item.name.item, directive.location)
                })
                .collect::<Vec<_>>(),
            (
                IsographDirectiveNameWrapper("bar".intern().to()),
                span_of(text, "@bar")
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_token_after_an_entity_directive_is_leftover() {
        let text = "entity Pet @bar extra";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "bar"),
                (IsographSemanticToken::Content, "extra"),
            ],
        );
        assert_eq!(
            as_entity(parse.reference())
                .directive_set
                .as_ref()
                .expect("the directive list is kept")
                .location,
            span_of(text, "@bar")
        );
        assert_eq!(
            first_slot(parse.reference())
                .extra
                .as_ref()
                .expect("extra is leftover")
                .location,
            span_of(text, "extra"),
        );
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Identifier))
                .with_span(span_of(text, "extra"))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_position_on_an_entity_directive_name_resolves_to_the_directive_name() {
        let text = "entity Pet @bar";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::At, "@"),
                (IsographSemanticToken::DirectiveName, "bar"),
            ],
        );
        match parse.resolve((), span_of(text, "bar")) {
            IsographResolutionNode::IsographDirectiveNameWrapper(name) => {
                match name.parent.parent.parent {
                    IsographFieldDirectiveListParent::EntityDeclaration(_) => {}
                    parent => panic!("expected an entity directive list, got {parent:?}"),
                }
            }
            node => panic!("expected the directive name leaf, got {node:?}"),
        }
    }

    #[test]
    fn a_dot_after_an_entity_is_leftover_at_the_dot() {
        let text = "entity Pet.foo";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::Content, "."),
                (IsographSemanticToken::Content, "foo"),
            ],
        );
        assert_eq!(
            as_entity(parse.reference()).name.location,
            span_of(text, "Pet")
        );
        assert_eq!(
            first_slot(parse.reference())
                .extra
                .as_ref()
                .expect(".foo is leftover")
                .location,
            span_of(text, ".foo"),
        );
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Period))
                .with_span(span_of(text, "."))
                .wrap_vec(),
        );
    }

    #[test]
    fn a_selection_set_after_an_entity_is_leftover_at_the_group() {
        let text = "entity Pet { id }";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::Bracket, "{"),
                (IsographSemanticToken::Content, "id"),
                (IsographSemanticToken::Bracket, "}"),
            ],
        );
        as_entity(parse.reference());
        assert_eq!(
            first_slot(parse.reference())
                .extra
                .as_ref()
                .expect("the group is leftover")
                .location,
            span_of(text, "{ id }"),
        );
        assert_eq!(
            errors,
            description_or(
                EndOfDeclaration,
                Found::Group(OpenBracket(BracketKind::Brace))
            )
            .with_span(span_of(text, "{ id }"))
            .wrap_vec(),
        );
    }

    #[test]
    fn a_trailing_comma_after_an_entity_is_extra() {
        let text = "entity Pet,";
        let (parse, errors) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::Content, ","),
            ],
        );
        as_entity(parse.reference());
        assert_eq!(
            errors,
            description_or(EndOfDeclaration, Found::Token(Comma))
                .with_span(span_of(text, ","))
                .wrap_vec(),
        );
    }

    #[test]
    fn uppercase_entity_is_not_the_keyword() {
        let text = "ENTITY Pet";
        assert_no_declaration(
            text,
            expected(DECLARATION_KEYWORD, Found::Token(Identifier)),
            span_of(text, "ENTITY"),
            &[
                (IsographSemanticToken::Keyword, "ENTITY"),
                (IsographSemanticToken::Content, "Pet"),
            ],
        );
    }

    #[test]
    fn the_entity_name_resolves_to_its_leaf_and_the_rest_to_the_declaration() {
        let text = "entity Pet";
        let (parse, _) = parsed(text, ENTITY_PET_TOKENS);
        match parse.resolve((), span_of(text, "Pet")) {
            IsographResolutionNode::EntityNameWrapper(name) => {
                assert_eq!(
                    name.inner.dereference(),
                    EntityNameWrapper("Pet".intern().to())
                );
                match name.parent {
                    EntityNameWrapperParent::EntityDeclaration(declaration) => {
                        assert_eq!(declaration.inner.name.location, span_of(text, "Pet"));
                    }
                    parent @ EntityNameWrapperParent::TypeAnnotation(_) => {
                        panic!("expected an entity declaration parent, got {parent:?}")
                    }
                }
            }
            node => panic!("expected the entity name leaf, got {node:?}"),
        }
        for span in [
            span_of(text, "entity"),
            Span::new(span_of(text, "entity").end, span_of(text, "Pet").start),
        ] {
            match parse.resolve((), span) {
                IsographResolutionNode::EntityDeclaration(declaration) => {
                    assert_eq!(declaration.inner.name.location, span_of(text, "Pet"));
                }
                node => panic!("expected the declaration leaf at {span}, got {node:?}"),
            }
        }
    }

    #[test]
    fn leading_whitespace_resolves_to_the_slot_and_a_trailing_line_break_to_the_entity() {
        let text = "\n  entity Pet\n";
        let (parse, _) = parsed(text, ENTITY_PET_TOKENS);
        for span in [Span::new(0, 1), Span::new(1, 2)] {
            match parse.resolve((), span) {
                IsographResolutionNode::IsoLiteralSlot(_) => {}
                node => panic!("expected IsoLiteralSlot at {span}, got {node:?}"),
            }
        }
        let trailing = Span::from_usize(text.len() - 1, text.len());
        match parse.resolve((), trailing) {
            IsographResolutionNode::EntityDeclaration(_) => {}
            node => panic!("expected the declaration at {trailing}, got {node:?}"),
        }
        let loadable = "\n  fn() => foo\n";
        let (parse, _) = parsed(
            loadable,
            &[
                (IsographSemanticToken::Keyword, "fn"),
                (IsographSemanticToken::Parenthesis, "("),
                (IsographSemanticToken::Parenthesis, ")"),
                (IsographSemanticToken::Arrow, "=>"),
                (
                    IsographSemanticToken::FieldName(DeclarationOrReference::Reference),
                    "foo",
                ),
            ],
        );
        let trailing = Span::from_usize(loadable.len() - 1, loadable.len());
        match parse.resolve((), trailing) {
            IsographResolutionNode::LoadableDeclaration(_) => {}
            node => panic!("expected the declaration at {trailing}, got {node:?}"),
        }
    }

    #[test]
    fn leftover_after_an_entity_resolves_to_the_leftover_token() {
        let text = "entity Pet extra";
        let (parse, _) = parsed(
            text,
            &[
                (IsographSemanticToken::Keyword, "entity"),
                (
                    IsographSemanticToken::Type(DeclarationOrReference::Declaration),
                    "Pet",
                ),
                (IsographSemanticToken::Content, "extra"),
            ],
        );
        match parse.resolve((), span_of(text, "extra")) {
            IsographResolutionNode::NonBracketToken(_) => {}
            node => panic!("expected the leftover token, got {node:?}"),
        }
        let gap = Span::new(span_of(text, "Pet").end, span_of(text, "extra").start);
        match parse.resolve((), gap) {
            IsographResolutionNode::IsoLiteralSlot(path) => {
                assert!(path.inner.extra.is_some());
            }
            node => panic!("expected IsoLiteralSlot, got {node:?}"),
        }
    }

    #[test]
    fn resolve_offset_of_entity_keyword_and_name() {
        let text = "entity Pet";
        assert_eq!(
            resolved_name(text, span_of(text, "entity")),
            "EntityDeclaration".to_owned().wrap_some()
        );
        assert_eq!(
            resolved_name(text, span_of(text, "Pet")),
            "EntityNameWrapper".to_owned().wrap_some()
        );
    }
}
