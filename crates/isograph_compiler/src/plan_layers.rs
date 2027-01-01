use std::collections::BTreeMap;

use common_lang_types::{EntityName, SelectionName, VariantName};
use iso_types::ARRAY;
use prelude::Postfix;

use crate::entity_definition::variants_with_type_argument;
use crate::entry_layers::LayerAtSelection;
use crate::{ClientId, CompilationProfile, IsographDb};

/// `Cell`, or an enum with `@unwrappable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LayerType {
    Cell,
    Enum(EnumLayerType),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnumLayerType {
    pub entity: EntityName,
    /// The variant whose payload is the type parameter.
    pub variant: VariantName,
    /// The other variant, if its payload is an `InfalliblePromise<Unit>`.
    pub promise_variant: Option<VariantName>,
}

/// Where the removed layers are in one value.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PlanLayers {
    /// The value is a layer that an unwrap removes.
    Removed(RemovedLayer),
    /// The value is of an enum that stays.
    Variants(PlanVariants),
    /// The value is the object of a selection set, with one item for each
    /// alias. `None` for a value that stays as it is.
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    /// The value is of a selection with unwraps before it, or of the selection
    /// set of a declaration with unwraps.
    Unwrapped(UnwrappedLayers),
    /// The value is a list, and each item has these layers.
    List(Box<PlanLayers>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnwrappedLayers {
    /// In written order.
    pub unwraps: Vec<LayerType>,
    /// For the value that the unwraps stand before.
    pub payload: Option<Box<PlanLayers>>,
}

/// A `Cell` or an enum that is no longer in the value of a field.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RemovedLayer {
    pub removed_by: UnwrapPosition,
    /// For the value inside the layer.
    pub payload: Option<Box<PlanLayers>>,
}

/// The place of an unwrap. Of two unwraps around one selection, the one that is
/// written first is less.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnwrapPosition {
    /// Counts the `PlanLayers::Unwrapped` from the declaration or the nested
    /// `fn` inwards.
    pub unwrapped: usize,
    /// The index in the `unwraps` of that `UnwrappedLayers`.
    pub index: usize,
}

/// Where the removed layers are in the payloads of an enum that stays.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariants {
    pub entity: EntityName,
    /// One arm for each variant whose payload does not stay as it is.
    pub arms: BTreeMap<VariantName, PlanLayers>,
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
    layer: &LayerAtSelection,
    inside: Option<PlanLayers>,
) -> Option<PlanLayers> {
    match layer.removed_by {
        Some(removed_by) => PlanLayers::Removed(RemovedLayer {
            removed_by,
            payload: inside.map(Postfix::boxed),
        })
        .wrap_some(),
        None if layer.entity == *ARRAY => PlanLayers::List(inside?.boxed()).wrap_some(),
        // No unwrap removes a layer in a `Cell` that stays, and a `Cell` has
        // no variants.
        None => {
            let inside = inside?;
            let arms = variants_with_type_argument(db, client, layer.entity)
                .map(|variant| (variant, inside.clone()))
                .collect();
            PlanLayers::variants(layer.entity, arms)
        }
    }
}
