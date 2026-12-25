use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, SelectableName, VariantName};
use indexmap::set::Slice;
use intern::string_key::Intern;
use iso_types::{
    ARRAY, EntityName, EntityType, IsoType, NamedEntity, TypeParameterName, match_parent,
};
use iso_value_check::{ConstructorShape, MemberNames, unknown_variant_message};
use isograph_parser::{Selection, TypeAnnotation, TypeArgumentList};
use nonempty::NonEmpty;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::declaration::{constructor_shape, resolve_type_arguments, resolve_type_with};
use crate::declaration_index::{DeclaredName, literals_declaring};
use crate::field_declaration::parent_parameters;
use crate::schema::{literal_item, selectable_name_locations};
use crate::selectable_definition::definitions_in_item;
use crate::validation::{EnumSelection, NonEnumType, ParentType, expected_enum_message};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, DefinitionLocation, IsographDb, LiteralId,
    LiteralSpan, SelectableKey, field_argument_definitions, field_parent, field_target, field_type,
    field_type_parameters,
};

pub(crate) use crate::field_key::field_key;

fn wildcard_payload_parameter() -> TypeParameterName {
    "the wildcard payload".intern().to()
}

fn entity_type(parent: ParentType<'_>, selection: EnumSelection) -> Result<&EntityType, String> {
    let found = match parent.type_ {
        IsoType::Entity(entity) => return entity.wrap_ok(),
        IsoType::Parameter(name) if name.dereference() == wildcard_payload_parameter() => {
            NonEnumType::WildcardPayload
        }
        IsoType::Parameter(name) => NonEnumType::Parameter(name.dereference()),
    };
    expected_enum_message(parent, found.reference(), selection).wrap_err()
}

pub(crate) fn enum_variants<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    selection: EnumSelection,
    report: &mut impl FnMut(String),
) -> Option<&'db MemberNames<VariantName, Option<()>>> {
    let record = entity_type(parent, selection).map_err(&mut *report).ok()?;
    let named = constructor_shape(db, client, record.name()).as_ref().ok()?;
    let non_enum = match named.shape.reference() {
        ConstructorShape::Enum(variants) => return variants.wrap_some(),
        ConstructorShape::Wrapper(_) | ConstructorShape::Record(_) => NonEnumType::Struct,
        ConstructorShape::Opaque if record.name() == *ARRAY => NonEnumType::List,
        ConstructorShape::Opaque => NonEnumType::Opaque,
    };
    report(expected_enum_message(
        parent,
        non_enum(record.clone()).reference(),
        selection,
    ));
    None
}

pub(crate) fn wildcard_payload(
    variants: &BTreeMap<VariantName, Option<()>>,
    named: &BTreeSet<VariantName>,
) -> Result<IsoType, VariantName> {
    if let Some((unit, _)) = variants
        .iter()
        .find(|(name, payload)| payload.is_none() && !named.contains(*name))
    {
        return unit.dereference().wrap_err();
    }
    // A field's type arguments cannot name the payload of any wildcard.
    IsoType::Parameter(wildcard_payload_parameter()).wrap_ok()
}

pub(crate) fn resolve_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    variant: VariantName,
    report: &mut impl FnMut(String),
) -> Option<(common_lang_types::EntityName, Option<IsoType>)> {
    let selection = EnumSelection::Variant(variant);
    let record = entity_type(parent, selection).map_err(&mut *report).ok()?;
    if let MemberNames::Complete(names) = enum_variants(db, client, parent, selection, report)?
        && !names.contains_key(variant.reference())
    {
        report(unknown_variant_message(record, variant));
        return None;
    }
    let entity = record.name();
    let member = crate::EntityMember {
        entity,
        member: crate::MemberName::Variant(variant),
    };
    let (declared, crate::MemberType::Variant((_, payload))) =
        crate::member_type(db, client, member).as_ref()?
    else {
        return None;
    };
    let applied = match payload {
        None => None,
        Some(ty) => {
            let bindings =
                match_parent(IsoType::Entity(declared.clone()).reference(), parent.type_)?;
            ty.substitute(bindings.reference()).wrap_some()
        }
    };
    (entity, applied).wrap_some()
}

/// The entity of the parent, or `None` when the parent can be a type parameter,
/// which matches every record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnresolvedParent(pub Option<EntityName>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyedField {
    pub key: SelectableKey,
    pub parent: IsoType,
    pub overlaps: Vec<FieldOverlap>,
}

/// An earlier field of the same name that a record can also match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldOverlap {
    /// The position of the earlier field in the fields of the name.
    pub earlier: usize,
    /// `None` when the two fields have the same key.
    pub record: Option<iso_types::CommonRecord>,
}

