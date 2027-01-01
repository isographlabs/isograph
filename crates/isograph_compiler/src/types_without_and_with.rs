use std::collections::BTreeMap;

use common_lang_types::{EntityName, LayerName, VariableName};
use indexmap::IndexSet;
use intern::string_key::Intern;
use iso_types::{CELL, EntityType, SelectableKey, TypeParameterName, field_key};
use isograph_parser::{
    LayerEntry, LayerNameWrapper, SelectionItemParent, SelectionPath, Unwrap, UnwrapParent,
    UnwrapPath,
};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::check_value::{EnclosingSets, Scope, SelectionOwner};
use crate::enclosing_types::{EnclosingType, enclosing_fields, enclosing_types_of_item};
use crate::entity_definition::variants_with_type_argument;
use crate::entry_layers::{LayerAtSelection, TargetAtSelection};
use crate::field_declaration::{
    ReaderSelectionItem, argument_definitions, declared_parent, reader_selection,
    reader_selection_set, reader_unwrapped, reader_with_unwraps,
};
use crate::plan_layers::{LayerType, PlanLayers, UnwrapPosition, UnwrappedLayers, plan_layer};
use crate::selectable_definition::{SelectableFunction, field_function};
use crate::selectable_for_path::{LiteralRecords, item_record};
use crate::type_parameter_for_path::{
    SelectingDeclaration, declarations_around_item, parsed_variables,
};
use crate::{ArgumentDefinition, ClientId, CompilationProfile, HostLanguage, IsographDb};

pub struct TypesWithoutAndWith {
    pub without: String,
    pub with: String,
}

struct ScopeAtPath<'a> {
    owner: SelectionOwner<'a>,
    type_parameters: IndexSet<TypeParameterName>,
    variables: Vec<ArgumentDefinition>,
    enclosing_types: Vec<EnclosingType>,
    unwrapped_in_reach: usize,
    parent: TargetAtSelection,
}

impl<'a> ScopeAtPath<'a> {
    fn of_item<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        item: &SelectionItemParent<'a>,
    ) -> Option<Self> {
        let mut records = LiteralRecords::new();
        let parent = item_record(db, client, item, &mut records, &mut |_| {}).ok()?;
        let declarations = declarations_around_item(item).collect::<Vec<_>>();
        let enclosing_types = enclosing_types_of_item(item);
        let list = enclosing_fields(item).find(|around| {
            records
                .selected_field(db, client, around.field)
                .is_some_and(|selected| {
                    *field_function(db, client, selected.field)
                        == Ok(SelectableFunction::SelectListMember)
                })
        });
        let outermost = enclosing_types.last();
        Self {
            unwrapped_in_reach: list.map_or_else(
                || outermost.map_or(0, |type_| type_.unwrapped + 1),
                |list| list.unwrapped_between,
            ),
            enclosing_types,
            ..Self::new(db, client, declarations.as_slice(), parent)
        }
        .wrap_some()
    }

    /// The first declaration is the innermost one.
    fn new<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        declarations: &[SelectingDeclaration<'_, 'a>],
        parent: TargetAtSelection,
    ) -> Self {
        let type_parameters = declarations
            .iter()
            .flat_map(|declaration| declaration.declared_type_parameters())
            .map(|parameter| parameter.item.0)
            .collect::<IndexSet<_>>();
        let variables = declarations
            .iter()
            .flat_map(|declaration| parsed_variables(declaration.variable_definitions()));
        Self {
            owner: match declarations.last() {
                Some(SelectingDeclaration::Selectable(field)) => SelectionOwner::Field(field),
                Some(SelectingDeclaration::Loadable(_)) | None => SelectionOwner::Loadable,
            },
            variables: argument_definitions(db, client, type_parameters.as_slice(), variables),
            type_parameters,
            enclosing_types: Vec::new(),
            unwrapped_in_reach: 0,
            parent,
        }
    }

    fn scope(&self) -> Scope<'_> {
        Scope {
            owner: self.owner,
            type_parameters: self.type_parameters.as_slice(),
            variables: self.variables.as_slice(),
            enclosing_sets: EnclosingSets::EachIsClosed,
            enclosing_types: self.enclosing_types.as_slice(),
            unwrapped_in_reach: self.unwrapped_in_reach,
        }
    }

    fn types<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        unwrap: EntityName,
        item: &ReaderSelectionItem<VariableName>,
        without: Option<&PlanLayers>,
        with: Option<&PlanLayers>,
    ) -> Option<TypesWithoutAndWith> {
        let mut variants = variants_with_type_argument(db, client, unwrap);
        (unwrap == *CELL || variants.next().is_some()).to_option()?;
        let field: Option<SelectableKey> = match self.owner {
            SelectionOwner::Field(field) => {
                let parent = declared_parent(db, client, field).ok()?;
                field_key(field.name.item.0, parent.reference()).wrap_some()
            }
            SelectionOwner::Loadable => None,
        };
        let type_ =
            |layers| TProfile::HostLanguage::reader_item_type(db, client, field, item, layers).ok();
        TypesWithoutAndWith {
            without: type_(without)?,
            with: type_(with)?,
        }
        .wrap_some()
    }
}

