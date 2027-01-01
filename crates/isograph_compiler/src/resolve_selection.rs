use std::collections::BTreeMap;

use common_lang_types::{Diagnostic, DiagnosticResult, SelectableName, VariantName};
use indexmap::set::Slice;
use intern::string_key::Intern;
use iso_types::{
    ARRAY, EntityName, EntityType, FieldType, IsoType, TypeParameterName, field_key, match_parent,
};
use iso_value_check::{ConstructorShape, MemberNames, unknown_variant_message};
use isograph_parser::{EntityNameWrapper, Selection, TypeAnnotation, TypeArgumentList};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::declaration::{
    invalid_type, resolve_type_arguments, resolve_type_with, shorter_list_is_complete,
};
use crate::declaration_index::{definitions_of_name, owners_defining};
use crate::entity_definition::{
    declared_variant, declared_variant_payload, entity_body, entity_keyword, every_key_parsed,
    variant_payload,
};
use crate::entry_layers::TargetAtSelection;
use crate::field_declaration::{selected_target, selected_type};
use crate::plugin::{check_plugin_field, plugin_config_has_error};
use crate::schema::{SelectableKind, selectable_name_locations};
use crate::selectable_definition::{
    SelectableDefinitionId, every_field_type_parameter_parsed, field_parents,
    parent_type_parameters, selectable_kind,
};
use crate::validation::{
    EnumSelection, NonEnumType, ParentType, ReplaceableSelection, SELECTION_ON_OPAQUE_TYPE,
    expected_enum_message, field_to_create, selections_in_other_fields,
};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, DefinitionLocation, EntityKeyword,
    FieldOwner, IsographDb, LiteralId, LiteralSpan, QuickFix, SelectableKey,
    field_argument_definitions, field_parent, field_type_parameters,
};

/// The name of a declared type parameter starts with an uppercase letter, so no
/// declaration has this name.
fn wildcard_payload_parameter() -> TypeParameterName {
    "_".intern().to()
}

fn entity_type(
    parent: ParentType<'_>,
    selection: EnumSelection,
) -> Result<&EntityType<FieldType>, String> {
    let found = match parent.type_ {
        FieldType::Entity(entity) => return entity.wrap_ok(),
        FieldType::Parameter(name) if name.dereference() == wildcard_payload_parameter() => {
            NonEnumType::WildcardPayload
        }
        FieldType::Parameter(name) => NonEnumType::Parameter(name.dereference()),
        FieldType::Opaque(_) => return SELECTION_ON_OPAQUE_TYPE.to_owned().wrap_err(),
    };
    expected_enum_message(parent, found.reference(), selection).wrap_err()
}

fn enum_type<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'a>,
    selection: EnumSelection,
    report: &mut impl FnMut(String),
) -> Option<&'a EntityType<FieldType>> {
    let record = entity_type(parent, selection).map_err(&mut *report).ok()?;
    let name = record.name();
    let non_enum = match entity_keyword(db, client, name).dereference()? {
        EntityKeyword::Enum => return record.wrap_some(),
        EntityKeyword::Struct => NonEnumType::Struct,
        EntityKeyword::Entity if name == *ARRAY => NonEnumType::List,
        EntityKeyword::Entity => NonEnumType::Opaque,
    };
    report(expected_enum_message(
        parent,
        non_enum(record.clone()).reference(),
        selection,
    ));
    None
}

pub(crate) fn enum_variants<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    selection: EnumSelection,
    report: &mut impl FnMut(String),
) -> Option<&'db MemberNames<VariantName, Option<()>>> {
    let record = enum_type(db, client, parent, selection, report)?;
    match entity_body(db, client, record.name())
        .as_ref()?
        .as_ref()
        .ok()?
    {
        ConstructorShape::Enum(variants) => variants.wrap_some(),
        ConstructorShape::Opaque | ConstructorShape::Wrapper | ConstructorShape::Record(_) => None,
    }
}

pub(crate) fn wildcard_payload() -> FieldType {
    // A field's type arguments cannot name the payload of any wildcard.
    FieldType::Parameter(wildcard_payload_parameter())
}