/// The parent of each field of a name, or why it has none.
pub(crate) type FieldParent = Result<KeyedField, UnresolvedParent>;

/// The parent type of the fields that `literal` defines. `None` when it
/// defines none.
#[memo]
pub(crate) fn literal_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<Result<IsoType, UnresolvedParent>> {
    let definition = definitions_in_item(literal_item(db, literal)?.item).next()?;
    definition
        .parent(db, literal.client)
        .map_err(|_| {
            let entity = definition.parent_name();
            let parameter = entity.unchecked_conversion::<TypeParameterName>();
            UnresolvedParent(
                if parent_parameters(definition).contains(parameter.reference()) {
                    None
                } else {
                    entity.wrap_some()
                },
            )
        })
        .wrap_some()
}

/// Has one item for each literal that declares `name`, in the order of
/// `literals_declaring`.
#[memo]
pub(crate) fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldParent> {
    let mut fields = Vec::new();
    let mut first_on_entity = BTreeMap::<Option<EntityName>, Vec<usize>>::new();
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .filter_map(|literal| literal_parent(db, literal.dereference()).as_ref())
        .for_each(|parent| {
            let field = parent.clone_err().map(|parent| {
                let entity = parent.entity_name();
                let on = |entity| first_on_entity.get(entity).into_iter().flatten().copied();
                // Two parents with different entities have no common record.
                let earlier = match entity {
                    Some(_) => on(&entity).chain(on(&None)).collect::<BTreeSet<_>>(),
                    None => first_on_entity.values().flatten().copied().collect(),
                };
                let field = keyed_field(name, parent.clone(), earlier, fields.as_slice());
                if field.overlaps.is_empty() {
                    first_on_entity
                        .entry(entity)
                        .or_default()
                        .push(fields.len());
                }
                field
            });
            fields.push(field);
        });
    fields
}

/// Each literal that declares `name`, with its item of `fields_named`.
fn fields_with_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> impl Iterator<Item = (LiteralId, &FieldParent)> {
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .copied()
        .zip(fields_named(db, client, name))
}

/// `earlier` holds positions in `fields`.
fn keyed_field(
    name: SelectableName,
    parent: IsoType,
    earlier: BTreeSet<usize>,
    fields: &[FieldParent],
) -> KeyedField {
    let key = field_key(name, parent.reference());
    let overlaps = earlier
        .into_iter()
        .filter_map(|earlier| {
            let first = fields.get(earlier)?.as_ref().ok()?;
            let record = if first.key == key {
                None
            } else {
                iso_types::common_record(first.parent.reference(), parent.reference())?.wrap_some()
            };
            FieldOverlap { earlier, record }.wrap_some()
        })
        .collect();
    KeyedField {
        key,
        parent,
        overlaps,
    }
}

/// The fields called `name` without the ones that an earlier field excludes.
pub(crate) fn first_fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> impl Iterator<Item = &KeyedField> {
    fields_named(db, client, name)
        .iter()
        .flatten()
        .filter(|field| field.overlaps.is_empty())
}

/// The fields called `name` that a record of `entity` can match. `entity` is
/// `None` for a record whose type is a type parameter.
#[memo]
fn fields_on_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: Option<EntityName>,
    name: SelectableName,
) -> Vec<(SelectableKey, IsoType)> {
    first_fields_named(db, client, name)
        .filter(|field| {
            let parent = field.parent.entity_name();
            parent.is_none() || parent == entity
        })
        .map(|field| (field.key, field.parent.clone()))
        .collect()
}

/// The literals that define the field of `key`, the first definition first.
/// When the parent of `key` does not resolve, the literals with this key.
#[memo]
pub(crate) fn literals_of_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Vec<LiteralId> {
    let first = fields_named(db, client, key.selectable)
        .iter()
        .position(|field| field.as_ref().is_ok_and(|field| field.key == key));
    fields_with_literals(db, client, key.selectable)
        .enumerate()
        .filter(|(index, (literal, field))| match (first, field) {
            (Some(first), Ok(field)) => {
                index.dereference() == first
                    || field
                        .overlaps
                        .iter()
                        .any(|overlap| overlap.earlier == first)
            }
            (None, Err(_)) => literal_item(db, literal.dereference())
                .and_then(|source| source.selectable(key.selectable))
                .is_some_and(|source| source.item.key(None) == key),
            (Some(_), Err(_)) | (None, Ok(_)) => false,
        })
        .map(|(_, (literal, _))| literal)
        .collect()
}

