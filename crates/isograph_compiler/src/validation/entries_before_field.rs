use common_lang_types::{Diagnostic, EntityName, LayerName, LiteralSpan, SelectionName};
use intern::Lookup;
use iso_types::OpaqueBuiltIn;
use isograph_parser::{
    IsographResolutionNode as Node, LayerEntry, ParsedIsoLiteral, SelectionItemParent,
    SelectionPath,
};
use prelude::Postfix;

use crate::enclosing_types::{EnclosingType, enclosing_fields, enclosing_types_of_item};
use crate::entry_layers::{EntityLayer, entry_layers};
use crate::field_declaration::selected_type;
use crate::resolve_selection::bind_written_arguments;
use crate::type_parameter_for_path::type_parameters_in_scope;
use crate::{ClientId, CompilationProfile, IsographDb, LiteralRecords, for_each_path_with_records};

pub(crate) fn entry_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    for_each_path_with_records(parsed, |path, records| {
        let Node::Selection(selection) = path.item else {
            return;
        };
        let enclosing = enclosing_types_of_item(selection.parent.reference());
        let entries = selection.inner.entries.as_slice();
        let name_errors = entries
            .iter()
            .filter_map(|entry| {
                let LayerEntry::Name(name) = entry.item.reference() else {
                    return None;
                };
                introducing_type(enclosing.as_slice(), name.0)
                    .is_none()
                    .to_option()?;
                Diagnostic::new(
                    format!("The name `*{}` is not in scope.", name.0),
                    LiteralSpan(entry.location),
                )
                .wrap_some()
            })
            .collect::<Vec<_>>();
        if !name_errors.is_empty() {
            name_errors.into_iter().for_each(&mut *report);
            return;
        }
        if entries.is_empty() && enclosing.is_empty() {
            return;
        }
        let Some(layers) = layers_of_field(
            db,
            client,
            selection.reference(),
            enclosing.as_slice(),
            records,
        ) else {
            return;
        };
        let field = selection.inner.name.map(|name| name.0);
        let used = layers.iter().filter(|layer| layer.entry.is_some()).count();
        entries[..entries.len() - used]
            .iter()
            .map(|entry| {
                let name = match entry.item.reference() {
                    LayerEntry::Name(name) => name.0.lookup(),
                    LayerEntry::Stays(_) => "_",
                };
                Diagnostic::new(
                    format!("No layer is left at `{}` for `*{name}`.", field.item),
                    LiteralSpan(entry.location),
                )
            })
            .for_each(&mut *report);
        let mut stars_with_error = Vec::new();
        let layer_error = |(index, layer): (usize, &EntityLayer<'_>)| {
            let (type_, written, location) = match layer.entry {
                Some(entry) => {
                    let LayerEntry::Name(name) = entry.item.reference() else {
                        return None;
                    };
                    let type_ = introducing_type(enclosing.as_slice(), name.0)?;
                    (type_, format!("*{}", name.0), entry.location)
                }
                None => {
                    let type_ = layer.removed_by?;
                    (type_, format!("{}*", type_.type_name), field.location)
                }
            };
            let cell_field = if layer.removed_by.is_some() {
                if a_cell_stays(layers[..index].iter(), 0, type_) {
                    field.item
                } else {
                    let parent = selection.parent.reference();
                    field_around_with_cell(db, client, parent, type_, records)?
                }
            } else if is_cell(layer.entity)
                && layers[index + 1..]
                    .iter()
                    .any(|inner| inner.entity == type_.type_name)
            {
                field.item
            } else {
                return Diagnostic::new(
                    format!(
                        "`{written}` is introduced by `{}`, and the layer at its position is `{}`.",
                        type_.type_name, layer.entity
                    ),
                    LiteralSpan(location),
                )
                .wrap_some();
            };
            if layer.entry.is_none() {
                if stars_with_error.contains(&type_.type_name) {
                    return None;
                }
                stars_with_error.push(type_.type_name);
            }
            Diagnostic::new(
                format!(
                    "`{written}` cannot remove a layer of `{}`, because the `Cell` of `{cell_field}` is around it, and no `Cell` before `{}` removes that cell.",
                    field.item, type_.type_name
                ),
                LiteralSpan(location),
            )
            .wrap_some()
        };
        layers
            .iter()
            .enumerate()
            .filter_map(layer_error)
            .for_each(&mut *report);
    });
}

fn introducing_type(enclosing: &[EnclosingType], name: LayerName) -> Option<&EnclosingType> {
    enclosing
        .iter()
        .find(|type_| type_.introduced == name.wrap_some())
}

fn is_cell(entity: EntityName) -> bool {
    OpaqueBuiltIn::of_entity(entity) == OpaqueBuiltIn::Cell.wrap_some()
}

fn layers_of_field<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &'a SelectionPath<'_>,
    enclosing: &'a [EnclosingType],
    records: &mut LiteralRecords,
) -> Option<Vec<EntityLayer<'a>>> {
    let selected = bind_written_arguments(
        db,
        client,
        type_parameters_in_scope(selection.parent.reference()).as_slice(),
        records.selected_field(db, client, selection)?,
        selection.inner.type_arguments.as_ref(),
    );
    let type_ = selected_type(db, client, selected.reference()).ok()?;
    let entries = selection.inner.entries.as_slice();
    entry_layers(db, client, type_.reference(), enclosing, entries).wrap_some()
}

fn field_around_with_cell<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &SelectionItemParent<'_>,
    removed_by: &EnclosingType,
    records: &mut LiteralRecords,
) -> Option<SelectionName> {
    enclosing_fields(parent)
        .take_while(|around| around.blocks_between <= removed_by.block)
        .find(|around| {
            let enclosing = enclosing_types_of_item(around.field.parent.reference());
            layers_of_field(db, client, around.field, enclosing.as_slice(), records).is_some_and(
                |layers| {
                    let cells = layers.iter().take_while(|layer| is_cell(layer.entity));
                    a_cell_stays(cells, around.blocks_between, removed_by)
                },
            )
        })
        .map(|around| around.field.inner.name.item.0)
}

fn a_cell_stays<'a>(
    layers: impl Iterator<Item = &'a EntityLayer<'a>>,
    blocks_between: usize,
    removed_by: &EnclosingType,
) -> bool {
    layers.filter(|layer| is_cell(layer.entity)).any(|layer| {
        layer.removed_by.is_none_or(|type_| {
            let block = type_.block + blocks_between;
            block < removed_by.block
                || (block == removed_by.block && type_.index > removed_by.index)
        })
    })
}
