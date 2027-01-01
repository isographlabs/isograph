use std::iter::Peekable;

use common_lang_types::EntityName;
use iso_types::{CELL, EntityType, FieldType, SelectableKey};
use isograph_parser::LayerEntry;
use prelude::Postfix;
use span::WithSpan;

use crate::enclosing_types::EnclosingType;
use crate::selectable_definition::{SelectableFunction, field_cells_at_outside, field_function};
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
        .take_while(|type_| type_.block == types[0].block)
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

/// What braces or a `match` are on, after a field or in a variant.
#[derive(Clone)]
pub(crate) struct TargetAtSelection {
    pub type_: FieldType,
    /// The layers that a type in front removes at the outside of the value,
    /// from the outside in. Each one is the type from that layer inwards.
    pub removed_layers: Vec<EntityType<FieldType>>,
    /// The enum layers of `type_`. A type in front can remove each one except
    /// the first.
    pub enum_layers: Vec<EnumLayer>,
}

#[derive(Clone)]
pub(crate) struct EnumLayer {
    pub type_: EntityType<FieldType>,
    pub removed: bool,
}

impl TargetAtSelection {
    pub(crate) fn new(value: FieldType, mut enum_layers: Vec<EnumLayer>) -> Self {
        let removed = enum_layers.iter().take_while(|layer| layer.removed).count();
        let inside = enum_layers.split_off(removed);
        let type_ = value.inside_layers(removed).cloned().unwrap_or(value);
        Self {
            type_,
            removed_layers: enum_layers.into_iter().map(|layer| layer.type_).collect(),
            enum_layers: inside,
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
    let cells = match field_function(db, client, field) {
        // The target is the item of the list.
        Ok(SelectableFunction::SelectListMember) | Err(_) => {
            return TargetAtSelection::new(target.clone(), Vec::new());
        }
        // No plan constructs on the value in the cell of a member.
        Ok(SelectableFunction::SelectMember) => 0,
        Ok(SelectableFunction::Attached | SelectableFunction::Plugin(_)) => {
            field_cells_at_outside(db, client, field)
                .as_ref()
                .map_or(0, Postfix::dereference)
        }
    };
    let mut layers = entry_layers(db, client, target, enclosing, entries);
    let removed_cells = layers
        .iter()
        .take(cells)
        .take_while(|layer| layer.removed_by.is_some())
        .count();
    let value = target.inside_layers(removed_cells).unwrap_or(target);
    // `entry_layers` leaves out lists, but not the layers inside them.
    let enum_layers = layers
        .split_off(removed_cells)
        .into_iter()
        .enumerate()
        .map_while(|(index, layer)| match value.inside_layers(index) {
            Some(FieldType::Entity(type_))
                if type_.name() == layer.entity && layer.entity != *CELL =>
            {
                EnumLayer {
                    type_: type_.clone(),
                    removed: layer.removed_by.is_some(),
                }
                .wrap_some()
            }
            _ => None,
        })
        .collect();
    TargetAtSelection::new(value.clone(), enum_layers)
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

    /// The name of the entry of each layer, and the `block` and the `index` of
    /// the type that removes the layer.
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
                        layer.removed_by.map(|type_| (type_.block, type_.index)),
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
