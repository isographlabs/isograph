use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, SelectableName, VariantName};
use indexmap::set::Slice;
use intern::string_key::Intern;
use iso_types::{EntityName, EntityType, IsoType, TypeParameterName, match_parent};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{ParseError, Selection, TypeAnnotation, TypeArgumentList, items_that_parsed};
use nonempty::NonEmpty;
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::declaration::{
    TypeResolutionError, annotation_is_unparsed, check_parsed_annotations, constructor_shape,
    resolve_type_arguments, resolve_type_with,
};
use crate::declaration_index::{DeclaredName, literals_declaring};
use crate::field_declaration::{
    field_header_diagnostic, field_header_problem, parameters_parsed, parent_parameters,
};
use crate::schema::{literal_item, selectable_name_location};
use crate::validation::ParentType;
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, DefinitionLocation, EnumSelection,
    ExpectedEnumError, IsographDb, LiteralId, NonEnumType, SelectableKey, UnknownSelectableError,
    ValidationError, entity_named, field_argument_definitions, field_target, field_type_parameters,
    parse_error_in,
};

pub(crate) use crate::field_key::field_key;

fn wildcard_payload_parameter() -> TypeParameterName {
    "the wildcard payload".intern().to()
}

fn entity_type(
    parent: ParentType<'_>,
    selection: EnumSelection,
) -> Result<&EntityType, ValidationError> {
    let found = match parent.type_ {
        IsoType::Entity(entity) => return entity.wrap_ok(),
        IsoType::Parameter(name) if name.dereference() == wildcard_payload_parameter() => {
            NonEnumType::WildcardPayload
        }
        IsoType::Parameter(name) => NonEnumType::Parameter(name.dereference()),
    };
    ValidationError::ExpectedEnum(ExpectedEnumError {
        type_source: parent.type_source,
        found,
        selection,
    })
    .wrap_err()
}

pub(crate) fn enum_variants<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    parent: ParentType<'_>,
    selection: EnumSelection,
    report: &mut impl FnMut(ValidationError),
) -> Option<&'db MemberNames<VariantName, Option<()>>> {
    let record = entity_type(parent, selection).map_err(&mut *report).ok()?;
    let named = constructor_shape(db, client, record.name()).as_ref().ok()?;
    let non_enum = match named.shape.reference() {
        ConstructorShape::Enum(variants) => return variants.wrap_some(),
        ConstructorShape::Wrapper(_) | ConstructorShape::Record(_) => NonEnumType::Struct,
        ConstructorShape::Opaque if record.name() == "Array".intern().to::<EntityName>() => {
            NonEnumType::List
        }
        ConstructorShape::Opaque => NonEnumType::Opaque,
    };
    report(ValidationError::ExpectedEnum(ExpectedEnumError {
        type_source: parent.type_source,
        found: non_enum(record.clone()),
        selection,
    }));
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
    report: &mut impl FnMut(ValidationError),
) -> Option<(common_lang_types::EntityName, Option<IsoType>)> {
    let selection = EnumSelection::Variant(variant);
    let record = entity_type(parent, selection).map_err(&mut *report).ok()?;
    if let MemberNames::Complete(names) = enum_variants(db, client, parent, selection, report)?
        && !names.contains_key(variant.reference())
    {
        report(ValidationError::UnknownVariant(crate::QualifiedVariant {
            entity: crate::WrittenValueType::Applied(record.clone()),
            variant,
        }));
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UnresolvedParent {
    pub diagnostic: Diagnostic,
    /// `None` when the parent can be a type parameter, which matches every
    /// record.
    pub entity: Option<EntityName>,
}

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

/// Has one item for each literal that declares `name`, in the order of
/// `literals_declaring`.
#[memo]
pub(crate) fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldParent> {
    let mut fields = Vec::new();
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .for_each(|source| {
            let declaration = source.item;
            let errors = source.parsed.errors.as_slice();
            let parameters = parent_parameters(declaration);
            let parameters_parsed =
                parameters_parsed(declaration.parent_type_parameters.as_ref(), errors);
            let unresolved = |problem: Option<ValidationError>| {
                let message = problem.map_or_else(
                    || format!("The parent of field `{name}` could not be resolved."),
                    |error| error.to_string(),
                );
                let entity = declaration.parent_name().item.0;
                UnresolvedParent {
                    diagnostic: Diagnostic::new(message, None),
                    entity: if parameters.contains(
                        entity
                            .unchecked_conversion::<TypeParameterName>()
                            .reference(),
                    ) || parameters_parsed.is_none()
                        && entity_named(db, client, entity).is_err()
                    {
                        None
                    } else {
                        entity.wrap_some()
                    },
                }
            };
            let parent = if parameters_parsed.is_some()
                && annotation_is_unparsed(declaration.parent_type.reference(), errors).is_none()
            {
                let mut problem = None;
                resolve_type_with(
                    db,
                    client,
                    parameters.as_slice(),
                    declaration.parent_type.reference(),
                    &mut |error| {
                        problem.get_or_insert(error.item);
                    },
                )
                .map(|parent| keyed_field(name, parent, fields.as_slice()))
                .map_err(|_| unresolved(problem))
            } else {
                unresolved(None).wrap_err()
            };
            fields.push(parent);
        });
    fields
}

/// Each literal that declares `name`, with its item of `fields_named`.
pub(crate) fn fields_with_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> impl Iterator<Item = (LiteralId, &FieldParent)> {
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .copied()
        .zip(fields_named(db, client, name))
}

fn keyed_field(name: SelectableName, parent: IsoType, earlier: &[FieldParent]) -> KeyedField {
    let key = field_key(name, parent.reference());
    let overlaps = earlier
        .iter()
        .enumerate()
        .filter_map(|(index, field)| {
            let first = field.as_ref().ok()?;
            if !first.overlaps.is_empty() {
                return None;
            }
            let record = if first.key == key {
                None
            } else {
                iso_types::common_record(first.parent.reference(), parent.reference())?.wrap_some()
            };
            FieldOverlap {
                earlier: index,
                record,
            }
            .wrap_some()
        })
        .collect();
    KeyedField {
        key,
        parent,
        overlaps,
    }
}

pub(crate) fn field_of_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<&KeyedField> {
    fields_named(db, client, key.selectable)
        .iter()
        .filter_map(|parent| parent.as_ref().ok())
        .find(|candidate| candidate.key == key)
}

pub fn overlapping_field_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    name: SelectableName,
) -> impl Iterator<Item = DefinitionLocation> {
    let parent = field_of_key(db, client, key).map(|field| field.parent.reference());
    fields_with_literals(db, client, name).filter_map(move |(literal, other)| {
        iso_types::common_record(parent?, other.as_ref().ok()?.parent.reference())?;
        selectable_name_location(db, literal)
    })
}

pub(crate) fn selected_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: SelectableName,
) -> Option<(SelectableKey, BTreeMap<TypeParameterName, IsoType>)> {
    fields_named(db, client, name)
        .iter()
        .filter_map(|parent| parent.as_ref().ok())
        .filter(|candidate| candidate.overlaps.is_empty())
        .find_map(|candidate| {
            match_parent(candidate.parent.reference(), record)
                .map(|bindings| (candidate.key, bindings))
        })
}

