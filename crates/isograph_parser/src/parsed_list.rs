use prelude::Postfix;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::{
    AliasedSelection, Argument, ArgumentListParent, CloseBracket, EntityDeclarationPath,
    EntityValuePath, IsographResolutionNode, ListLiteralValue, MatchArm, NonConstantValueParent,
    ObjectEntry, PayloadValue, RecordKeyDeclaration, SelectionBodyParent, SelectionSetParent, Slot,
    TypeAnnotation, TypeArgumentListParent, TypeParameterListParent, TypeParameterNameWrapper,
    UnparsedChunkItems, VariableDeclaration, VariableDeclarationListParent, VariantDeclaration,
    WrappedTypeItem, WrappedTypeParent, WrappedValueParent,
};

/// The items of a group that separators divide.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<Argument>, ArgumentListParent<'a>),
        (<ObjectEntry>, EntityValuePath<'a>),
        (<AliasedSelection>, SelectionSetParent<'a>),
        (<MatchArm>, SelectionBodyParent<'a>),
        (<VariableDeclaration>, VariableDeclarationListParent<'a>),
        (<PayloadValue>, WrappedValueParent<'a>),
        (<ListLiteralValue>, NonConstantValueParent<'a>),
        (<TypeAnnotation>, TypeArgumentListParent<'a>),
        (<TypeParameterNameWrapper>, TypeParameterListParent<'a>),
        (<WrappedTypeItem>, WrappedTypeParent<'a>),
        (<RecordKeyDeclaration>, EntityDeclarationPath<'a>),
        (<VariantDeclaration>, EntityDeclarationPath<'a>),
    ]
)]
pub struct ParsedList<T>(
    #[resolve_field] pub Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
    /// `None` when the list has no closing bracket of its own. It then ends
    /// where the enclosing group or the literal ends.
    pub Option<WithSpan<CloseBracket>>,
);
