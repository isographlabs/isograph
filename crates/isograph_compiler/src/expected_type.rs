use common_lang_types::EntityName;
use indexmap::set::Slice;
use iso_types::{ARRAY, EntityType, FieldType, TypeParameterName};
use iso_value_check::{WrittenValueType, constructed_type, fitting_type, is_known, variable_fits};
use isograph_parser::{
    NonConstantValueParent, ValueType, VariableDeclaration, WrappedValueParent, positioned_items,
};
use prelude::Postfix;
use span::WithSpan;

use crate::check_value::resolve_constructor;
use crate::entity_definition::{
    declared_variant, record_key_type, variant_payload, wrapper_payload,
};
use crate::resolve_selection::record_type;
use crate::schema::entity_names;
use crate::selectable_for_path::argument_type;
use crate::type_parameter_for_path::{type_parameters_around_value, variables_in_scope};
use crate::{ClientId, CompilationProfile, IsographDb};

pub fn expected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &NonConstantValueParent<'_>,
) -> Option<FieldType> {
    let type_parameters = type_parameters_around_value(parent);
    expected_type_with(db, client, type_parameters.as_slice(), parent)
}

fn expected_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    parent: &NonConstantValueParent<'_>,
) -> Option<FieldType> {
    match parent {
        NonConstantValueParent::Argument(argument) => {
            argument_type(db, client, type_parameters, argument)
        }
        NonConstantValueParent::List(item) => {
            let list = item.parent.parent.parent.reference();
            let expected = expected_type_with(db, client, type_parameters, list)?;
            let written = WrittenValueType::Name(*ARRAY);
            fitting_type(expected.reference(), written.reference())?
                .arguments()
                .first()
                .cloned()
        }
        NonConstantValueParent::ObjectEntry(entry) => {
            let value = entry.parent.parent.parent.reference();
            constructed_member_type(
                db,
                client,
                type_parameters,
                value.inner.entity.reference(),
                value.parent.reference(),
                |record| record_key_type(db, client, record, entry.inner.name.item.0).ok(),
            )
        }
        NonConstantValueParent::Payload(item) => {
            let wrapped = item.parent.parent.reference();
            // A constructor takes one value, so later values need no type.
            let first = positioned_items(wrapped.inner.0.as_slice()).next()?;
            if first.location != item.parent.inner.item.location {
                return None;
            }
            match wrapped.parent.reference() {
                WrappedValueParent::Entity(value) => constructed_member_type(
                    db,
                    client,
                    type_parameters,
                    value.inner.entity.reference(),
                    value.parent.reference(),
                    |record| wrapper_payload(db, client, record).ok(),
                ),
                WrappedValueParent::Variant(value) => {
                    let variant = value.inner.variant.as_ref().ok()?.item.0;
                    constructed_member_type(
                        db,
                        client,
                        type_parameters,
                        value.inner.entity.reference(),
                        value.parent.reference(),
                        |record| {
                            // A variant without a payload takes no value.
                            declared_variant(db, client, record.name(), variant)
                                .dereference()
                                .ok()???;
                            variant_payload(db, client, record, variant).ok()
                        },
                    )
                }
            }
        }
    }
}

fn constructed_member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    entity: &WithSpan<ValueType>,
    outer: &NonConstantValueParent<'_>,
    member: impl FnOnce(&EntityType<FieldType>) -> Option<FieldType>,
) -> Option<FieldType> {
    let (declared, written) =
        resolve_constructor(db, client, type_parameters, entity, &mut |_| {})?;
    let expected = match written.reference() {
        WrittenValueType::Applied(_) => None,
        WrittenValueType::Name(_) if declared.arguments().is_empty() => None,
        WrittenValueType::Name(_) => expected_type_with(db, client, type_parameters, outer)
            .filter(|expected| fitting_type(expected, written.reference()).is_some()),
    };
    let record = constructed_type(expected.as_ref(), declared.reference(), written.reference())?;
    member(record.reference()).filter(|ty| is_known(ty, expected.as_ref(), written.reference()))
}

/// A variable whose own type has an error fits.
pub fn variables_for_value<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &NonConstantValueParent<'a>,
    expected: Option<&FieldType>,
) -> impl Iterator<Item = &'a VariableDeclaration> {
    variables_in_scope(parent)
        .filter(move |(variable, type_parameters)| {
            expected.is_none_or(|expected| {
                let annotation = variable.type_.reference();
                record_type(db, client, type_parameters.as_slice(), annotation)
                    .map_or(true, |found| variable_fits(found.reference(), expected))
            })
        })
        .map(|(variable, _)| variable)
}

pub fn entities_for_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    expected: Option<&FieldType>,
) -> impl Iterator<Item = EntityName> {
    entity_names(db, client)
        .iter()
        .copied()
        .filter(move |name| {
            expected.is_none_or(|expected| {
                let written = WrittenValueType::Name(name.dereference());
                fitting_type(expected, written.reference()).is_some()
            })
        })
}
