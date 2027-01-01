use std::iter::Peekable;

use common_lang_types::EntityName;
use iso_types::FieldType;
use isograph_parser::LayerEntry;
use prelude::Postfix;
use span::WithSpan;

use crate::enclosing_types::EnclosingType;
use crate::type_layers::type_layers;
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
