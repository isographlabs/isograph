use std::iter::Peekable;

use common_lang_types::{Diagnostic, EntityName, LiteralSpan, SelectionName, VariantName};
use intern::Lookup;
use iso_types::{ARRAY, CELL, FieldType};
use isograph_parser::{LayerEntry, SelectionPath, Unwrap};
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::enclosing_types::{EnclosingType, EnclosingTypes};
use crate::plan_layers::UnwrapPosition;
use crate::resolve_selection::{payload_is_type_parameter, wildcard_payload};
use crate::selectable_for_path::{LiteralRecords, item_record};
use crate::type_layers::type_layers;
use crate::validation::TypeSource;
use crate::{ClientId, CompilationProfile, IsographDb};

#[derive(Clone)]
pub(crate) struct LayerAtSelection {
    pub entity: EntityName,
    /// The entry before the field that is for this layer.
    pub entry: Option<Span>,
    /// `None` if the layer stays. An unwrap can still remove it at the `when`
    /// or the arm that goes into the enum around it.
    pub removed_by: Option<UnwrapPosition>,
}

/// What a selection is on.
#[derive(Clone)]
pub(crate) struct ParentType {
    /// The type of `type_source`.
    pub declared_type: FieldType,
    pub type_source: Option<TypeSource>,
    /// The layers of `declared_type`.
    layers: Vec<LayerAtSelection>,
    /// The selection is inside so many of `layers`: the lists and the unwrapped
    /// layers up to the first one that stays.
    depth: usize,
    enclosing_types: EnclosingTypes,
    /// The innermost `Cell` around the selection.
    cell: Option<CellAround>,
}

#[derive(Clone)]
struct CellAround {
    /// The declared type of the field or the payload with the `Cell`.
    type_: FieldType,
    /// `None` if the `Cell` stays.
    removed_by: Option<UnwrapPosition>,
}

pub(crate) struct TargetAtSelection {
    pub parent: ParentType,
    pub errors: Vec<Diagnostic<LiteralSpan>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayersToRemove {
    Each,
    /// A `when` or an arm further in removes the layers that neither the braces
    /// nor an entry reaches.
    UpToBraces,
}

impl ParentType {
    pub(crate) fn of_record(record: FieldType) -> Self {
        Self {
            declared_type: record,
            type_source: None,
            layers: Vec::new(),
            depth: 0,
            enclosing_types: EnclosingTypes::default(),
            cell: None,
        }
    }

    /// Without the layers that the selection is inside.
    pub(crate) fn type_(&self) -> &FieldType {
        self.declared_type
            .inside_layers(self.depth)
            .expect("each layer has one type argument")
    }

    pub(crate) fn layers(&self) -> &[LayerAtSelection] {
        self.layers.as_slice()
    }

    pub(crate) fn layers_around(&self) -> &[LayerAtSelection] {
        self.layers.split_at(self.depth).0
    }

    pub(crate) fn inside_unwraps<'a>(
        &self,
        unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    ) -> Self {
        Self {
            enclosing_types: self.enclosing_types.clone().inside_unwraps(unwraps),
            ..self.clone()
        }
    }

    pub(crate) fn inside_fn(&self) -> Self {
        let layers = self.layers.iter().map(|layer| LayerAtSelection {
            removed_by: None,
            ..layer.clone()
        });
        Self {
            layers: layers.collect(),
            enclosing_types: EnclosingTypes::default(),
            cell: None,
            ..self.clone()
        }
    }

    pub(crate) fn enclosing_types(&self) -> &EnclosingTypes {
        self.enclosing_types.reference()
    }

    pub(crate) fn push_unwrap_beside(
        &mut self,
        beside: UnwrapPosition,
        type_: EnclosingType,
    ) -> UnwrapPosition {
        self.enclosing_types.push_beside(beside, type_)
    }