pub(crate) fn resolve_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    variant: VariantName,
    report: &mut impl FnMut(String),
) -> Option<(EntityName, TargetAtSelection)> {
    let selection = EnumSelection::Variant(variant);
    let record = enum_type(db, client, parent, selection, report)?;
    if declared_variant(db, client, record.name(), variant)
        .dereference()
        .ok()?
        .is_none()
    {
        report(unknown_variant_message(record, variant));
        return None;
    }
    let payload = variant_payload(db, client, record, variant).ok()?;
    let enum_layers = match parent.enum_layers {
        [_, inside @ ..] if payload_is_type_parameter(db, client, record.name(), variant) => {
            inside.to_vec()
        }
        _ => Vec::new(),
    };
    let target = TargetAtSelection::new(payload, enum_layers);
    (record.name(), target).wrap_some()
}

pub(crate) fn payload_is_type_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    variant: VariantName,
) -> bool {
    let payload = declared_variant_payload(db, client, entity, variant);
    matches!(payload, Ok(IsoType::Parameter(_)))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectedField {
    pub field: SelectableKey,
    pub bindings: BTreeMap<TypeParameterName, FieldType>,
}

impl SelectedField {
    pub(crate) fn substitute<TType: Clone + Into<FieldType>>(
        &self,
        ty: &DiagnosticResult<TType>,
    ) -> DiagnosticResult<FieldType> {
        ty.clone()?
            .into()
            .substitute(self.bindings.reference())
            .ok_or_else(invalid_type)
    }
}

/// A definition that shares a record with an earlier one has an error, and no
/// selection reads it.
pub(crate) fn selected_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &FieldType,
    name: SelectableName,
) -> Option<SelectedField> {
    let owner = FieldOwner::of_record(record)?;
    first_field_parents(db, client, owner, name).find_map(|parent| {
        SelectedField {
            field: field_key(name, parent),
            bindings: match_parent(parent, record)?,
        }
        .wrap_some()
    })
}

pub(crate) fn definitions_on<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> impl Iterator<Item = (SelectableDefinitionId, &IsoType)> {
    definitions_of_name(db, client, owner, name)
        .iter()
        .copied()
        .zip(field_parents(db, client, owner, name))
        .filter_map(|(id, parent)| (id, parent.as_ref()?).wrap_some())
}

/// Every record matches it, so each later definition has an earlier one. Reads
/// the definitions on entities only when a definition on a type parameter
/// exists.
#[memo]
fn first_field_on_type_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Option<IsoType> {
    let mut on_type_parameters = field_parents(db, client, FieldOwner::EveryType, name)
        .iter()
        .flatten();
    let (_, first) =
        overlapping_definitions(db, client, on_type_parameters.next()?, name).pop_first()?;
    matches!(first, IsoType::Parameter(_))
        .to_option()
        .map(|()| first.clone())
}

/// `definitions` has the ones on one entity and on type parameters, in path
/// order.
fn first_definitions<'db, TProfile: CompilationProfile, T>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
    definitions: impl Iterator<Item = (T, &'db IsoType)>,
) -> impl Iterator<Item = (T, &'db IsoType)> {
    let on_type_parameter = first_field_on_type_parameter(db, client, name).is_some();
    definitions
        .filter(|(_, parent)| matches!(parent, IsoType::Parameter(_)) == on_type_parameter)
        .fold(Vec::new(), |mut first: Vec<(T, &IsoType)>, definition| {
            let overlaps = |(_, earlier): &(T, &IsoType)| {
                iso_types::common_record(earlier, definition.1).is_some()
            };
            if !first.iter().any(overlaps) {
                first.push(definition);
            }
            first
        })
        .into_iter()
}

pub(crate) fn first_field_parents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> impl Iterator<Item = &IsoType> {
    let parents = field_parents(db, client, owner, name).iter().flatten();
    first_definitions(db, client, name, parents.map(|parent| ((), parent)))
        .map(|((), parent)| parent)
}

fn owners_beside<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> Vec<FieldOwner> {
    match owner {
        FieldOwner::Entity(_) => owner.wrap_vec(),
        FieldOwner::EveryType => owners_defining(db, client, name).iter().copied().collect(),
    }
}

pub(crate) fn overlapping_definitions<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    parent: &IsoType,
    name: SelectableName,
) -> BTreeMap<SelectableDefinitionId, &'db IsoType> {
    owners_beside(db, client, parent.to(), name)
        .into_iter()
        .flat_map(|owner| definitions_on(db, client, owner, name))
        .filter(|(_, other)| iso_types::common_record(parent, other).is_some())
        .collect()
}

