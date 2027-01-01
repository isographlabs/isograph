use std::iter::Peekable;

use common_lang_types::EntityName;
use iso_types::{ARRAY, CELL, EntityType, FieldType, SelectableKey};
use isograph_parser::{LayerEntry, SelectionPath};
use prelude::Postfix;
use span::WithSpan;

use crate::enclosing_types::{EnclosingType, enclosing_types_of_item};
use crate::field_declaration::layers_inside_selection_set;
use crate::selectable_definition::{SelectableFunction, field_cells_at_outside, field_function};
use crate::selection_set_layers::UnwrapPosition;
use crate::type_layers::type_layers;
use crate::validation::{ParentType, TypeSource};
use crate::{ClientId, CompilationProfile, IsographDb};

pub(crate) struct EntityLayer<'a> {
    pub entity: EntityName,
    pub entry: Option<&'a WithSpan<LayerEntry>>,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<&'a EnclosingType>,
}

pub(crate) fn entry_layers<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &FieldType,
    enclosing: &'a [EnclosingType],
    entries: &'a [WithSpan<LayerEntry>],
) -> Vec<EntityLayer<'a>> {
    let mut entries = entries.iter().rev().peekable();
    type_layers(db, client, type_)
        .into_iter()
        .map(|entity| entity_layer(entity, enclosing, &mut entries))
        .collect()
}

fn entity_layer<'a>(
    entity: EntityName,
    enclosing: &'a [EnclosingType],
    entries: &mut Peekable<impl Iterator<Item = &'a WithSpan<LayerEntry>>>,
) -> EntityLayer<'a> {
    let types = enclosing
        .iter()
        .filter(|type_| type_.type_name == entity)
        .collect::<Vec<_>>();
    let star = types
        .iter()
        .take_while(|type_| type_.selection_set == types[0].selection_set)
        .find(|type_| type_.introduced.is_none())
        .copied();
    let introducing = match entries.peek().map(|entry| entry.item.reference()) {
        Some(LayerEntry::Name(name)) => types
            .iter()
            .find(|type_| type_.introduced.map(|introduced| introduced.item) == name.0.wrap_some())
            .copied(),
        Some(LayerEntry::Stays(_)) | None => None,
    };
    let (entry, removed_by) = if star.is_some() && introducing.is_none() {
        (None, star)
    } else {
        (entries.next(), introducing)
    };
    EntityLayer {
        entity,
        entry,
        removed_by,
    }
}

pub struct LayerAtEntry<'a> {
    /// The type of the field from this layer inwards.
    pub type_: &'a FieldType,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<EnclosingType>,
}

/// `type_` is the type of the selected field.
pub fn layer_at_entry<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
    type_: &'a FieldType,
    entry: &WithSpan<LayerEntry>,
) -> Option<LayerAtEntry<'a>> {
    let enclosing = enclosing_types_of_item(selection.parent.reference());
    let entries = selection.inner.entries.as_slice();
    let types = std::iter::successors(type_.wrap_some(), |type_| type_.inside_layers(1))
        .filter(|type_| type_.entity_name().is_none_or(|name| name != *ARRAY));
    entry_layers(db, client, type_, enclosing.as_slice(), entries)
        .into_iter()
        .zip(types)
        .find(|(layer, _)| {
            layer
                .entry
                .is_some_and(|other| other.location == entry.location)
        })
        .map(|(layer, type_)| LayerAtEntry {
            type_,
            removed_by: layer.removed_by.cloned(),
        })
}

#[derive(Clone)]
pub(crate) struct LayerAtSelection {
    /// The declared type from this layer inwards.
    pub type_: EntityType<FieldType>,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<UnwrapPosition>,
}

impl LayerAtSelection {
    pub(crate) fn is_cell(&self) -> bool {
        self.type_.name() == *CELL
    }
}

