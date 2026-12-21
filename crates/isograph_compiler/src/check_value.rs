use std::collections::{BTreeMap, BTreeSet};

use crate::resolve_selection::resolve_field_type;
use common_lang_types::{EntityName, ValueKeyName, VariableName};
use indexmap::set::Slice;
use intern::string_key::Intern;
use iso_types::{IsoType, NamedEntity, Parameter, Payload, Shape, TypeParameterName};
use isograph_parser::{
    ConstructorPayload, NonConstantValue, ObjectLiteral, ParseError, Selection, ValueType,
    VariantValue, WrappedValue, items_that_parsed,
};
use prelude::{Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};

use crate::declaration::{annotation_is_unparsed, check_parsed_annotations, parse_error_in};
use crate::number::finite_number;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, Constructor,
    ConstructorShapeMismatch, IsographDb, LiteralMismatch, MissingFieldArgument, NameMismatch,
    ObjectArgumentValue, QualifiedVariant, SelectableKey, TooManyFieldArguments,
    UndeclaredVariableError, ValidationError, VariableTypeMismatch, VariantArgumentValue,
    WrapperArgumentValue, WrittenTypeMismatch, WrittenValueType, entity_shape,
    field_argument_definitions,
};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) field: SelectableKey,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

pub(crate) fn field_scope<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    type_parameters: &'a Slice<TypeParameterName>,
    parse_errors: &'a [WithSpan<ParseError>],
) -> Scope<'a> {
    Scope {
        field,
        type_parameters,
        variables: field_argument_definitions(db, client, field)
            .as_deref()
            .ok(),
        parse_errors,
    }
}

pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectableKey,
    declared: &[Parameter],
    selection: &Selection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let passed = selection
        .arguments
        .as_ref()
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default();
    let unparsed = selection
        .arguments
        .as_ref()
        .and_then(|list| parse_error_in(list.location, scope.parse_errors));
    if unparsed.is_none() {
        declared.iter().skip(passed.len()).for_each(|definition| {
            report(
                ValidationError::MissingFieldArgument(MissingFieldArgument {
                    field: selected,
                    variable: definition.name,
                })
                .with_span(selection.name.location),
            );
        });
    }
    passed.iter().skip(declared.len()).for_each(|argument| {
        report(
            ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                field: selected,
                declared: declared.len(),
                passed: passed.len(),
            })
            .with_span(argument.location),
        );
    });
    let checked = if unparsed.is_none() && passed.len() == declared.len() {
        Vec::with_capacity(passed.len()).wrap_some()
    } else {
        None
    };
    passed
        .iter()
        .zip(declared)
        .fold(checked, |values, (argument, definition)| {
            let slot = argument.item.as_ref().ok()?;
            let value = check_value(
                db,
                client,
                scope,
                selected,
                slot.item.item.0.reference(),
                definition.type_.reference(),
                report,
            )?;
            let mut values = values?;
            values.push(value);
            values.wrap_some()
        })
}

