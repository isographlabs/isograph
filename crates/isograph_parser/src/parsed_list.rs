use prelude::Postfix;
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan};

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
pub struct ParsedList<T> {
    #[resolve_field]
    slots: Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
    known: KnownItems,
    closing: Option<WithSpan<CloseBracket>>,
}

/// The items of a list whose positions are known. Text that did not parse can
/// hold any number of items, so the positions after it are not known. The
/// variants are in ascending order of what is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum KnownItems {
    /// The list holds a closing bracket without an opening one, so no position
    /// is known. The missing bracket can belong anywhere in front of it, and an
    /// item can also be part of a list inside this list.
    UnmatchedClose,
    First(usize),
    All,
}

impl KnownItems {
    fn count(self, length: usize) -> usize {
        match self {
            Self::UnmatchedClose => 0,
            Self::First(count) => count,
            Self::All => length,
        }
    }

    fn all(self) -> Option<()> {
        match self {
            Self::UnmatchedClose | Self::First(_) => None,
            Self::All => ().wrap_some(),
        }
    }
}

impl<T> ParsedList<T> {
    /// `known` says what the separators and the brackets in the list show.
    pub(crate) fn new(
        slots: Vec<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>,
        known: KnownItems,
        closing: Option<WithSpan<CloseBracket>>,
    ) -> Self {
        let known_slots = slots
            .iter()
            .enumerate()
            .find_map(|(index, slot)| match slot.item.as_ref() {
                Ok(slot) => slot.extra.as_ref().map(|_| KnownItems::First(index + 1)),
                Err(_) => KnownItems::First(index).wrap_some(),
            })
            .unwrap_or(KnownItems::All);
        let closed = match closing {
            Some(_) => KnownItems::All,
            None => KnownItems::First(slots.len()),
        };
        Self {
            slots,
            known: known.min(known_slots).min(closed),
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
        self.slots
            .iter()
            .filter_map(|slot| slot.item.as_ref().ok())
            .map(|parsed| parsed.item.reference())
    }

    /// The items whose position in the list is known, from the first one.
    pub fn positioned(&self) -> impl Iterator<Item = &WithSpan<T>> {
        self.items().take(self.known.count(self.slots.len()))
    }

    /// The items that parsed, or none when an item can belong to another list.
    /// A list without its closing bracket also holds the text after it.
    pub fn own_items(&self) -> impl Iterator<Item = &WithSpan<T>> {
        let count = match (self.known, self.closing) {
            (KnownItems::UnmatchedClose, _) | (_, None) => 0,
            (KnownItems::First(_) | KnownItems::All, Some(_)) => self.slots.len(),
        };
        self.items().take(count)
    }

    /// The own items after the first `count`. The list holds more than `count`
    /// items if there is one, because text that did not parse can only add
    /// items.
    pub fn surplus(&self, count: usize) -> impl Iterator<Item = &WithSpan<T>> {
        self.own_items().skip(count)
    }

    /// Where a list at `location` that must hold one item holds none or more.
    pub fn not_one_item(&self, location: Span) -> Option<Span> {
        if let Some(second) = self.surplus(1).next() {
            return second.location.wrap_some();
        }
        self.complete()?.is_empty().to_option().map(|()| location)
    }

    /// Every item of the list. `None` when a part of the list did not parse.
    pub fn complete(&self) -> Option<Vec<&WithSpan<T>>> {
        self.known.all().map(|()| self.items().collect())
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
        self.known.all().map(|()| self.items())
    }

    /// Every item of a complete list, which can be more or fewer than `count`.
    /// When a part of the list did not parse, the items if there are `count` of
    /// them, each in a known position.
    pub fn for_declared(&self, count: usize) -> Option<&[T]> {
        let fits = self.items.len() == count && self.positioned().len() == count;
        self.complete()
            .or_else(|| fits.to_option().map(|()| self.items()))
    }

    pub fn map<U>(&self, map: impl FnMut(&T) -> U) -> ListItems<U> {
        ListItems {
            items: self.items.iter().map(map).collect(),
            known: self.known,
        }
    }
}

#[cfg(test)]
mod tests {
    use intern::Lookup;
    use prelude::Postfix;

    use super::ListItems;
    use crate::{IsoLiteralItem, parse_iso_literal};

    /// The names of the parameters in `field Root.f<list>`.
    fn parameters(list: &str) -> ListItems<&'static str> {
        let parsed = parse_iso_literal(format!("field Root.f{list}").as_str());
        let IsoLiteralItem::Selectable(field) = parsed
            .item
            .expect("the fixture is a declaration")
            .item
            .item
            .item
        else {
            panic!("the fixture is a field");
        };
        field
            .variable_definitions
            .expect("the fixture has a list")
            .item
            .map(|parameter| parameter.item.name.item.0.lookup())
    }

    #[test]
    fn the_items_are_those_that_parsed_in_source_order() {
        for (list, items) in [("()", ""), ("(5)", ""), ("(a: A, 5, b: B c: C)", "a b")] {
            assert_eq!(parameters(list).items().join(" "), items, "{list}");
        }
    }

    #[test]
    fn a_position_is_known_only_in_front_of_what_did_not_parse() {
        for (list, positioned, complete) in [
            ("()", "", ().wrap_some()),
            ("(a: A, b: B)", "a b", ().wrap_some()),
            ("(a: A\n\"text\"\nb: B)", "a b", ().wrap_some()),
            ("(a: A\n\"text\"\nb: B, , c: C)", "a b", None),
            ("(, a: A)", "", None),
            ("(a: A, , b: B)", "a", None),
            ("(a: A b: B, c: C)", "a", None),
            ("(a: A, 5, b: B)", "a", None),
            ("(a: A, b: B], c: C)", "", None),
            ("(a: A, b: B", "a b", None),
        ] {
            let parameters = parameters(list);
            assert_eq!(parameters.positioned().join(" "), positioned, "{list}");
            assert_eq!(parameters.complete().map(|_| ()), complete, "{list}");
        }
    }
}
