use std::collections::BTreeMap;

use common_lang_types::{EntityName, SelectionName, VariantName};
use prelude::Postfix;

use crate::entity_definition::variants_with_type_argument;
use crate::entry_layers::LayerAtSelection;
use crate::{ClientId, CompilationProfile, IsographDb};

/// The unwraps of one selection set, and the layers of each value in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SelectionSetLayers {
    /// In written order.
    pub unwraps: Vec<LayerType>,
    /// One item for each alias of the selection set. `None` for a value that
    /// stays as it is.
    pub selections: BTreeMap<SelectionName, Option<PlanLayers>>,
}

/// `Cell`, or an enum with `@unwrappable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter. `None` for `Cell`.
    pub variant: Option<VariantName>,
}

/// Where the removed layers are in one value.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanLayers {
    /// The value is a layer that an unwrap removes.
    Removed(RemovedLayer),
    /// The value is of an enum that stays.
    Variants(PlanVariants),
    /// The value is a `Cell` that stays. The item is for the value in it.
    Cell(Box<PlanLayers>),
    /// The value is the object of braces, of a `when` or of an aliased
    /// selection set without an unwrap.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is the object of a selection set with unwraps.
    UnwrappedSelectionSet(SelectionSetLayers),
}

/// A `Cell` or an enum that is no longer in the value of a field.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RemovedLayer {
    pub removed_by: UnwrapPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

/// The place of an unwrap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnwrapPosition {
    /// Counts the selection sets with an unwrap outwards, from the
    /// `SelectionSetLayers` whose `selections` hold the layer.
    pub selection_set: usize,
    /// The index in the `unwraps` of that `SelectionSetLayers`.
    pub index: usize,
}

/// Where the removed layers are in the payloads of an enum that stays.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload does not stay as it is.
    pub arms: BTreeMap<VariantName, PlanLayers>,
}

impl SelectionSetLayers {
    /// For a selection set without an unwrap. `None` if every value stays
    /// as it is.
    pub(crate) fn without_unwraps(
        selections: BTreeMap<SelectionName, Option<PlanLayers>>,
    ) -> Option<Self> {
        selections
            .values()
            .any(Option::is_some)
            .to_option()
            .map(|()| Self {
                unwraps: Vec::new(),
                selections,
            })
    }
}

impl PlanLayers {
    pub(crate) fn object(selections: BTreeMap<SelectionName, Option<Self>>) -> Option<Self> {
        selections
            .values()
            .any(Option::is_some)
            .to_option()
            .map(|()| Self::Object(selections))
    }

    pub(crate) fn variants(entity: EntityName, arms: BTreeMap<VariantName, Self>) -> Option<Self> {
        (!arms.is_empty())
            .to_option()
            .map(|()| Self::Variants(PlanVariants { entity, arms }))
    }
}

/// Where the removed layers are in the value of `layer`. `inside` says it for
/// the value inside the layer.
pub(crate) fn plan_layer<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_sets_in_reach: usize,
    layer: &LayerAtSelection,
    inside: Option<PlanLayers>,
) -> Option<PlanLayers> {
    let removed_by = layer.removed_by;
    if let Some(removed_by) =
        removed_by.filter(|type_| type_.selection_set < selection_sets_in_reach)
    {
        return PlanLayers::Removed(RemovedLayer {
            removed_by,
            payload: inside.map(Postfix::boxed),
        })
        .wrap_some();
    }
    let inside = inside?;
    if layer.is_cell() {
        return PlanLayers::Cell(inside.boxed()).wrap_some();
    }
    let entity = layer.type_.name();
    let arms = variants_with_type_argument(db, client, entity)
        .map(|variant| (variant, inside.clone()))
        .collect();
    PlanLayers::variants(entity, arms)
}