fn check_value<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectableKey,
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<ArgumentValue<VariableName>> {
    let mut literal = |found: EntityName| {
        if let IsoType::Entity(entity) = expected
            && entity.name() == found
        {
            return entity.arguments().wrap_some();
        }
        report(
            ValidationError::LiteralMismatch(LiteralMismatch {
                found,
                expected: expected.clone(),
            })
            .with_span(value.location),
        );
        None
    };
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let Some(definition) = scope
                .variables?
                .iter()
                .find(|definition| definition.name == variable.0)
            else {
                report(
                    ValidationError::UndeclaredVariable(UndeclaredVariableError {
                        field: scope.field,
                        variable: variable.0,
                    })
                    .with_span(value.location),
                );
                return None;
            };
            let variable_type = definition.type_.as_ref().ok()?;
            if variable_type != expected {
                report(
                    ValidationError::VariableTypeMismatch(VariableTypeMismatch {
                        field: scope.field,
                        variable: variable.0,
                        variable_type: variable_type.clone(),
                        selected,
                        expected: expected.clone(),
                    })
                    .with_span(value.location),
                );
                return None;
            }
            ArgumentValue::Variable(variable.0)
        }
        NonConstantValue::String(string) => {
            literal("String".intern().to())?;
            ArgumentValue::String(string.0)
        }
        NonConstantValue::Number(number) => {
            literal("Number".intern().to())?;
            if let Err(error) = finite_number(number.dereference()) {
                report(ValidationError::NotFinite(error).with_span(value.location));
                return None;
            }
            ArgumentValue::Number(number.0)
        }
        NonConstantValue::Boolean(boolean) => {
            literal("Boolean".intern().to())?;
            ArgumentValue::Boolean(boolean.0)
        }
        NonConstantValue::Entity(entity) => {
            let name = entity.entity.item.name.item.0;
            let (named, arguments, written) = check_entity(
                db,
                client,
                entity.entity.reference(),
                scope,
                value.location,
                expected,
                report,
            )?;
            let payload = entity.payload.as_ref().ok()?;
            let mismatch = match (named.shape.reference(), payload.item.reference()) {
                (
                    Shape::Struct(Payload::Wrapper(declared)),
                    ConstructorPayload::Wrapped(wrapped),
                ) => {
                    let applied = named.applied_type(declared, arguments)?;
                    let payload = check_wrapped(
                        Constructor::Entity(written),
                        wrapped,
                        payload.location,
                        report,
                        |payload, report| {
                            check_value(
                                db,
                                client,
                                scope,
                                selected,
                                payload,
                                applied.reference(),
                                report,
                            )
                        },
                    )?;
                    return ArgumentValue::Wrapper(
                        WrapperArgumentValue {
                            entity: name,
                            declared_payload: declared.clone(),
                            payload,
                        }
                        .boxed(),
                    )
                    .wrap_some();
                }
                (Shape::Struct(Payload::Record(keys)), ConstructorPayload::Record(record)) => {
                    let entries = check_record(
                        record,
                        keys,
                        value.location,
                        scope.parse_errors,
                        report,
                        |child, declared, report| {
                            let applied = named.applied_type(declared, arguments)?;
                            check_value(
                                db,
                                client,
                                scope,
                                selected,
                                child,
                                applied.reference(),
                                report,
                            )
                        },
                    )?;
                    return ArgumentValue::Object(ObjectArgumentValue {
                        entity: name,
                        entries,
                    })
                    .wrap_some();
                }
                (Shape::Struct(Payload::Wrapper(_)), ConstructorPayload::Record(_)) => {
                    ConstructorShapeMismatch::Wrapper(Constructor::Entity(written))
                }
                (Shape::Struct(Payload::Record(_)), ConstructorPayload::Wrapped(_)) => {
                    ConstructorShapeMismatch::Record(written)
                }
                (Shape::Enum(_), _) => ConstructorShapeMismatch::Enum(written),
                (Shape::Opaque, _) if name == "Array".intern().to::<EntityName>() => {
                    ConstructorShapeMismatch::List(written)
                }
                (Shape::Opaque, _) => ConstructorShapeMismatch::Opaque(written),
            };
            report(ValidationError::ConstructorShape(mismatch).with_span(value.location));
            return None;
        }
        NonConstantValue::Variant(variant) => {
            let (named, arguments, written) = check_entity(
                db,
                client,
                variant.entity.reference(),
                scope,
                value.location,
                expected,
                report,
            )?;
            let checked = check_variant(
                variant,
                value.location,
                named,
                arguments,
                written,
                report,
                |payload, ty, report| check_value(db, client, scope, selected, payload, ty, report),
            )?;
            ArgumentValue::Variant(checked.boxed())
        }
        NonConstantValue::List(list) => {
            let element = literal("Array".intern().to())?.first()?;
            let items = list.0.iter().fold(
                Vec::with_capacity(list.0.len()).wrap_some(),
                |items, slot| {
                    let slot = slot.item.as_ref().ok()?;
                    let item = check_value(
                        db,
                        client,
                        scope,
                        selected,
                        slot.item.item.value.reference(),
                        element,
                        report,
                    )?;
                    let mut items = items?;
                    items.push(item);
                    items.wrap_some()
                },
            )?;
            ArgumentValue::List(items)
        }
    }
    .wrap_some()
}

fn check_entity<'db, 'ty, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: &WithSpan<ValueType>,
    scope: Scope<'_>,
    location: Span,
    expected: &'ty IsoType,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, &'ty [IsoType], WrittenValueType)> {
    let name = written.item.name;
    let found = if written.item.arguments.is_none() {
        WrittenValueType::Name(name.item.0)
    } else {
        if annotation_is_unparsed(written, scope.parse_errors).is_some() {
            check_parsed_annotations(written, scope.parse_errors, &mut |parsed| {
                let _ = resolve_field_type(db, client, scope.type_parameters, parsed, report);
            });
            return None;
        }
        let IsoType::Entity(applied) =
            resolve_field_type(db, client, scope.type_parameters, written, report).ok()?
        else {
            return None;
        };
        WrittenValueType::Applied(applied)
    };
    let named = entity_shape(db, client, name.item.0)
        .inspect_err(|problem| report(problem.validation_error().with_span(name.location)))
        .ok()?;
    let arguments = match (expected, found.reference()) {
        (IsoType::Entity(ty), WrittenValueType::Name(name)) if ty.name() == name.dereference() => {
            ty.arguments()
        }
        (IsoType::Entity(ty), WrittenValueType::Applied(applied)) if ty == applied => {
            ty.arguments()
        }
        _ => {
            report(match found {
                WrittenValueType::Name(found) => ValidationError::NameMismatch(NameMismatch {
                    found,
                    expected: expected.clone(),
                })
                .with_span(name.location),
                WrittenValueType::Applied(found) => {
                    ValidationError::WrittenTypeMismatch(WrittenTypeMismatch {
                        found,
                        expected: expected.clone(),
                    })
                    .with_span(location)
                }
            });
            return None;
        }
    };
    (named, arguments, found).wrap_some()
}