pub fn types_without_and_with_unwrap<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    unwrap: &UnwrapPath<'_>,
) -> Option<TypesWithoutAndWith> {
    let ((reader, layers), index, scope) = match unwrap.parent.reference() {
        UnwrapParent::SelectableDeclaration(field) => {
            let field = field.inner;
            let record = declared_parent(db, client, field).ok()?.to();
            let declaration = SelectingDeclaration::Selectable(field);
            let target = TargetAtSelection::new(record, Vec::new());
            let scope = ScopeAtPath::new(db, client, &[declaration], target);
            let set = field.selection_set.as_ref()?.item.reference();
            let unwraps = field.unwraps.iter();
            let parent = scope.parent.parent(None);
            let reader = reader_with_unwraps(
                db,
                client,
                scope.scope(),
                parent,
                unwraps.clone(),
                |scope, parent| {
                    reader_selection_set(db, client, scope, parent, set)
                        .map(|(reader, layers)| (ReaderSelectionItem::SelectionSet(reader), layers))
                },
            );
            (reader.ok()?, index_of_unwrap(unwraps, unwrap)?, scope)
        }
        UnwrapParent::UnwrappedSelection(unwrapped) => {
            let scope = ScopeAtPath::of_item(db, client, unwrapped.parent.reference())?;
            let parent = scope.parent.parent(None);
            let reader = reader_unwrapped(db, client, scope.scope(), parent, unwrapped.inner);
            let unwraps = unwrapped.inner.unwraps.iter();
            (reader.ok()?, index_of_unwrap(unwraps, unwrap)?, scope)
        }
    };
    let with = layers?;
    let PlanLayers::Unwrapped(unwrapped) = with.clone() else {
        return None;
    };
    let without = PlanLayers::Unwrapped(without_unwrap(db, client, unwrapped, index));
    scope.types(
        db,
        client,
        unwrap.inner.name.item.0,
        reader.reference(),
        without.reference().wrap_some(),
        with.reference().wrap_some(),
    )
}

fn index_of_unwrap<'a>(
    mut unwraps: impl Iterator<Item = &'a WithSpan<Unwrap>>,
    unwrap: &UnwrapPath<'_>,
) -> Option<usize> {
    unwraps.position(|other| std::ptr::eq(other.item.reference(), unwrap.inner))
}

/// `removed_by` is the unwrap that removes the layer of `entry`.
pub fn types_without_and_with_entry<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection: &SelectionPath<'_>,
    entry: &WithSpan<LayerEntry>,
    removed_by: &EnclosingType,
) -> Option<TypesWithoutAndWith> {
    // Another entry of the field can be for the same unwrap. With a name that
    // no author can write, this entry has an unwrap of its own.
    let name = "".intern().to::<LayerName>();
    let of_entry = EnclosingType {
        introduced: name.with_span(entry.location).wrap_some(),
        index: usize::MAX,
        ..removed_by.clone()
    };
    let position = UnwrapPosition {
        unwrapped: of_entry.unwrapped,
        index: of_entry.index,
    };
    let mut selected = selection.inner.clone();
    selected
        .entries
        .iter_mut()
        .find(|other| other.location == entry.location)?
        .item = LayerEntry::Name(LayerNameWrapper(name));
    let mut scope = ScopeAtPath::of_item(db, client, selection.parent.reference())?;
    scope.enclosing_types.push(of_entry);
    let (reader, with) = reader_selection(
        db,
        client,
        scope.scope(),
        scope.parent.parent(None),
        selected.reference(),
    )
    .ok()?;
    let mut without = with.clone();
    if let Some(layers) = without.as_mut() {
        keep_layers(db, client, layers, removed_by.type_name, position);
    }
    scope.types(
        db,
        client,
        removed_by.type_name,
        ReaderSelectionItem::Field(reader).reference(),
        without.as_ref(),
        with.as_ref(),
    )
}