/// The layers of `target` outside each list, from the outside in. `target` is
/// the result of `selected_target` for a selection of `field`.
pub(crate) fn layers_at_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    target: &FieldType,
    enclosing: &[EnclosingType],
    entries: &[WithSpan<LayerEntry>],
) -> Vec<LayerAtSelection> {
    let layers = match field_function(db, client, field) {
        // The target is the item of a list.
        Ok(SelectableFunction::SelectListMember) => Vec::new(),
        _ => entry_layers(db, client, target, enclosing, entries),
    };
    let mut innermost = target;
    layers
        .into_iter()
        .map_while(|layer| {
            let FieldType::Entity(type_) = innermost else {
                return None;
            };
            let [inner] = type_.arguments() else {
                return None;
            };
            // `entry_layers` leaves out lists, but not the layers inside them.
            (type_.name() == layer.entity).to_option()?;
            innermost = inner;
            LayerAtSelection {
                type_: type_.clone(),
                removed_by: layer.removed_by.map(|type_| UnwrapPosition {
                    selection_set: type_.selection_set,
                    index: type_.index,
                }),
            }
            .wrap_some()
        })
        .collect()
}

/// What braces or a `match` are on, after a field or in a variant.
#[derive(Clone)]
pub(crate) struct TargetAtSelection {
    pub type_: FieldType,
    /// The layers that an unwrap removes at the outside of the value, from the
    /// outside in.
    pub removed_layers: Vec<LayerAtSelection>,
    /// The enum layers of `type_`. An unwrap can remove each one except the
    /// first.
    pub enum_layers: Vec<LayerAtSelection>,
    /// The `Cell` layers of `type_` on whose value the plan constructs.
    pub cells_that_stay: usize,
}

impl TargetAtSelection {
    pub(crate) fn new(value: FieldType, mut layers: Vec<LayerAtSelection>) -> Self {
        let removed = layers
            .iter()
            .take_while(|layer| layer.removed_by.is_some())
            .count();
        let enum_layers = layers.split_off(removed);
        let type_ = value.inside_layers(removed).cloned().unwrap_or(value);
        Self {
            type_,
            removed_layers: layers,
            enum_layers,
            cells_that_stay: 0,
        }
    }

    pub(crate) fn inside_selection_set(self) -> Self {
        Self {
            enum_layers: layers_inside_selection_set(self.enum_layers.as_slice()),
            ..self
        }
    }

    pub(crate) fn parent(&self, type_source: Option<TypeSource>) -> ParentType<'_> {
        ParentType {
            type_: self.type_.reference(),
            type_source,
            enum_layers: self.enum_layers.as_slice(),
        }
    }
}

/// `target` is the result of `selected_target` for a selection of `field`.
pub(crate) fn target_at_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    target: &FieldType,
    enclosing: &[EnclosingType],
    entries: &[WithSpan<LayerEntry>],
) -> TargetAtSelection {
    let mut layers = layers_at_selection(db, client, field, target, enclosing, entries);
    let cells = match field_function(db, client, field) {
        // No plan constructs on the value in the cell of a member.
        Ok(SelectableFunction::SelectMember | SelectableFunction::SelectListMember) | Err(_) => 0,
        Ok(SelectableFunction::Attached | SelectableFunction::Plugin(_)) => {
            field_cells_at_outside(db, client, field)
                .as_ref()
                .map_or(0, Postfix::dereference)
        }
    };
    let removed_cells = layers
        .iter()
        .take(cells)
        .take_while(|layer| layer.removed_by.is_some())
        .count();
    let cell_that_stays = layers
        .iter()
        .skip(removed_cells)
        .position(LayerAtSelection::is_cell);
    if let Some(index) = cell_that_stays {
        layers.truncate(removed_cells + index);
    }
    TargetAtSelection {
        cells_that_stay: cells - removed_cells,
        ..TargetAtSelection::new(target.clone(), layers)
    }
}

#[cfg(test)]
mod tests {
    use intern::Lookup;
    use isograph_parser::{IsographResolutionNode, LayerEntry, parse_iso_literal};
    use prelude::Postfix;

    use super::entry_layers;
    use crate::enclosing_types::enclosing_types_of_item;
    use crate::field_type;
    use crate::test_profile::{CLIENT, db_with, key};