    /// `type_` is the type of the selected field `name`.
    pub(crate) fn inside_field<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        type_: FieldType,
        name: WithSpan<SelectionName>,
        entries: &[WithSpan<LayerEntry>],
        to_remove: LayersToRemove,
    ) -> TargetAtSelection {
        let layers = type_layers(db, client, type_.reference());
        let source = TypeSource::Field(name.item).with_span(name.location);
        self.inside_value(type_, layers, source, entries, to_remove)
    }

    /// If the payload is the type argument, an entry before the field can
    /// already have removed some of its layers.
    pub(crate) fn inside_variant<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        payload: FieldType,
        variant: WithSpan<VariantName>,
    ) -> TargetAtSelection {
        let layers = match self.layers.split_at(self.depth).1 {
            [layer, inside @ ..]
                if payload_is_type_parameter(db, client, layer.entity, variant.item) =>
            {
                inside.to_vec()
            }
            _ => type_layers(db, client, payload.reference()),
        };
        let source = TypeSource::Payload(variant.item).with_span(variant.location);
        self.inside_value(payload, layers, source, &[], LayersToRemove::UpToBraces)
    }

    /// An arm `_` can select what every type has.
    pub(crate) fn inside_wildcard(&self) -> Self {
        Self {
            declared_type: wildcard_payload(),
            type_source: None,
            layers: Vec::new(),
            depth: 0,
            ..self.clone()
        }
    }

    fn inside_value(
        &self,
        value: FieldType,
        mut layers: Vec<LayerAtSelection>,
        source: WithSpan<TypeSource>,
        entries: &[WithSpan<LayerEntry>],
        to_remove: LayersToRemove,
    ) -> TargetAtSelection {
        let names_not_in_scope = entries
            .iter()
            .filter_map(|entry| match entry.item.reference() {
                LayerEntry::Name(name) => {
                    let mut unwraps = self.enclosing_types.introducing(name.0);
                    unwraps.next().is_none().to_option()?;
                    let message = format!("The name `*{}` is not in scope.", name.0);
                    Diagnostic::new(message, LiteralSpan(entry.location)).wrap_some()
                }
                LayerEntry::Stays(_) => None,
            })
            .collect::<Vec<_>>();
        let mut entries = entries.iter().rev().peekable();
        let mut errors = Vec::new();
        let mut cell = self.cell.clone();
        let (mut depth, mut cell_around_braces) = (0, cell.clone());
        for (index, layer) in layers.iter_mut().enumerate() {
            let braces_reach_layer = depth == index;
            if to_remove == LayersToRemove::UpToBraces
                && !braces_reach_layer
                && entries.peek().is_none()
            {
                break;
            }
            let is_list = layer.entity == *ARRAY;
            if !is_list && layer.removed_by.is_none() {
                let (entry, unwrap) = self.unwrap_for_layer(layer.entity, &mut entries);
                let unfit_type = match unwrap {
                    Some(unwrap) => cell
                        .as_ref()
                        .filter(|cell| cell.removed_by.is_none_or(|cell| cell > unwrap))
                        .map(|cell| cell.type_.reference()),
                    None => entry
                        .filter(|entry| matches!(entry.item, LayerEntry::Name(_)))
                        .map(|_| value.reference()),
                };
                if let Some(type_) = unfit_type {
                    let error = match entry {
                        Some(entry) => unfit_entry(entry, type_),
                        None => {
                            let star = format!("{}*", layer.entity);
                            unfit(star.as_str(), type_, source.location)
                        }
                    };
                    if !errors.contains(&error) {
                        errors.push(error);
                    }
                }
                layer.entry = entry.map(|entry| entry.location);
                layer.removed_by = unwrap;
            }
            if layer.entity == *CELL {
                cell = CellAround {
                    type_: value.clone(),
                    removed_by: layer.removed_by,
                }
                .wrap_some();
            }
            if braces_reach_layer && (is_list || layer.removed_by.is_some()) {
                depth += 1;
                cell_around_braces = cell.clone();
            }
        }
        let errors = if names_not_in_scope.is_empty() {
            let without_layer = entries.map(|entry| unfit_entry(entry, value.reference()));
            without_layer.chain(errors).collect()
        } else {
            names_not_in_scope
        };
        TargetAtSelection {
            parent: Self {
                declared_type: value,
                type_source: source.item.wrap_some(),
                layers,
                depth,
                enclosing_types: self.enclosing_types.clone(),
                cell: cell_around_braces,
            },
            errors,
        }
    }

    fn unwrap_for_layer<'a>(
        &self,
        entity: EntityName,
        entries: &mut Peekable<impl Iterator<Item = &'a WithSpan<LayerEntry>>>,
    ) -> (Option<&'a WithSpan<LayerEntry>>, Option<UnwrapPosition>) {
        let star = self.enclosing_types.starred(entity);
        let introducing = match entries.peek().map(|entry| entry.item.reference()) {
            Some(LayerEntry::Name(name)) => self
                .enclosing_types
                .introducing(name.0)
                .find(|(_, type_)| type_.type_name == entity)
                .map(|(position, _)| position),
            Some(LayerEntry::Stays(_)) | None => None,
        };
        if star.is_some() && introducing.is_none() {
            (None, star)
        } else {
            (entries.next(), introducing)
        }
    }
}

