use prelude::Postfix;
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan};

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
    known: KnownItems,
    closing: Option<WithSpan<CloseBracket>>,
}

/// The items of a list whose positions are known. Text that did not parse can
/// hold any number of items, so the positions after it are not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KnownItems {
    First(usize),
    All,
}

impl KnownItems {
    fn count(self, length: usize) -> usize {
        match self {
            Self::First(count) => count,
            Self::All => length,
        }
    }
}

impl<T> ParsedList<T> {
    pub(crate) fn new(
        slots: Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
        closing: Option<WithSpan<CloseBracket>>,
    ) -> Self {
        let known = slots
            .iter()
            .enumerate()
            .find_map(|(index, slot)| match slot.item.as_ref() {
                Ok(slot) => slot.extra.as_ref().map(|_| KnownItems::First(index + 1)),
                Err(_) => KnownItems::First(index).wrap_some(),
            })
            .unwrap_or(KnownItems::All);
        Self {
            slots,
            known,
            closing,
        }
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

    /// The items whose position in the list is known, from the first one.
    pub fn positioned(&self) -> impl Iterator<Item = &WithSpan<T>> {
        self.items().take(self.known.count(self.slots.len()))
    }

    /// The items that parsed after the first `count`. The list holds more than
    /// `count` items if there is one, because text that did not parse can only
    /// add items. Empty when the list has no closing bracket of its own,
    /// because it then also holds the text after it.
    pub fn surplus(&self, count: usize) -> impl Iterator<Item = &WithSpan<T>> {
        self.closing
            .into_iter()
            .flat_map(move |_| self.items().skip(count))
    }

    /// Where a list at `location` that must hold one item holds none or more.
    pub fn not_one_item(&self, location: Span) -> Option<Span> {
        if let Some(second) = self.surplus(1).next() {
            return second.location.wrap_some();
        }
        self.every_item()
            .ok()?
            .is_empty()
            .to_option()
            .map(|()| location)
    }

    /// The item of every slot in source order, or the unparsed items of the
    /// first slot that did not parse.
    pub fn every_item(&self) -> Result<Vec<&WithSpan<T>>, &UnparsedChunkItems> {
        every_item(self.slots.reference())
    }

    pub fn map<U>(&self, map: impl FnMut(&WithSpan<T>) -> U) -> ListItems<U> {
        ListItems {
            items: self.items().map(map).collect(),
            known: self.known,
        }
    }
}

/// What the items of a `ParsedList` say, with the positions that are known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItems<T> {
    items: Vec<T>,
    known: KnownItems,
}

/// The items of a complete list.
impl<T> From<Vec<T>> for ListItems<T> {
    fn from(items: Vec<T>) -> Self {
        Self {
            items,
            known: KnownItems::All,
        }
    }
}

impl<T> ListItems<T> {
    /// A list of which nothing parsed.
    pub fn unknown() -> Self {
        Self {
            items: Vec::new(),
            known: KnownItems::First(0),
        }
    }

    /// The items that parsed.
    pub fn items(&self) -> &[T] {
        self.items.as_slice()
    }

    /// The items whose position in the list is known, from the first one.
    pub fn positioned(&self) -> &[T] {
        &self.items[..self.known.count(self.items.len())]
    }

    /// Every item of the list. `None` when a part of the list did not parse.
    pub fn complete(&self) -> Option<&[T]> {
        match self.known {
            KnownItems::First(_) => None,
            KnownItems::All => self.items().wrap_some(),
        }
    }

    pub fn map<U>(&self, map: impl FnMut(&T) -> U) -> ListItems<U> {
        ListItems {
            items: self.items.iter().map(map).collect(),
            known: self.known,
        }
    }
}