pub(crate) fn definition_with_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<SelectableDefinitionId> {
    definitions_on(db, client, key.entity(), key.selectable)
        .find(|(_, parent)| field_key(key.selectable, parent) == key)
        .map(|(id, _)| id)
}

pub(crate) fn definitions_of_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Vec<SelectableDefinitionId> {
    let name = key.selectable;
    let Ok(parent) = field_parent(db, client, key) else {
        return Vec::new();
    };
    let mut definitions = overlapping_definitions(db, client, parent, name)
        .into_iter()
        .skip_while(|(_, parent)| field_key(name, parent) != key)
        .map(|(id, _)| id);
    if first_field_parents(db, client, parent.to(), name).any(|first| first == parent) {
        definitions.collect()
    } else {
        definitions.next().into_iter().collect()
    }
}

pub(crate) fn earlier_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parent: &IsoType,
    name: SelectableName,
) -> impl Iterator<Item = SelectableDefinitionId> {
    let client = literal.client;
    owners_beside(db, client, parent.to(), name)
        .into_iter()
        .flat_map(|owner| {
            let definitions = definitions_on(db, client, owner, name);
            first_definitions(db, client, name, definitions)
        })
        .collect::<BTreeMap<_, _>>()
        .into_iter()
        .take_while(move |(earlier, _)| *earlier < SelectableDefinitionId::Literal(literal))
        .filter(|(_, first)| iso_types::common_record(first, parent).is_some())
        .map(|(earlier, _)| earlier)
}

pub fn overlapping_field_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    name: SelectableName,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    field_parent(db, client, key)
        .iter()
        .flat_map(move |parent| overlapping_definitions(db, client, parent, name))
        .flat_map(move |(id, _)| match id {
            SelectableDefinitionId::PluginKey(_) | SelectableDefinitionId::Plugin(_) => {
                None.wrap_vec()
            }
            SelectableDefinitionId::Literal(literal) => {
                selectable_name_locations(db, literal, name)
                    .map(Some)
                    .collect::<Vec<_>>()
            }
        })
}

pub(crate) fn record_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> DiagnosticResult<IsoType> {
    resolve_type_with(db, client, type_parameters, annotation, &mut |_| {})
}

/// `None` when a declaration that can match the record or define its member has
/// an error, which is reported where it is written. `None` also when a plugin
/// has no fields because of an error in the config, or when it returned an
/// error for this field that is reported elsewhere.
fn unmatched<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    field: SelectableName,
) -> Option<String> {
    let record = parent.type_;
    let Some(owner) = FieldOwner::of_record(record) else {
        return SELECTION_ON_OPAQUE_TYPE.to_owned().wrap_some();
    };
    if let Err(message) = check_plugin_field(db, client, owner, field) {
        return message;
    }
    let incomplete = field_parents(db, client, owner, field)
        .iter()
        .any(|parent| {
            parent
                .as_ref()
                .is_none_or(|parent| match_parent(parent, record).is_some())
        });
    if incomplete {
        return None;
    }
    let incomplete = record
        .entity_name()
        .is_some_and(|entity| !every_key_parsed(db, client, entity).dereference());
    if incomplete {
        return None;
    }
    if plugin_config_has_error(db) {
        return None;
    }
    format!("Field `{record}.{field}` is not defined.").wrap_some()
}

pub(crate) type TypeArguments<TName = EntityNameWrapper> =
    Result<WithSpan<Box<TypeArgumentList<TName>>>, ()>;

fn written_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    written: Option<&TypeArguments>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<Vec<IsoType>> {
    let Some(list) = written else {
        return Vec::new().wrap_some();
    };
    resolve_type_arguments(list.as_ref().ok()?.item.as_ref(), |annotation| {
        resolve_type_with(db, client, scope, annotation, report)
    })
    .ok()?
    .into_iter()
    .collect::<Result<Vec<_>, _>>()
    .ok()
}

/// An argument that has an error is not bound, and none is bound when their
/// number is wrong.
pub(crate) fn bind_written_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    mut selected: SelectedField,
    written: Option<&TypeArguments>,
) -> SelectedField {
    let slots = written
        .and_then(|list| list.as_ref().ok())
        .map(|list| list.item.0.reference());
    if let Ok(own) = field_type_parameters(db, client, selected.field)
        && let Some(slots) = slots
        && slots.len() == own.len()
    {
        own.iter().zip(slots.iter()).for_each(|(name, slot)| {
            if let Ok(item) = slot.item.as_ref()
                && let Ok(argument) = record_type(db, client, scope, item.item.reference())
            {
                selected.bindings.insert(name.dereference(), argument.to());
            }
        });
    }
    selected
}

