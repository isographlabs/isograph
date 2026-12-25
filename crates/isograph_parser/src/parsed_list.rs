use prelude::Postfix;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::{
    AliasedSelection, Argument, ArgumentListParent, CloseBracket, EntityDeclarationPath,
    EntityValuePath, IsographResolutionNode, ListLiteralValue, MatchArm, NonConstantValueParent,
    ObjectEntry, PayloadValue, RecordKeyDeclaration, SelectionBodyParent, SelectionSetParent, Slot,
    TypeAnnotation, TypeArgumentListParent, TypeParameterListParent, TypeParameterNameWrapper,
    UnparsedChunkItems, VariableDeclaration, VariableDeclarationListParent, VariantDeclaration,
    WrappedTypeItem, WrappedTypeParent, WrappedValueParent, every_item, items_that_parsed,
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
pub struct ParsedList<T> {
    #[resolve_field]
    slots: Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
    closing: Option<WithSpan<CloseBracket>>,
}

impl<T> ParsedList<T> {
    pub(crate) fn new(
        slots: Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
        closing: Option<WithSpan<CloseBracket>>,
    ) -> Self {
        Self { slots, closing }
    }

    pub fn slots(&self) -> &[WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>] {
        self.slots.as_slice()
    }

    /// `None` when the list has no closing bracket of its own. It then ends
    /// where the enclosing group or the literal ends.
    pub fn closing(&self) -> Option<WithSpan<CloseBracket>> {
        self.closing
    }

    /// The items that parsed.
    pub fn items(&self) -> impl Iterator<Item = &WithSpan<T>> {
        items_that_parsed(self.slots.reference())
    }

    /// The items whose position in the list is known. Text that did not parse
    /// can hold an item, so an item in front of such text is the last one.
    pub fn positioned(&self) -> impl Iterator<Item = &WithSpan<T>> {
        let known = self
            .slots
            .split_inclusive(|slot| {
                !slot
                    .item
                    .as_ref()
                    .is_ok_and(|parsed| parsed.extra.is_none())
            })
            .next();
        items_that_parsed(known.into_iter().flatten())
    }

    /// The item of every slot in source order, or the unparsed items of the
    /// first slot that did not parse.
    pub fn every_item(&self) -> Result<Vec<&WithSpan<T>>, &UnparsedChunkItems> {
        every_item(self.slots.reference())
    }
}
