use common_lang_types::{EntityName, LayerName, LiteralSpan};
use isograph_parser::{
    LayerNameWrapperParent, LayerNameWrapperPath, SelectionBodyParent, SelectionItemParent,
    SelectionPath, SelectionSetParent, TypeInFront, TypeInFrontForm, every_item,
};
use prelude::Postfix;
use span::WithSpan;

#[derive(Clone)]
pub(crate) struct EnclosingType {
    pub type_name: EntityName,
    /// `None` for a starred type.
    pub introduced: Option<WithSpan<LayerName>>,
    /// Counts the selection sets with a type in front, from the item outwards.
    /// In a plan, the braces of a list count too.
    pub block: usize,
    pub index: usize,
}

impl EnclosingType {
    pub(crate) fn inside_block(&self) -> Self {
        Self {
            block: self.block + 1,
            ..self.clone()
        }
    }
}

pub(crate) struct EnclosingField<'p, 'a> {
    pub field: &'p SelectionPath<'a>,
    pub blocks_between: usize,
}

enum Around<'p, 'a> {
    TypesInFront(Vec<&'p WithSpan<TypeInFront>>),
    Field(&'p SelectionPath<'a>),
}

/// The nearest selection set is first.
pub(crate) fn enclosing_types_of_item(parent: &SelectionItemParent<'_>) -> Vec<EnclosingType> {
    around_item(parent)
        .filter_map(|around| match around {
            Around::TypesInFront(types) => types.wrap_some(),
            Around::Field(_) => None,
        })
        .enumerate()
        .flat_map(|(block, types)| {
            types_of_block(types.into_iter()).map(move |type_| EnclosingType { block, ..type_ })
        })
        .collect()
}

/// The types in front of one selection set, with the `block` 0. A type whose
/// parentheses do not hold exactly one name is left out.
pub(crate) fn types_of_block<'a>(
    types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>,
) -> impl Iterator<Item = EnclosingType> {
    types_in_front
        .enumerate()
        .filter_map(|(index, type_in_front)| {
            let introduced = match type_in_front.item.form.item.reference() {
                TypeInFrontForm::Starred(_) => None,
                TypeInFrontForm::Names(names) => {
                    let names = every_item(names.0.reference())?;
                    let [name] = names.as_slice() else {
                        return None;
                    };
                    name.map(|name| name.0).wrap_some()
                }
            };
            EnclosingType {
                type_name: type_in_front.item.name.item.0,
                introduced,
                block: 0,
                index,
            }
            .wrap_some()
        })
}

pub(crate) fn types_inside_block<'a>(
    types_in_front: impl Iterator<Item = &'a WithSpan<TypeInFront>>,
    around: &[EnclosingType],
) -> Vec<EnclosingType> {
    let around = around.iter().map(EnclosingType::inside_block);
    types_of_block(types_in_front).chain(around).collect()
}

pub(crate) fn introducing_type(
    enclosing: &[EnclosingType],
    name: LayerName,
) -> Option<&EnclosingType> {
    enclosing
        .iter()
        .find(|type_| type_.introduced.map(|introduced| introduced.item) == name.wrap_some())
}

pub fn introducing_type_and_name_location(
    path: &LayerNameWrapperPath<'_>,
) -> Option<(EntityName, LiteralSpan)> {
    let (type_name, location) = match path.parent.reference() {
        LayerNameWrapperParent::IntroducedNameSlot(slot) => {
            let type_in_front = slot.parent.parent.inner;
            (type_in_front.name.item.0, slot.inner.item.location)
        }
        LayerNameWrapperParent::Selection(selection) => {
            let enclosing = enclosing_types_of_item(selection.parent.reference());
            let type_ = introducing_type(enclosing.as_slice(), path.inner.0)?;
            (type_.type_name, type_.introduced?.location)
        }
    };
    (type_name, LiteralSpan(location)).wrap_some()
}

/// The nearest field is first.
pub(crate) fn enclosing_fields<'p, 'a>(
    parent: &'p SelectionItemParent<'a>,
) -> impl Iterator<Item = EnclosingField<'p, 'a>> {
    let mut blocks_between = 0;
    around_item(parent).filter_map(move |around| match around {
        Around::TypesInFront(_) => {
            blocks_between += 1;
            None
        }
        Around::Field(field) => EnclosingField {
            field,
            blocks_between,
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
                    let types = declaration.inner.types_in_front.iter().collect::<Vec<_>>();
                    (!types.is_empty())
                        .to_option()
                        .map(|()| Around::TypesInFront(types))
                        .into_iter()
                        .boxed()
                }
                SelectionSetParent::Selection(body) => around_body(body),
                SelectionSetParent::VariantSelection(variant) => {
                    around_item(variant.parent.reference())
                }
                SelectionSetParent::Item(parent) => around_item(parent),
                SelectionSetParent::Block(block) => {
                    let types = block.inner.types_in_front.iter().collect();
                    std::iter::once(Around::TypesInFront(types))
                        .chain(around_item(block.parent.reference()))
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
