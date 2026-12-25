use common_lang_types::{Diagnostic, LiteralSpan};
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::chunk_stream::ItemCursor;
use crate::{
    ArgumentList, EntityDeclarationPath, Expectation, IsographResolutionNode,
    IsographSemanticToken, NonBracketTokenKind, RecordKeyDeclarationPath,
    SelectableDeclarationPath, SelectionPath, VariableDeclarationPath, VariantDeclarationPath,
    consume_argument_list,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsographFieldDirectiveListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct IsographFieldDirectiveList(
    #[resolve_field(ok)] pub NonEmpty<Result<WithSpan<IsographFieldDirective>, ()>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsographFieldDirectiveListPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct IsographFieldDirective {
    #[resolve_field]
    pub name: WithSpan<IsographDirectiveNameWrapper>,
    #[resolve_field]
    #[parent_variant(IsographFieldDirective)]
    pub arguments: Option<WithSpan<ArgumentList>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsographFieldDirectivePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct IsographDirectiveNameWrapper(pub common_lang_types::IsographDirectiveName);

#[derive(Debug)]
pub enum IsographFieldDirectiveListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Selection(SelectionPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    VariantDeclaration(VariantDeclarationPath<'a>),
    VariantSelection(crate::VariantSelectionPath<'a>),
}

pub type IsographFieldDirectiveListPath<'a> =
    PositionResolutionPath<&'a IsographFieldDirectiveList, IsographFieldDirectiveListParent<'a>>;

pub type IsographFieldDirectivePath<'a> =
    PositionResolutionPath<&'a IsographFieldDirective, IsographFieldDirectiveListPath<'a>>;

pub type IsographDirectiveNameWrapperPath<'a> =
    PositionResolutionPath<&'a IsographDirectiveNameWrapper, IsographFieldDirectivePath<'a>>;

pub(crate) fn consume_directives(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<IsographFieldDirectiveList>> {
    let mut consume = || {
        let at = cursor.consume_token_if(NonBracketTokenKind::At, IsographSemanticToken::At)?;
        let directive = parse_directive_after_at(cursor, at.location)
            .map_err(|error| cursor.report_error(error));
        let span = directive
            .as_ref()
            .map_or(at.location, |parsed| parsed.location);
        (directive, span).wrap_some()
    };
    let (first, mut span) = consume()?;
    let mut directives = NonEmpty::new(first);
    while let Some((directive, location)) = consume() {
        span = Span::join(span, location);
        directives.push(directive);
    }
    IsographFieldDirectiveList(directives)
        .with_span(span)
        .wrap_some()
}

fn parse_directive_after_at(
    cursor: &mut ItemCursor<'_>,
    at: Span,
) -> Result<WithSpan<IsographFieldDirective>, Diagnostic<LiteralSpan>> {
    let name = cursor
        .require_token(
            NonBracketTokenKind::Identifier,
            IsographSemanticToken::DirectiveName,
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let arguments = consume_argument_list(cursor);
    let last = arguments
        .as_ref()
        .map_or(name.location, |list| list.location);
    IsographFieldDirective {
        name: name.interned().map(IsographDirectiveNameWrapper),
        arguments,
    }
    .with_span(Span::join(at, last))
    .wrap_ok()
}