fn unfit_entry(entry: &WithSpan<LayerEntry>, type_: &FieldType) -> Diagnostic<LiteralSpan> {
    let name = match entry.item.reference() {
        LayerEntry::Name(name) => name.0.lookup(),
        LayerEntry::Stays(_) => "_",
    };
    unfit(format!("*{name}").as_str(), type_, entry.location)
}

fn unfit(written: &str, type_: &FieldType, location: Span) -> Diagnostic<LiteralSpan> {
    Diagnostic::new(
        format!("`{written}` does not fit `{type_}`."),
        LiteralSpan(location),
    )
}

pub struct LayerAtEntry {
    /// The type of the field from this layer inwards.
    pub type_: FieldType,
    /// `None` if the layer stays at the field.
    pub removed_by: Option<UnwrapPosition>,
}

/// `type_` is the type of the selected field.
pub fn layer_at_entry<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
    type_: &FieldType,
    entry: &WithSpan<LayerEntry>,
) -> Option<LayerAtEntry> {
    let item = selection.parent.reference();
    let parent = item_record(db, client, item, &mut LiteralRecords::new(), &mut |_| {}).ok()?;
    let name = selection.inner.name.map(|name| name.0);
    let entries = selection.inner.entries.as_slice();
    let target = parent.inside_field(
        db,
        client,
        type_.clone(),
        name,
        entries,
        LayersToRemove::Each,
    );
    let layers = target.parent.layers();
    let index = layers
        .iter()
        .position(|layer| layer.entry == entry.location.wrap_some())?;
    LayerAtEntry {
        type_: type_.inside_layers(index)?.clone(),
        removed_by: layers[index].removed_by,
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use intern::Lookup;
    use iso_types::ARRAY;
    use isograph_parser::{IsographResolutionNode, LayerEntry, parse_iso_literal};
    use prelude::Postfix;

    use super::LayersToRemove;
    use crate::field_type;
    use crate::selectable_for_path::{for_each_path_with_records, item_record};
    use crate::test_profile::{CLIENT, db_with, key};

    type EntryAndRemoval = (Option<&'static str>, Option<(usize, usize)>);

    /// The name of the entry of each layer, and the `unwrapped` and the
    /// `index` of the unwrap that removes the layer.
    fn layers_of_name(type_: &str, selections: &str) -> Vec<EntryAndRemoval> {
        let types = format!(
            "iso(`struct Pet {{ id: String }}`) iso(`field Pet.name to {type_}`) \
             iso(`enum Stay {{ AtHome(Pet), Away }}`) iso(`field Pet.stay to Stay`)"
        );
        let db = db_with(&[("src/types.ts", types.as_str())]);
        let type_ = field_type(db.reference(), CLIENT, key("Pet", "name"))
            .clone()
            .expect("the field is defined");
        let parsed = parse_iso_literal(format!("field Pet.PetCard => {selections}").as_str());
        assert_eq!(parsed.errors, vec![]);
        let mut layers = Vec::new();
        for_each_path_with_records(parsed.reference(), |path, records| {
            if let IsographResolutionNode::Selection(selection) = path.item
                && selection.inner.name.item.0 == "name"
            {
                let item = selection.parent.reference();
                let entries = selection.inner.entries.as_slice();
                let found = item_record(db.reference(), CLIENT, item, records, &mut |_| {})
                    .expect("the selection has a parent")
                    .inside_field(
                        db.reference(),
                        CLIENT,
                        type_.clone(),
                        selection.inner.name.map(|name| name.0),
                        entries,
                        LayersToRemove::Each,
                    );
                layers = found
                    .parent
                    .layers()
                    .iter()
                    .filter(|layer| layer.entity != *ARRAY)
                    .map(|layer| {
                        let entry = entries
                            .iter()
                            .find(|entry| layer.entry == entry.location.wrap_some())
                            .map(|entry| match entry.item.reference() {
                                LayerEntry::Name(name) => name.0.lookup(),
                                LayerEntry::Stays(_) => "_",
                            });
                        let removed_by = layer.removed_by;
                        (
                            entry,
                            removed_by.map(|unwrap| (unwrap.unwrapped, unwrap.index)),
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