struct Instantiation {
    type_arguments: Vec<FieldType>,
    selected: SelectedField,
}

fn instantiate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: SelectedField,
    written: Option<&TypeArguments>,
    own: Vec<IsoType>,
    report: &mut impl FnMut(String),
) -> Option<Instantiation> {
    let SelectedField {
        field,
        mut bindings,
    } = selected;
    let own_parameters = field_type_parameters(db, client, field).as_ref().ok()?;
    if own_parameters.len() != own.len() {
        let every_parameter_parsed =
            every_field_type_parameter_parsed(db, client, field).dereference();
        let declared = own_parameters.len();
        shorter_list_is_complete(own.len(), written, declared, every_parameter_parsed)?;
        report(format!(
            "Wrong number of type arguments: `{}` takes {declared}, and this selection passes {}.",
            field.selectable,
            own.len()
        ));
        return None;
    }
    let parent_parameters = parent_type_parameters(db, client, field).as_ref().ok()?;
    if parent_parameters.len() != bindings.len() {
        return None;
    }
    let mut type_arguments = parent_parameters
        .iter()
        .map(|name| bindings.get(name).cloned())
        .collect::<Option<Vec<_>>>()?;
    let own = own.into_iter().map(FieldType::from);
    bindings.extend(own_parameters.iter().copied().zip(own.clone()));
    type_arguments.extend(own);
    Instantiation {
        type_arguments,
        selected: SelectedField { field, bindings },
    }
    .wrap_some()
}

pub struct SelectionDetails {
    pub type_arguments: Vec<FieldType>,
    /// `None` also for a field whose declared type is `_`.
    pub type_: Option<FieldType>,
}

pub(crate) fn selection_details<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    selected: SelectedField,
    type_arguments: Option<&TypeArguments>,
) -> Option<SelectionDetails> {
    let own = written_arguments(db, client, scope, type_arguments, &mut |_| {})?;
    let applied = instantiate(db, client, selected, type_arguments, own, &mut |_| {})?;
    SelectionDetails {
        type_: match selectable_kind(db, client, applied.selected.field) {
            Ok(SelectableKind::To(_)) => {
                selected_type(db, client, applied.selected.reference()).ok()
            }
            Ok(SelectableKind::Opaque) | Err(_) => None,
        },
        type_arguments: applied.type_arguments,
    }
    .wrap_some()
}

fn resolve_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    name: WithSpan<SelectableName>,
    replaceable: Option<ReplaceableSelection<'_>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<SelectedField> {
    let record = parent.type_;
    let selected = selected_field(db, client, record, name.item);
    if selected.is_none()
        && let Some(message) = unmatched(db, client, parent, name.item)
    {
        report(Diagnostic {
            code_actions: replaceable
                .into_iter()
                .flat_map(|selection| {
                    let created = selection
                        .complete
                        .and_then(|selection| field_to_create(db, client, record, selection));
                    selections_in_other_fields(db, client, record, name.item, selection)
                        .chain(created.map(QuickFix::CreateField))
                })
                .collect(),
            ..Diagnostic::new(message, LiteralSpan(name.location))
        });
    }
    selected
}

pub(crate) struct ResolvedSelection {
    pub type_arguments: Vec<FieldType>,
    /// The parameters whose position is known.
    pub parameters: Vec<ArgumentDefinition<FieldType>>,
    pub record: DiagnosticResult<Option<FieldType>>,
}

/// `None` when `parent` has no such field. The resolved selection is `None`
/// when the type arguments or the type parameters of the field have an error.
pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    parent: ParentType<'_>,
    selection: &Selection,
    replaceable: Option<ReplaceableSelection<'_>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(SelectableKey, Option<ResolvedSelection>)> {
    let written = selection.type_arguments.as_ref();
    let own = written_arguments(db, client, scope, written, report);
    let name = selection.name.map(|name| name.0.unchecked_conversion());
    let selected = resolve_on_record(db, client, parent, name, replaceable, report)?;
    let field = selected.field;
    let applied = own.and_then(|own| {
        instantiate(db, client, selected, written, own, &mut |message| {
            report(Diagnostic::new(message, LiteralSpan(name.location)));
        })
    });
    let resolved = applied.and_then(|applied| resolved_selection(db, client, applied));
    (field, resolved).wrap_some()
}

