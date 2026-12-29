use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::VariableName;
use indexmap::set::Slice;
use iso_types::IsoType;
use isograph_parser::VariableDeclaration;
use pico_macros::memo;
use prelude::Postfix;

use crate::directive_set::is_global;
use crate::field_declaration::{field_definition, field_literal};
use crate::project_graph::{selected_fields, selected_plugin_fields};
use crate::resolve_selection::record_type;
use crate::schema::declared_field_keys;
use crate::selectable_definition::SelectableDefinition;
use crate::{
    ClientId, CompilationProfile, IsographDb, ParameterSource, SelectableKey, parsed_iso_literal,
};

/// `None` for a parameter without `@global` and for one whose type does not
/// resolve.
pub(crate) fn global_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameter: &VariableDeclaration,
) -> Option<IsoType> {
    is_global(parameter).ok()?.to_option()?;
    record_type(db, client, Slice::new(), parameter.type_.reference()).ok()
}

/// The globals that the parameters of a literal declare.
pub(crate) fn declared_globals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: &str,
) -> impl Iterator<Item = (VariableName, IsoType)> {
    parsed_iso_literal(db, iso_literal_text.to_owned())
        .parameters()
        .filter_map(move |parameter| {
            let type_ = global_type(db, client, parameter)?;
            (parameter.name.item.0, type_).wrap_some()
        })
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct DeclarationOfField {
    pub(crate) globals: BTreeSet<(VariableName, IsoType)>,
    pub(crate) selected_fields: BTreeSet<SelectableKey>,
}

/// Equal after an edit of the literal that changes neither.
#[memo]
pub(crate) fn declaration_of_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DeclarationOfField> {
    if let SelectableDefinition::Plugin(field) = field_definition(db, client, field).ok()? {
        let parameters = field.parameters.iter();
        let globals = parameters
            .filter(|parameter| matches!(parameter.source, ParameterSource::Global))
            .map(|parameter| (parameter.name, parameter.type_.clone()));
        return DeclarationOfField {
            globals: globals.collect(),
            selected_fields: BTreeSet::new(),
        }
        .wrap_some();
    }
    let text = field_literal(db, client, field)?.text;
    DeclarationOfField {
        globals: declared_globals(db, client, text).collect(),
        selected_fields: selected_fields(db, client, text.to_owned()).clone(),
    }
    .wrap_some()
}

/// Maps each field that reaches a global to the globals that it reaches: those
/// that it declares, and those that the fields it selects reach. Each has the
/// first field, in the order of the keys, that declares it and that is reached.
#[memo]
fn reachable_globals_by_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<SelectableKey, BTreeMap<(VariableName, IsoType), SelectableKey>> {
    let mut declared_by = BTreeMap::<_, Vec<_>>::new();
    let mut selected_by = BTreeMap::<_, Vec<_>>::new();
    declared_field_keys(db, client)
        .iter()
        .chain(selected_plugin_fields(db, client))
        .copied()
        .filter_map(|field| {
            let declaration = declaration_of_field(db, client, field).as_ref()?;
            (field, declaration).wrap_some()
        })
        .for_each(|(field, declaration)| {
            declaration.globals.iter().for_each(|global| {
                declared_by.entry(global).or_default().push(field);
            });
            declaration.selected_fields.iter().for_each(|selected| {
                selected_by
                    .entry(selected.dereference())
                    .or_default()
                    .push(field);
            });
        });
    let mut reachable = BTreeMap::<_, BTreeMap<_, _>>::new();
    declared_by
        .into_iter()
        .flat_map(|(global, fields)| fields.into_iter().map(move |field| (global, field)))
        .for_each(|(global, declared_in)| {
            let mut waiting = declared_in.wrap_vec();
            while let Some(field) = waiting.pop() {
                let globals = reachable.entry(field).or_default();
                if let Entry::Vacant(vacant) = globals.entry(global.clone()) {
                    vacant.insert(declared_in);
                    waiting.extend(selected_by.get(field.reference()).into_iter().flatten());
                }
            }
        });
    reachable
}

/// The globals that the declaration in a literal reaches, by name and type.
/// Each has a field that declares it, or `None` if the literal declares it. A
/// selection or a type that does not resolve is an error elsewhere, and is left
/// out.
#[memo]
pub fn reachable_globals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> BTreeMap<VariableName, BTreeMap<IsoType, Option<SelectableKey>>> {
    let text = iso_literal_text.as_str();
    let by_field = reachable_globals_by_field(db, client);
    let of_selected = selected_fields(db, client, iso_literal_text.clone())
        .iter()
        .filter_map(|field| by_field.get(field))
        .flatten()
        .map(|(global, field)| (global.clone(), field.dereference().wrap_some()));
    let mut globals = BTreeMap::<_, BTreeMap<_, _>>::new();
    declared_globals(db, client, text)
        .map(|global| (global, None))
        .chain(of_selected)
        .for_each(|((name, type_), field)| {
            let types = globals.entry(name).or_default();
            types.entry(type_).or_insert(field);
        });
    globals
}
