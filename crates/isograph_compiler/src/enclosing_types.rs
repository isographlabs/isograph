use common_lang_types::{EntityName, LayerName, LiteralSpan, SelectionName};
use isograph_parser::{
    LayerNameWrapperParent, LayerNameWrapperPath, SelectionBodyParent, SelectionItemParent,
    SelectionPath, SelectionSetParent, Unwrap, UnwrapForm, every_item,
};
use prelude::Postfix;
use span::WithSpan;

use crate::plan_layers::UnwrapPosition;

#[derive(Clone)]
pub(crate) struct EnclosingType {
    pub type_name: EntityName,
    /// `None` for a starred unwrap.
    pub introduced: Option<WithSpan<LayerName>>,
}

/// The unwraps that are in scope, with one item for each place, from the
/// declaration or the nested `fn` inwards. An unwrap is `None` if its
/// parentheses do not hold exactly one name.
#[derive(Clone, Default)]
pub(crate) struct EnclosingTypes(Vec<Vec<Option<EnclosingType>>>);

impl EnclosingTypes {
    pub(crate) fn inside_unwraps<'a>(
        mut self,
        unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    ) -> Self {
        let types = unwraps
            .map(|unwrap| {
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
                }
                .wrap_some()
            })
            .collect::<Vec<_>>();
        if !types.is_empty() {
            self.0.push(types);
        }
        self
    }

    pub(crate) fn place_count(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn push_beside(
        &mut self,
        beside: UnwrapPosition,
        type_: EnclosingType,
    ) -> UnwrapPosition {
        let place = &mut self.0[beside.unwrapped];
        place.push(type_.wrap_some());
        UnwrapPosition {
            index: place.len() - 1,
            ..beside
        }
    }

    /// The nearest place is the first.
    fn places(
        &self,
    ) -> impl Iterator<Item = impl Iterator<Item = (UnwrapPosition, &EnclosingType)> + Clone> {
        self.0.iter().enumerate().rev().map(|(unwrapped, types)| {
            types.iter().enumerate().filter_map(move |(index, type_)| {
                (UnwrapPosition { unwrapped, index }, type_.as_ref()?).wrap_some()
            })
        })
    }

    /// The star of the nearest place that has an unwrap of `entity`.
    pub(crate) fn starred(&self, entity: EntityName) -> Option<UnwrapPosition> {
        self.places()
            .map(|types| types.filter(|(_, type_)| type_.type_name == entity))
            .find(|types| types.clone().next().is_some())?
            .find(|(_, type_)| type_.introduced.is_none())
            .map(|(position, _)| position)
    }

    /// The nearest one is the first. More than one is an error.
    pub(crate) fn introducing(
        &self,
        name: LayerName,
    ) -> impl Iterator<Item = (UnwrapPosition, &EnclosingType)> {
        self.places().flatten().filter(move |(_, type_)| {
            type_.introduced.map(|introduced| introduced.item) == name.wrap_some()
        })
    }
}

struct Unwraps<'p> {
    unwraps: Vec<&'p WithSpan<Unwrap>>,
    alias: Option<SelectionName>,
}

/// The places with unwraps, from the declaration or the nested `fn` inwards.
fn places_around<'p>(parent: &'p SelectionItemParent<'_>) -> Vec<Unwraps<'p>> {
    let mut places = unwraps_around(parent).collect::<Vec<_>>();
    places.reverse();
    places
}

pub(crate) fn enclosing_types_of_item(parent: &SelectionItemParent<'_>) -> EnclosingTypes {
    places_around(parent)
        .into_iter()
        .fold(EnclosingTypes::default(), |around, place| {
            around.inside_unwraps(place.unwraps.into_iter())
        })
}

pub fn introduced_name_location(path: &LayerNameWrapperPath<'_>) -> Option<LiteralSpan> {
    let location = match path.parent.reference() {
        LayerNameWrapperParent::IntroducedNameSlot(slot) => slot.inner.item.location,
        LayerNameWrapperParent::Selection(selection) => {
            enclosing_types_of_item(selection.parent.reference())
                .introducing(path.inner.0)
                .next()?
                .1
                .introduced?
                .location
        }
    };
    LiteralSpan(location).wrap_some()
}

pub fn introducing_unwrap(
    selection: &SelectionPath<'_>,
    name: LayerName,
) -> Option<(UnwrapPosition, EntityName)> {
    enclosing_types_of_item(selection.parent.reference())
        .introducing(name)
        .next()
        .map(|(position, type_)| (position, type_.type_name))
}

/// The key of the selection that has the unwrap.
/// `None` after the `=>` of a declaration or of a top-level `fn`.
pub fn alias_at_unwrap(
    selection: &SelectionPath<'_>,
    unwrap: UnwrapPosition,
) -> Option<SelectionName> {
    places_around(selection.parent.reference())
        .get(unwrap.unwrapped)?
        .alias
}

fn unwraps_around<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> Box<dyn Iterator<Item = Unwraps<'p>> + 'p> {
    match parent {
        SelectionItemParent::AliasedSelection(selection) => {
            match selection.parent.parent.parent.reference() {
                SelectionSetParent::SelectableDeclaration(declaration) => {
                    let unwraps = declaration.inner.unwraps.iter().collect::<Vec<_>>();
                    (!unwraps.is_empty())
                        .to_option()
                        .map(|()| Unwraps {
                            unwraps,
                            alias: None,
                        })
                        .into_iter()
                        .boxed()
                }
                SelectionSetParent::Selection(body) => unwraps_around_body(body),
                SelectionSetParent::VariantSelection(variant) => {
                    unwraps_around(variant.parent.reference())
                }
                SelectionSetParent::Item(parent) => unwraps_around(parent),
            }
        }
        SelectionItemParent::Loadable(_) => std::iter::empty().boxed(),
        SelectionItemParent::Unwrapped(unwrapped) => {
            let unwraps = Unwraps {
                unwraps: unwrapped.inner.unwraps.iter().collect(),
                alias: unwrapped
                    .parent
                    .enclosing_item()
                    .ok()
                    .and_then(|selection| selection.inner.response_name())
                    .map(|alias| alias.item.0),
            };
            std::iter::once(unwraps)
                .chain(unwraps_around(unwrapped.parent.reference()))
                .boxed()
        }
    }
}

fn unwraps_around_body<'p, 'a>(
    body: &'p SelectionBodyParent<'a>,
) -> Box<dyn Iterator<Item = Unwraps<'p>> + 'p> {
    match body {
        SelectionBodyParent::Field(field) => unwraps_around(field.parent.reference()),
        SelectionBodyParent::MatchArm(arm) => {
            unwraps_around_body(arm.parent.parent.parent.reference())
        }
    }
}