    type EntryAndRemoval = (Option<&'static str>, Option<(usize, usize)>);

    /// The name of the entry of each layer, and the `selection_set` and the
    /// `index` of the unwrap that removes the layer.
    fn layers_of_name(type_: &str, selections: &str) -> Vec<EntryAndRemoval> {
        let types = format!("iso(`struct Pet {{ id: String }}`) iso(`field Pet.name to {type_}`)");
        let db = db_with(&[("src/types.ts", types.as_str())]);
        let type_ = field_type(db.reference(), CLIENT, key("Pet", "name"))
            .clone()
            .expect("the field is defined");
        let parsed = parse_iso_literal(format!("field Pet.PetCard => {selections}").as_str());
        assert_eq!(parsed.errors, vec![]);
        let mut layers = Vec::new();
        parsed.for_each_path(|path| {
            if let IsographResolutionNode::Selection(selection) = path.item
                && selection.inner.name.item.0 == "name"
            {
                layers = entry_layers(
                    db.reference(),
                    CLIENT,
                    type_.reference(),
                    enclosing_types_of_item(selection.parent.reference()).as_slice(),
                    selection.inner.entries.as_slice(),
                )
                .into_iter()
                .map(|layer| {
                    let entry = layer.entry.map(|entry| match entry.item.reference() {
                        LayerEntry::Name(name) => name.0.lookup(),
                        LayerEntry::Stays(_) => "_",
                    });
                    (
                        entry,
                        layer
                            .removed_by
                            .map(|type_| (type_.selection_set, type_.index)),
                    )
                })
                .collect();
            }
        });
        layers
    }

    #[test]
    fn a_star_removes_the_layer_that_has_no_entry_next_to_one_with_an_entry() {
        assert_eq!(
            layers_of_name(
                "Async<Async<String>>",
                "Async* Async(*await) { *await name }"
            ),
            [(Some("await"), Some((0, 1))), (None, Some((0, 0)))]
        );
    }

    #[test]
    fn an_entry_passes_over_a_starred_layer_of_another_type() {
        assert_eq!(
            layers_of_name(
                "Async<Result<String>>",
                "Async* Result(*catch) { *catch name }"
            ),
            [(None, Some((0, 0))), (Some("catch"), Some((0, 1)))]
        );
    }

    #[test]
    fn an_entry_passes_over_a_starred_layer_whose_type_also_introduces_a_name() {
        assert_eq!(
            layers_of_name(
                "Async<Result<String>>",
                "Async* Async(*await) Result(*catch) { *catch name }"
            ),
            [(None, Some((0, 0))), (Some("catch"), Some((0, 2)))]
        );
    }

    #[test]
    fn an_entry_that_stays_passes_over_a_starred_layer() {
        assert_eq!(
            layers_of_name(
                "Cell<Async<Result<String>>>",
                "Cell* Async(*await) Result* { *_ name }"
            ),
            [
                (None, Some((0, 0))),
                (Some("_"), None),
                (None, Some((0, 2)))
            ]
        );
    }

    #[test]
    fn a_star_removes_layers_at_any_depth_of_the_selections_and_of_the_type() {
        assert_eq!(
            layers_of_name(
                "Result<Array<Async<String>>>",
                "Async* { match stay { AtHome => { name } } }"
            ),
            [(None, None), (None, Some((0, 0)))]
        );
    }

    #[test]
    fn one_star_removes_several_layers_of_its_type() {
        assert_eq!(
            layers_of_name("Async<Async<String>>", "Async* { name }"),
            [(None, Some((0, 0))), (None, Some((0, 0)))]
        );
    }

    #[test]
    fn a_star_removes_no_layer_in_a_nested_fn() {
        assert_eq!(
            layers_of_name("Async<String>", "Async* { loadName: fn() => name }"),
            [(None, None)]
        );
    }

    #[test]
    fn a_star_further_out_removes_no_layer_if_a_nearer_selection_set_has_its_type() {
        assert_eq!(
            layers_of_name("Async<String>", "Async* { later: Async(*await) { name } }"),
            [(None, None)]
        );
    }

    #[test]
    fn the_first_of_two_stars_of_one_type_removes_the_layer() {
        assert_eq!(
            layers_of_name("Option<String>", "Option* Option* { name }"),
            [(None, Some((0, 0)))]
        );
    }
}