/// The earlier definitions of a name that exclude its definition in `literal`,
/// each with the record that both match. The record is `None` when the two
/// have the same key.
#[memo]
pub(crate) fn earlier_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: SelectableName,
) -> Vec<(LiteralId, Option<iso_types::CommonRecord>)> {
    let literals = literals_declaring(db, literal.client, DeclaredName::Selectable(name));
    fields_with_literals(db, literal.client, name)
        .find(|(candidate, _)| candidate == literal.reference())
        .into_iter()
        .flat_map(|(_, field)| field)
        .flat_map(|field| field.overlaps.iter())
        .filter_map(|overlap| {
            (
                literals.get(overlap.earlier)?.dereference(),
                overlap.record.clone(),
            )
                .wrap_some()
        })
        .collect()
}

pub fn overlapping_field_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    name: SelectableName,
) -> impl Iterator<Item = DefinitionLocation> {
    let parent = field_parent(db, client, key).as_ref().ok();
    fields_with_literals(db, client, name)
        .filter_map(move |(literal, other)| {
            iso_types::common_record(parent?, other.as_ref().ok()?.parent.reference())?;
            selectable_name_locations(db, literal, name).wrap_some()
        })
        .flatten()
}

/// The field called `name` that `record` matches.
pub(crate) fn selected_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: SelectableName,
) -> Option<(SelectableKey, BTreeMap<TypeParameterName, IsoType>)> {
    fields_on_entity(db, client, record.entity_name(), name)
        .iter()
        .find_map(|(key, parent)| {
            match_parent(parent, record).map(|bindings| (key.dereference(), bindings))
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

fn parents_text(parents: &NonEmpty<IsoType>) -> impl std::fmt::Display + '_ {
    std::fmt::from_fn(move |f| {
        write!(f, "`{}`", parents.head)?;
        parents
            .tail
            .iter()
            .enumerate()
            .try_for_each(|(index, parent)| {
                let separator = if index + 1 == parents.tail.len() {
                    " and "
                } else {
                    ", "
                };
                write!(f, "{separator}`{parent}`")
            })
    })
}

/// `None` when a declaration that can match the record or define its member has
/// an error, which is reported where it is written.
fn unmatched<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    field: SelectableName,
) -> Option<String> {
    let candidates = fields_named(db, client, field);
    if candidates.iter().any(|candidate| match candidate.as_ref() {
        Ok(keyed) => match_parent(keyed.parent.reference(), record).is_some(),
        Err(unresolved) => unresolved.0.is_none() || unresolved.0 == record.entity_name(),
    }) {
        return None;
    }
    let incomplete = record.entity_name().is_some_and(|entity| {
        matches!(
            constructor_shape(db, client, entity),
            Err(_)
                | Ok(NamedEntity {
                    shape: ConstructorShape::Record(MemberNames::Incomplete(_)),
                    ..
                })
        )
    });
    if incomplete {
        return None;
    }
    let parents = NonEmpty::collect(
        first_fields_named(db, client, field).map(|candidate| candidate.parent.clone()),
    );
    match parents {
        None => format!("Field `{record}.{field}` is not defined."),
        Some(parents) => format!(
            "`{field}` is on {}, and this record's type is `{record}`.",
            parents_text(parents.reference())
        ),
    }
    .wrap_some()
}

pub(crate) type TypeArguments = Result<WithSpan<Box<TypeArgumentList>>, ()>;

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
    .ok()
}

struct Instantiation {
    type_arguments: Vec<IsoType>,
    bindings: BTreeMap<TypeParameterName, IsoType>,
}

fn instantiate<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    mut bindings: BTreeMap<TypeParameterName, IsoType>,
    own: Vec<IsoType>,
    report: &mut impl FnMut(String),
) -> Option<Instantiation> {
    let types = field_type_parameters(db, client, field).as_ref().ok()?;
    if types.own.len() != own.len() {
        report(format!(
            "Wrong number of type arguments: `{}` takes {}, and this selection passes {}.",
            field.selectable,
            types.own.len(),
            own.len()
        ));
        return None;
    }
    if types.parent.len() != bindings.len() {
        return None;
    }
    let mut type_arguments = types
        .parent
        .iter()
        .map(|name| bindings.get(name).cloned())
        .collect::<Option<Vec<_>>>()?;
    types
        .own
        .iter()
        .copied()
        .zip(own.iter())
        .try_for_each(|(name, ty)| {
            prelude::vacant_entry_if_unique(&mut bindings, name)
                .ok()?
                .insert(ty.clone());
            ().wrap_some()
        })?;
    type_arguments.extend(own);
    Instantiation {
        type_arguments,
        bindings,
    }
    .wrap_some()
}

pub struct SelectionDetails {
    pub type_arguments: Vec<IsoType>,
    /// The type of the field.
    pub type_: Option<IsoType>,
    /// The type of the records that a nested selection reads.
    pub target: Option<IsoType>,
}