fn check_variant<TReport: FnMut(WithSpan<ValidationError>)>(
    variant: &VariantValue,
    location: Span,
    named: &NamedEntity,
    arguments: &[IsoType],
    written: WrittenValueType,
    report: &mut TReport,
    mut check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &IsoType,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<VariantArgumentValue<VariableName>> {
    let member = variant.variant.as_ref().ok()?;
    let name = variant.entity.item.name.item.0;
    let qualified = QualifiedVariant {
        entity: written,
        variant: member.item.0,
    };
    let declared = match named.shape.reference() {
        Shape::Enum(variants) => variants.get(qualified.variant.reference()),
        Shape::Struct(_) => None,
        Shape::Opaque => {
            let error = if name == "Array".intern().to::<EntityName>() {
                ConstructorShapeMismatch::List(qualified.entity)
            } else {
                ConstructorShapeMismatch::Opaque(qualified.entity)
            };
            report(ValidationError::ConstructorShape(error).with_span(location));
            return None;
        }
    };
    let Some(declared) = declared else {
        report(ValidationError::UnknownVariant(qualified).with_span(member.location));
        return None;
    };
    let payload = match (declared, variant.payload.as_ref()) {
        (None, None) => None,
        (None, Some(_)) => {
            report(
                ValidationError::ConstructorShape(ConstructorShapeMismatch::Unit(qualified))
                    .with_span(location),
            );
            return None;
        }
        (Some(_), None) => {
            report(
                ValidationError::ConstructorShape(ConstructorShapeMismatch::Wrapper(
                    Constructor::Variant(qualified),
                ))
                .with_span(location),
            );
            return None;
        }
        (Some(ty), Some(wrapped)) => {
            let applied = named.applied_type(ty, arguments)?;
            check_wrapped(
                Constructor::Variant(qualified),
                wrapped.item.reference(),
                wrapped.location,
                report,
                |payload, report| check(payload, applied.reference(), report),
            )?
            .wrap_some()
        }
    };
    VariantArgumentValue {
        entity: name,
        variant: member.item.0,
        payload,
    }
    .wrap_some()
}

fn check_wrapped<TReport: FnMut(WithSpan<ValidationError>)>(
    name: Constructor,
    wrapped: &WrappedValue,
    location: Span,
    report: &mut TReport,
    mut check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<ArgumentValue<VariableName>> {
    let slots = wrapped.0.as_slice();
    if let [only] = slots {
        return check(only.item.as_ref().ok()?.item.item.0.reference(), report);
    }
    if slots
        .iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
    {
        let location = slots.get(1).map_or(location, |second| second.location);
        report(
            ValidationError::ConstructorShape(ConstructorShapeMismatch::Wrapper(name))
                .with_span(location),
        );
    }
    items_that_parsed(slots).for_each(|item| {
        check(item.item.0.reference(), report);
    });
    None
}

fn check_record<TReport: FnMut(WithSpan<ValidationError>)>(
    record: &ObjectLiteral,
    keys: &BTreeMap<ValueKeyName, IsoType>,
    location: Span,
    parse_errors: &[WithSpan<ParseError>],
    report: &mut TReport,
    mut check: impl FnMut(
        &WithSpan<NonConstantValue>,
        &IsoType,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<BTreeMap<ValueKeyName, ArgumentValue<VariableName>>> {
    let mut seen = BTreeSet::new();
    let mut entries = items_that_parsed(record.0.reference()).fold(
        BTreeMap::new().wrap_some(),
        |entries, entry| {
            let name = entry.item.name;
            let key = name.item.0;
            if insert_into_set_if_unique(&mut seen, key).is_err() {
                report(ValidationError::DuplicateObjectKey(key).with_span(name.location));
                return None;
            }
            let Some(declared) = keys.get(key.reference()) else {
                report(ValidationError::UnknownKey(key).with_span(name.location));
                return None;
            };
            let value = check(entry.item.value.reference(), declared, report)?;
            let mut entries = entries?;
            entries.insert(key, value);
            entries.wrap_some()
        },
    );
    if parse_error_in(location, parse_errors).is_some() {
        return None;
    }
    keys.keys()
        .filter(|key| !seen.contains(key.dereference()))
        .for_each(|key| {
            report(ValidationError::MissingKey(key.dereference()).with_span(location));
            entries = None;
        });
    entries
}
