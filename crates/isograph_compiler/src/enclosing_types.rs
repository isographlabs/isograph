use common_lang_types::{EntityName, LayerName, LiteralSpan, SelectionName};
use isograph_parser::{
    LayerNameWrapperParent, LayerNameWrapperPath, SelectionBodyParent, SelectionItemParent,
    SelectionPath, SelectionSetParent, Unwrap, UnwrapForm, every_item,
};
use prelude::Postfix;
use span::WithSpan;

#[derive(Clone)]
pub struct EnclosingType {
    pub type_name: EntityName,
    /// `None` for a starred unwrap.
    pub introduced: Option<WithSpan<LayerName>>,
    /// Counts the selection sets with an unwrap, from the item outwards.
    /// In a plan, the braces of a list count too.
    pub selection_set: usize,
    pub index: usize,
}

impl EnclosingType {
    pub(crate) fn inside_selection_set(&self) -> Self {
        Self {
            selection_set: self.selection_set + 1,
            ..self.clone()
        }
    }
}

pub(crate) struct EnclosingField<'p, 'a> {
    pub field: &'p SelectionPath<'a>,
    pub selection_sets_between: usize,
}

enum Around<'p, 'a> {
    Unwraps(Unwraps<'p>),
    Field(&'p SelectionPath<'a>),
}

struct Unwraps<'p> {
    unwraps: Vec<&'p WithSpan<Unwrap>>,
    alias: Option<SelectionName>,
}

/// The nearest selection set is first.
pub(crate) fn enclosing_types_of_item(parent: &SelectionItemParent<'_>) -> Vec<EnclosingType> {
    unwraps_around(parent)
        .enumerate()
        .flat_map(|(selection_set, Unwraps { unwraps, .. })| {
            unwraps_of_selection_set(unwraps.into_iter()).map(move |type_| EnclosingType {
                selection_set,
                ..type_
            })
        })
        .collect()
}

fn unwraps_around<'p>(parent: &'p SelectionItemParent<'_>) -> impl Iterator<Item = Unwraps<'p>> {
    around_item(parent).filter_map(|around| match around {
        Around::Unwraps(unwraps) => unwraps.wrap_some(),
        Around::Field(_) => None,
    })
}

/// The unwraps of one selection set, with the `selection_set` 0. An unwrap
/// whose parentheses do not hold exactly one name is left out.
pub(crate) fn unwraps_of_selection_set<'a>(
    unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
) -> impl Iterator<Item = EnclosingType> {
    unwraps.enumerate().filter_map(|(index, unwrap)| {
        let introduced = match unwrap.item.form.item.reference() {
            UnwrapForm::Starred(_) => None,
            UnwrapForm::Names(names) => {
                let names = every_item(names.0.reference())?;
                let [name] = names.as_slice() else {
                    return None;
                };
                name.map(|name| name.0).wrap_some()
            }
        };
        EnclosingType {
            type_name: unwrap.item.name.item.0,
            introduced,
            selection_set: 0,
            index,
        }
        .wrap_some()
    })
}

pub(crate) fn types_inside_selection_set<'a>(
    unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    around: &[EnclosingType],
) -> Vec<EnclosingType> {
    let around = around.iter().map(EnclosingType::inside_selection_set);
    unwraps_of_selection_set(unwraps).chain(around).collect()
}

pub(crate) fn introducing_type(
    enclosing: &[EnclosingType],
    name: LayerName,
) -> Option<&EnclosingType> {
    enclosing
        .iter()
        .find(|type_| type_.introduced.map(|introduced| introduced.item) == name.wrap_some())
}

pub fn introduced_name_location(path: &LayerNameWrapperPath<'_>) -> Option<LiteralSpan> {
    let location = match path.parent.reference() {
        LayerNameWrapperParent::IntroducedNameSlot(slot) => slot.inner.item.location,
        LayerNameWrapperParent::Selection(selection) => {
            let enclosing = enclosing_types_of_item(selection.parent.reference());
            introducing_type(enclosing.as_slice(), path.inner.0)?
                .introduced?
                .location
        }
    };
    LiteralSpan(location).wrap_some()
}

pub fn introducing_unwrap(selection: &SelectionPath<'_>, name: LayerName) -> Option<EnclosingType> {
    let enclosing = enclosing_types_of_item(selection.parent.reference());
    introducing_type(enclosing.as_slice(), name).cloned()
}

/// The alias of the selection set or of the nested `fn` that has the unwrap.
/// `None` after the `=>` of a declaration or of a top-level `fn`.
pub fn alias_at_unwrap(
    selection: &SelectionPath<'_>,
    unwrap: &EnclosingType,
) -> Option<SelectionName> {
    unwraps_around(selection.parent.reference())
        .nth(unwrap.selection_set)?
        .alias
}

/// The nearest field is first.
pub(crate) fn enclosing_fields<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> impl Iterator<Item = EnclosingField<'p, 'a>> {
    let mut selection_sets_between = 0;
    around_item(parent).filter_map(move |around| match around {
        Around::Unwraps(_) => {
            selection_sets_between += 1;
            None
        }
        Around::Field(field) => EnclosingField {
            field,
            selection_sets_between,
        }
        .wrap_some(),
    })
}

fn around_item<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> Box<dyn Iterator<Item = Around<'p, 'a>> + 'p> {
    match parent {
        SelectionItemParent::AliasedSelection(selection) => {
            match selection.parent.parent.parent.reference() {
                SelectionSetParent::SelectableDeclaration(declaration) => {
                    let unwraps = declaration.inner.unwraps.iter().collect::<Vec<_>>();
                    (!unwraps.is_empty())
                        .to_option()
                        .map(|()| {
                            Around::Unwraps(Unwraps {
                                unwraps,
                                alias: None,
                            })
                        })
                        .into_iter()
                        .boxed()
                }
                SelectionSetParent::Selection(body) => around_body(body),
                SelectionSetParent::VariantSelection(variant) => {
                    around_item(variant.parent.reference())
                }
                SelectionSetParent::Item(parent) => around_item(parent),
                SelectionSetParent::UnwrappedSelectionSet(unwrapped) => {
                    let unwraps = Unwraps {
                        unwraps: unwrapped.inner.unwraps.iter().collect(),
                        alias: unwrapped
                            .parent
                            .enclosing_item()
                            .ok()
                            .and_then(|selection| selection.inner.response_name())
                            .map(|alias| alias.item.0),
                    };
                    std::iter::once(Around::Unwraps(unwraps))
                        .chain(around_item(unwrapped.parent.reference()))
                        .boxed()
                }
            }
        }
        SelectionItemParent::Loadable(_) => std::iter::empty().boxed(),
    }
}

fn around_body<'p, 'a>(
    body: &'p SelectionBodyParent<'a>,
) -> Box<dyn Iterator<Item = Around<'p, 'a>> + 'p> {
    match body {
        SelectionBodyParent::Field(field) => std::iter::once(Around::Field(field))
            .chain(around_item(field.parent.reference()))
            .boxed(),
        SelectionBodyParent::MatchArm(arm) => around_body(arm.parent.parent.parent.reference()),
    }
}
