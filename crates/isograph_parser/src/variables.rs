use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::chunk_stream::ItemCursor;
use crate::{
    AstError, BracketKind, CommaWithoutItem, DeclarationOrReference, Expectation,
    IsographResolutionNode, IsographSemanticToken, SelectableDeclarationPath, Slot, TypeAnnotation,
    UnparsedChunkItems, VariableNameWrapper, parse_name_colon, parse_type_annotation,
    require_interned_identifier,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectableDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclarationList {
    #[resolve_field]
    pub slots:
        Vec<WithSpan<Result<Slot<VariableDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariableDeclarationSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
}

pub type VariableDeclarationListPath<'a> =
    PositionResolutionPath<&'a VariableDeclarationList, SelectableDeclarationPath<'a>>;

pub type VariableDeclarationSlotPath<'a> = PositionResolutionPath<
    &'a Slot<VariableDeclaration, UnparsedChunkItems>,
    VariableDeclarationListPath<'a>,
>;

pub type VariableDeclarationPath<'a> =
    PositionResolutionPath<&'a VariableDeclaration, VariableDeclarationSlotPath<'a>>;

pub(crate) fn consume_variable_declaration_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<VariableDeclarationList>> {
    cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| VariableDeclarationList {
            slots: children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                parse_variable_declaration,
            ),
            commas_without_item: children.item.commas_without_item.clone(),
        },
    )
}

fn parse_variable_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariableDeclaration, WithSpan<AstError>> {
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
    VariableDeclaration {
        name: name.map(VariableNameWrapper),
        type_,
    }
    .wrap_ok()
}