pub(crate) fn record_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, TypeResolutionError> {
    resolve_type_with(db, client, type_parameters, annotation, &mut |_| {})
}

pub(crate) fn resolve_field_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<crate::ValidationError>),
) -> Result<IsoType, TypeResolutionError> {
    check_parsed_annotations(
        db,
        client,
        type_parameters,
        annotation,
        parse_errors,
        report,
    )
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` is on {}, and this record's type is `{record}`.",
    parents_text(parents)
)]
pub struct ParentMismatch {
    pub field: SelectableName,
    pub parents: NonEmpty<IsoType>,
    pub record: IsoType,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Wrong number of type arguments: `{field}` takes {declared}, and this selection passes {passed}."
)]
pub struct SelectionTypeArgumentCountError {
    pub field: SelectableName,
    pub declared: usize,
    pub passed: usize,
}

/// `None` when a declaration that can match the record has an error, which is
/// reported where it is written.
fn unmatched<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    field: SelectableName,
) -> Option<ValidationError> {
    let candidates = fields_named(db, client, field);
    if candidates.iter().any(|candidate| match candidate.as_ref() {
        Ok(keyed) => match_parent(keyed.parent.reference(), record).is_some(),
        Err(unresolved) => unresolved.entity.is_none() || unresolved.entity == record.entity_name(),
    }) {
        return None;
    }
    let parents = NonEmpty::collect(
        candidates
            .iter()
            .filter_map(|candidate| candidate.as_ref().ok())
            .filter(|candidate| candidate.overlaps.is_empty())
            .map(|candidate| candidate.parent.clone()),
    );
    match parents {
        None => ValidationError::UnknownSelectable(UnknownSelectableError {
            record: record.clone(),
            field,
        }),
        Some(parents) => ValidationError::ParentMismatch(
            ParentMismatch {
                field,
                parents,
                record: record.clone(),
            }
            .boxed(),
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
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<IsoType>> {
    let Some(list) = written else {
        return Vec::new().wrap_some();
    };
    let list = list.as_ref().ok()?;
    if parse_error_in(list.location, errors).is_some() {
        items_that_parsed(list.item.0.reference()).for_each(|argument| {
            let _ = resolve_field_type(db, client, scope, argument, errors, report);
        });
        return None;
    }
    resolve_type_arguments(list.item.as_ref(), |annotation| {
        resolve_field_type(db, client, scope, annotation, errors, report)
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
    report: &mut impl FnMut(SelectionTypeArgumentCountError),
) -> Option<Instantiation> {
    let types = field_type_parameters(db, client, field).as_ref().ok()?;
    if types.own.len() != own.len() {
        if field_header_problem(db, client, field).is_none() {
            report(SelectionTypeArgumentCountError {
                field: field.selectable,
                declared: types.own.len(),
                passed: own.len(),
            });
        }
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
    let own = match type_arguments {
        None => Vec::new(),
        Some(list) => resolve_type_arguments(list.as_ref().ok()?.item.as_ref(), |annotation| {
            record_type(db, client, scope, annotation)
        })
        .ok()?,
    };
    let applied = instantiate(db, client, key, bindings, own, &mut |_| {})?;
    let target = field_target(db, client, key)
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .map(|target| target.substitute(applied.bindings.reference()));
    SelectionDetails {
        type_arguments: applied.type_arguments,
        target,
    }
    .wrap_some()
}

fn resolve_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: WithSpan<SelectableName>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(SelectableKey, BTreeMap<TypeParameterName, IsoType>)> {
    let selected = selected_field(db, client, record, name.item);
    if selected.is_none()
        && let Some(error) = unmatched(db, client, record, name.item)
    {
        report(error.with_span(name.location));
    }
    selected
}

/// `None` when the type contains a type parameter.
fn without_parameters(ty: &IsoType) -> Option<&IsoType> {
    let IsoType::Entity(entity) = ty else {
        return None;
    };
    entity
        .arguments()
        .iter()
        .try_for_each(|argument| without_parameters(argument).map(|_| ()))?;
    ty.wrap_some()
}

pub(crate) struct ResolvedSelection {
    pub field: SelectableKey,
    /// `Err` when the field's header has a mistake.
    pub type_arguments: DiagnosticResult<Vec<IsoType>>,
    /// `None` when the field's header has a mistake.
    pub parameters: Option<Vec<ArgumentDefinition>>,
    pub record: DiagnosticResult<Option<IsoType>>,
}

pub(crate) fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: &Slice<TypeParameterName>,
    record: &IsoType,
    selection: &Selection,
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<ResolvedSelection> {
    let own = written_arguments(
        db,
        client,
        scope,
        selection.type_arguments.as_ref(),
        errors,
        report,
    );
    let name = selection.name.map(|name| name.0.unchecked_conversion());
    let (field, bindings) = resolve_on_record(db, client, record, name, report)?;
    let applied = instantiate(db, client, field, bindings, own?, &mut |error| {
        report(ValidationError::SelectionTypeArgumentCount(error).with_span(name.location));
    });
    let target = field_target(db, client, field)
        .as_ref()
        .map_err(Clone::clone);
    if field_header_problem(db, client, field).is_some() {
        // The name of a shadowing type parameter can mean the entity.
        let bindings = applied.map(|applied| applied.bindings).filter(|bindings| {
            bindings
                .keys()
                .all(|name| entity_named(db, client, name.unchecked_conversion()).is_err())
        });
        let record = target.and_then(|target| {
            let Some(ty) = target else {
                return None.wrap_ok();
            };
            match bindings.as_ref() {
                Some(bindings) => ty.substitute(bindings).wrap_some(),
                None => without_parameters(ty).cloned(),
            }
            .map(Some)
            .ok_or_else(|| field_header_diagnostic(field))
        });
        return ResolvedSelection {
            field,
            type_arguments: field_header_diagnostic(field).wrap_err(),
            parameters: None,
            record,
        }
        .wrap_some();
    }
    let applied = applied?;
    let parameters = field_argument_definitions(db, client, field)
        .as_ref()
        .ok()?
        .iter()
        .map(|definition| ArgumentDefinition {
            name: definition.name,
            type_: definition
                .type_
                .as_ref()
                .map(|ty| ty.substitute(applied.bindings.reference()))
                .map_err(Postfix::dereference),
        })
        .collect::<Vec<_>>();
    let record = target.map(|target| {
        target
            .as_ref()
            .map(|ty| ty.substitute(applied.bindings.reference()))
    });
    ResolvedSelection {
        field,
        type_arguments: applied.type_arguments.wrap_ok(),
        parameters: parameters.wrap_some(),
        record,
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::SelectableName;
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::fields_named;
    use crate::test_profile::{CLIENT, db_with};
    use crate::{ClientId, CompilationProfile, IsographDb};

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
        db.insert_disk_file("src/a.ts".intern().to(), "\niso(`field Root.a`)".to_owned());
        field_count(db.reference(), CLIENT, name);
        assert_eq!(FIELD_READS.load(Ordering::SeqCst), 1);
    }
}