fn resolved_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    applied: Instantiation,
) -> Option<ResolvedSelection> {
    let field = applied.selected.field;
    let parameters = field_argument_definitions(db, client, field)
        .as_ref()
        .ok()?
        .iter()
        .map(|definition| ArgumentDefinition {
            name: definition.name,
            type_: applied.selected.substitute(definition.type_.reference()),
            source: definition.source.clone(),
        })
        .collect();
    let record = selected_target(db, client, applied.selected.reference()).transpose();
    ResolvedSelection {
        type_arguments: applied.type_arguments,
        parameters,
        record,
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::SelectableName;
    use iso_types::{FieldType, root_type};
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{overlapping_definitions, selected_field, unmatched};
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::validation::ParentType;
    use crate::{ClientId, CompilationProfile, IsographDb, SelectableKey, field_parent};

    static MOVES: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn key_after_a_move<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> Option<SelectableKey> {
        MOVES.fetch_add(1, Ordering::SeqCst);
        let root = FieldType::from(root_type());
        selected_field(db, client, root.reference(), name).map(|selected| selected.field)
    }

    #[test]
    fn a_reader_of_a_field_does_not_run_after_its_literal_moves() {
        let key = key("Root", "a");
        let field = "iso(`field Root.a`)";
        let mut db = db_with(&[("src/a.ts", field)]);
        key_after_a_move(db.reference(), CLIENT, key.selectable);
        let moved = format!("iso(`field Root.b`)\n{field}");
        db.insert_disk_file(source_path("src/a.ts"), moved);
        let selected = key_after_a_move(db.reference(), CLIENT, key.selectable);
        assert_eq!(selected.dereference(), key.wrap_some());
        assert_eq!(MOVES.load(Ordering::SeqCst), 1);
    }

    static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn lookup_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        key: SelectableKey,
    ) -> usize {
        LOOKUPS.fetch_add(1, Ordering::SeqCst);
        let definitions = field_parent(db, client, key)
            .iter()
            .flat_map(|parent| overlapping_definitions(db, client, parent, key.selectable));
        let root = FieldType::from(root_type());
        let selected = selected_field(db, client, root.reference(), key.selectable);
        selected.iter().count() + definitions.count()
    }

    #[test]
    fn a_reader_of_a_field_does_not_run_after_its_name_is_defined_on_another_entity() {
        let key = key("Root", "id");
        let mut db = db_with(&[
            ("src/pet.ts", "iso(`entity Pet`)"),
            ("src/z.ts", "iso(`field Root.id`)"),
        ]);
        assert_eq!(lookup_count(db.reference(), CLIENT, key), &2);
        db.insert_disk_file(source_path("src/a.ts"), "iso(`field Pet.id`)".to_owned());
        assert_eq!(lookup_count(db.reference(), CLIENT, key), &2);
        assert_eq!(LOOKUPS.load(Ordering::SeqCst), 1);
    }

    static MISSES: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn message_of_an_unknown_field<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> Option<String> {
        MISSES.fetch_add(1, Ordering::SeqCst);
        let root = FieldType::from(root_type());
        let root = ParentType {
            type_: root.reference(),
            type_source: None,
            enum_layers: &[],
        };
        unmatched(db, client, root, name)
    }

    #[test]
    fn the_check_of_an_unknown_field_does_not_run_after_another_name_is_defined() {
        let name = key("Root", "missing").selectable;
        let mut db = db_with(&[("src/pet.ts", "iso(`entity Pet`)")]);
        let message = "Field `Root.missing` is not defined."
            .to_owned()
            .wrap_some();
        assert_eq!(
            message_of_an_unknown_field(db.reference(), CLIENT, name),
            &message
        );
        db.insert_disk_file(source_path("src/a.ts"), "iso(`field Pet.other`)".to_owned());
        assert_eq!(
            message_of_an_unknown_field(db.reference(), CLIENT, name),
            &message
        );
        assert_eq!(MISSES.load(Ordering::SeqCst), 1);
    }
}