fn without_unwrap<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    mut layers: UnwrappedLayers,
    index: usize,
) -> UnwrappedLayers {
    let unwrap = match layers.unwraps.remove(index) {
        LayerType::Cell => *CELL,
        LayerType::Enum(layer) => layer.entity,
    };
    let position = UnwrapPosition {
        unwrapped: 0,
        index,
    };
    if let Some(payload) = layers.payload.as_deref_mut() {
        keep_layers(db, client, payload, unwrap, position);
    }
    layers
}

/// Each layer of the type `entity` that the unwrap at `removed_by` removes
/// stays at its field.
fn keep_layers<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    layers: &mut PlanLayers,
    entity: EntityName,
    removed_by: UnwrapPosition,
) {
    let keep = |layers: &mut PlanLayers| keep_layers(db, client, layers, entity, removed_by);
    match layers {
        PlanLayers::Removed(removed) => {
            removed.payload.as_deref_mut().into_iter().for_each(keep);
            if removed.removed_by == removed_by {
                // With an empty object, the printed type is the declared type
                // from here on.
                let inside = removed
                    .payload
                    .take()
                    .map_or_else(|| PlanLayers::Object(BTreeMap::new()), |payload| *payload);
                let layer = LayerAtSelection {
                    type_: EntityType::new(entity, Vec::new()),
                    removed_by: None,
                };
                if let Some(stays) =
                    plan_layer(db, client, 0, layer.reference(), inside.wrap_some())
                {
                    *layers = stays;
                }
            }
        }
        PlanLayers::Variants(variants) => variants.arms.values_mut().for_each(keep),
        PlanLayers::Cell(inside) => keep(inside),
        PlanLayers::Object(selections) => selections.values_mut().flatten().for_each(keep),
        PlanLayers::Unwrapped(nested) => {
            let removed_by = UnwrapPosition {
                unwrapped: removed_by.unwrapped + 1,
                ..removed_by
            };
            if let Some(payload) = nested.payload.as_deref_mut() {
                keep_layers(db, client, payload, entity, removed_by);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::SelectionName;
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::without_unwrap;
    use crate::plan_layers::{PlanLayers, UnwrappedLayers};
    use crate::selectable_reader_selection_set;
    use crate::test_profile::{CLIENT, db_with, key};

    fn of_alias<'a>(layers: &'a UnwrappedLayers, alias: &str) -> Option<&'a PlanLayers> {
        let Some(PlanLayers::Object(selections)) = layers.payload.as_deref() else {
            panic!("the unwraps stand before a selection set");
        };
        selections[alias.intern().to::<SelectionName>().reference()].as_ref()
    }

    #[test]
    fn without_an_unwrap_the_layers_of_a_nested_unwrap_stay_removed() {
        let db = db_with(&[(
            "a.ts",
            "iso(`entity Pet`) iso(`field Pet.name to Async<String>`)
            iso(`field Pet.Card => Async* { name, later: Async* { name } }`)",
        )]);
        let set = selectable_reader_selection_set(&db, CLIENT, key("Pet", "Card"))
            .clone()
            .expect("the literal is valid")
            .expect("the field has a selection set");
        let Some(PlanLayers::Unwrapped(layers)) = set.layers else {
            panic!("the selection set has an unwrap");
        };

        let without = without_unwrap(&db, CLIENT, layers, 0);

        assert!(matches!(
            of_alias(&without, "name"),
            Some(PlanLayers::Variants(_))
        ));
        let Some(PlanLayers::Unwrapped(later)) = of_alias(&without, "later") else {
            panic!("`later` has an unwrap");
        };
        assert!(matches!(
            of_alias(later, "name"),
            Some(PlanLayers::Removed(_))
        ));
    }
}