pub(crate) fn selection_details<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    key: SelectableKey,
    bindings: BTreeMap<TypeParameterName, IsoType>,
    type_arguments: Option<&TypeArguments>,
) -> Option<SelectionDetails> {
    let own = written_arguments(db, client, scope, type_arguments, &mut |_| {})?;
    let applied = instantiate(db, client, key, bindings, own, &mut |_| {})?;
    let substitute = |ty: &DiagnosticResult<Option<IsoType>>| {
        let ty = ty.as_ref().ok()?.as_ref()?;
        ty.substitute(applied.bindings.reference()).wrap_some()
    };
    SelectionDetails {
        type_: substitute(field_type(db, client, key)),
        target: substitute(field_target(db, client, key)),
        type_arguments: applied.type_arguments,
    }
    .wrap_some()
}

fn resolve_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: WithSpan<SelectableName>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(SelectableKey, BTreeMap<TypeParameterName, IsoType>)> {
    let selected = selected_field(db, client, record, name.item);
    if selected.is_none()
        && let Some(message) = unmatched(db, client, record, name.item)
    {
        report(Diagnostic::new(message, LiteralSpan(name.location)));
    }
    selected
}

pub(crate) struct ResolvedSelection {
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
    /// `None` when an argument definition of the field did not parse.
    pub parameters: Option<Vec<ArgumentDefinition>>,
    pub record: DiagnosticResult<Option<IsoType>>,
}

pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    record: &IsoType,
    selection: &Selection,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<ResolvedSelection> {
    let own = written_arguments(db, client, scope, selection.type_arguments.as_ref(), report);
    let name = selection.name.map(|name| name.0.unchecked_conversion());
    let (field, bindings) = resolve_on_record(db, client, record, name, report)?;
    let applied = instantiate(db, client, field, bindings, own?, &mut |message| {
        report(Diagnostic::new(message, LiteralSpan(name.location)));
    })?;
    let substitute = |ty: &IsoType| ty.substitute(applied.bindings.reference());
    let parameters = field_argument_definitions(db, client, field)
        .as_ref()
        .ok()
        .map(|definitions| {
            definitions
                .iter()
                .map(|definition| ArgumentDefinition {
                    name: definition.name,
                    type_: definition.type_.clone_err().map(substitute),
                })
                .collect()
        });
    let record = field_target(db, client, field)
        .as_ref()
        .map(|target| target.as_ref().map(substitute))
        .map_err(Clone::clone);
    ResolvedSelection {
        field,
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
    use intern::string_key::Intern;
    use iso_types::{IsoType, root_type};
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{earlier_definitions, fields_named, literals_of_field, selected_field};
    use crate::schema::field_names_on_entity;
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, LiteralId, SelectableKey};

    static FIELD_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn field_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> usize {
        FIELD_READS.fetch_add(1, Ordering::SeqCst);
        fields_named(db, client, name).len()
    }

    #[test]
    fn a_reader_of_a_field_does_not_run_after_its_literal_moves() {
        let name = "a".intern().to::<SelectableName>();
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a`)")]);
        field_count(db.reference(), CLIENT, name);
        db.insert_disk_file(source_path("src/a.ts"), "\niso(`field Root.a`)".to_owned());
        field_count(db.reference(), CLIENT, name);
        assert_eq!(FIELD_READS.load(Ordering::SeqCst), 1);
    }

    static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn lookups<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        literal: LiteralId,
        key: SelectableKey,
        record: IsoType,
    ) -> usize {
        LOOKUPS.fetch_add(1, Ordering::SeqCst);
        let client = literal.client;
        let selected = selected_field(db, client, record.reference(), key.selectable);
        selected.iter().count()
            + literals_of_field(db, client, key).len()
            + earlier_definitions(db, literal, key.selectable).len()
            + field_names_on_entity(db, client, record.entity_name()).len()
    }

    #[test]
    fn a_reader_of_a_field_does_not_run_after_a_field_with_its_name_is_added_on_another_entity() {
        let mut db = db_with(&[
            ("src/pet.ts", "iso(`entity Pet`)"),
            ("src/z.ts", "iso(`field Root.id`)"),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/z.ts"),
            index: 0,
        };
        let key = key("Root", "id");
        assert_eq!(lookups(db.reference(), literal, key, root_type()), &3);
        db.insert_disk_file(source_path("src/a.ts"), "iso(`field Pet.id`)".to_owned());
        assert_eq!(lookups(db.reference(), literal, key, root_type()), &3);
        assert_eq!(LOOKUPS.load(Ordering::SeqCst), 1);
    }
}
