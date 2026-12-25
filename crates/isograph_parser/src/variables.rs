use common_lang_types::{Diagnostic, LiteralSpan};
use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::chunk_stream::{GroupKind, ItemCursor};
use crate::parse_iso_literal::consume_description;
use crate::{
    BracketKind, DeclarationOrReference, Description, Expectation, IsographFieldDirectiveList,
    IsographResolutionNode, IsographSemanticToken, LoadableDeclarationPath,
    SelectableDeclarationPath, Slot, TypeAnnotation, UnparsedChunkItems, VariableNameWrapper,
    consume_directives, parse_name_colon, parse_type_annotation, require_interned_identifier,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariableDeclarationListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclarationList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariableDeclarationSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub description: Option<WithSpan<Description>>,
}

#[derive(Debug)]
pub enum VariableDeclarationListParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Loadable(LoadableDeclarationPath<'a>),
}

pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, VariableDeclarationListParent<'a>>;

pub type VariableDeclarationSlotPath<'a> = PositionResolutionPath<
    &'a Slot<VariableDeclaration, UnparsedChunkItems>,
    VariableDeclarationListPath<'a>,
>;

pub type VariableDeclarationPath<'a> =
    PositionResolutionPath<&'a VariableDeclaration, VariableDeclarationSlotPath<'a>>;

pub(crate) fn consume_variable_declaration_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<VariableDeclarationList>> {
    cursor.consume_group_if(GroupKind::Parenthesis, |cursor, children| {
        VariableDeclarationList(children.item.parse_described_chunks(
            cursor,
            BracketKind::Parenthesis,
            parse_variable_declaration,
        ))
    })
}

fn parse_variable_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariableDeclaration, Diagnostic<LiteralSpan>> {
    let (name, type_) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::Variable(DeclarationOrReference::Declaration),
                Expectation::VariableDeclaration,
            )
        },
        parse_type_annotation,
    )?;
    let directive_set = consume_directives(cursor);
    let description = consume_description(cursor);
    VariableDeclaration {
        name: name.map(VariableNameWrapper),
        type_,
        directive_set,
        description,
    }
    .wrap_ok()
}
