mod argument_value;
mod number;
mod value_error;

pub use argument_value::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, ParameterTypeError,
    VariantArgumentValue, WrapperArgumentValue,
};
use intern::string_key::Intern;
use iso_types::{
    EntityName, IsoType, MemberName, NamedEntity, Parameter, Payload, Shape, ValueKeyName,
    VariableName, VariantName,
};
use isograph_parser::{
    ConstructorPayload, NonConstantValue, ObjectLiteral, ParseError, Selection, ValueType,
    VariantValue, WrappedValue, items_that_parsed, parse_error_in,
};
pub use number::NotFinite;
use number::finite_number;
use prelude::{Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};
use std::collections::{BTreeMap, BTreeSet};
pub use value_error::{
    Constructor, ConstructorShapeMismatch, LiteralMismatch, NameMismatch, QualifiedVariant,
    ValueError, WrittenTypeMismatch, WrittenValueType,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorShape {
    Opaque,
    Wrapper(Option<IsoType>),
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<()>>),
}

impl From<&Shape> for ConstructorShape {
    fn from(shape: &Shape) -> Self {
        match shape {
            Shape::Opaque => Self::Opaque,
            Shape::Struct(Payload::Wrapper(ty)) => Self::Wrapper(ty.clone().wrap_some()),
            Shape::Struct(Payload::Record(keys)) => Self::Record(MemberNames::Complete(
                keys.keys().copied().map(|key| (key, ())).collect(),
            )),
            Shape::Enum(variants) => Self::Enum(MemberNames::Complete(
                variants
                    .iter()
                    .map(|(name, payload)| (name.dereference(), payload.as_ref().map(|_| ())))
                    .collect(),
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberNames<K, V> {
    Complete(BTreeMap<K, V>),
    Incomplete(BTreeMap<K, V>),
}

impl<K: Ord, V> MemberNames<K, V> {
    fn get(&self, name: &K) -> Result<Option<&V>, ()> {
        match self {
            Self::Complete(members) => members.get(name).wrap_ok(),
            Self::Incomplete(members) => members.get(name).map(Some).ok_or(()),
        }
    }
}

pub fn check_arguments<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: Option<&[ArgumentDefinition]>,
    parse_errors: &[WithSpan<ParseError>],
    declared: &[ArgumentDefinition],
    selection: &Selection,
    report: &mut TReport,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let passed = selection
        .arguments
        .as_ref()
        .map(|list| list.item.0.as_slice())
        .unwrap_or_default();
    let unparsed = selection
        .arguments
        .as_ref()
        .and_then(|list| parse_error_in(list.location, parse_errors));
    if unparsed.is_none() {
        declared.iter().skip(passed.len()).for_each(|definition| {
            emit(
                report,
                ValueError::MissingFieldArgument(definition.name)
                    .with_span(selection.name.location),
            );
        });
    }
    passed.iter().skip(declared.len()).for_each(|argument| {
        emit(
            report,
            ValueError::TooManyFieldArguments((declared.len(), passed.len()))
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
                variables,
                parse_errors,
                slot.item.item.0.reference(),
                definition.type_.as_ref().ok()?,
                resolve,
                emit,
                report,
            )?;
            let mut values = values?;
            values.push(value);
            values.wrap_some()
        })
}

fn check_value<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: Option<&[ArgumentDefinition]>,
    parse_errors: &[WithSpan<ParseError>],
    value: &WithSpan<NonConstantValue>,
    expected: &IsoType,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<ArgumentValue<VariableName>> {
    let mut literal = |found: EntityName| {
        if let IsoType::Entity(entity) = expected
            && entity.name() == found
        {
            return entity.arguments().wrap_some();
        }
        emit(
            report,
            ValueError::LiteralMismatch(LiteralMismatch {
                found,
                expected: expected.clone(),
            })
            .with_span(value.location),
        );
        None
    };
    match value.item.reference() {
        NonConstantValue::Variable(variable) => {
            let Some(definition) = variables?
                .iter()
                .find(|definition| definition.name == variable.0)
            else {
                emit(
                    report,
                    ValueError::UndeclaredVariable(variable.0).with_span(value.location),
                );
                return None;
            };
            let variable_type = definition.type_.as_ref().ok()?;
            if variable_type != expected {
                emit(
                    report,
                    ValueError::VariableTypeMismatch((
                        Parameter {
                            name: variable.0,
                            type_: variable_type.clone(),
                        },
                        expected.clone(),
                    ))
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
                emit(
                    report,
                    ValueError::NotFinite(error).with_span(value.location),
                );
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
            let (named, arguments, written, member_type) = check_entity(
                entity.entity.reference(),
                value.location,
                expected,
                resolve,
                emit,
                report,
            )?;
            let payload = entity.payload.as_ref().ok()?;
            let mismatch = match (named.shape.reference(), payload.item.reference()) {
                (ConstructorShape::Wrapper(declared), ConstructorPayload::Wrapped(wrapped)) => {
                    let declared = declared.as_ref()?;
                    let applied = named.applied_type(declared, arguments)?;
                    let payload = check_wrapped(
                        Constructor::Entity(written),
                        wrapped,
                        payload.location,
                        emit,
                        report,
                        |payload, report| {
                            check_value(
                                variables,
                                parse_errors,
                                payload,
                                applied.reference(),
                                resolve,
                                emit,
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
                (ConstructorShape::Record(keys), ConstructorPayload::Record(record)) => {
                    let entries = check_record(
                        record,
                        keys,
                        value.location,
                        parse_errors,
                        emit,
                        report,
                        |child, key, report| {
                            let declared = member_type(MemberName::Key(key))?;
                            let applied = named.applied_type(declared, arguments)?;
                            check_value(
                                variables,
                                parse_errors,
                                child,
                                applied.reference(),
                                resolve,
                                emit,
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
                (ConstructorShape::Wrapper(_), ConstructorPayload::Record(_)) => {
                    ConstructorShapeMismatch::Wrapper(Constructor::Entity(written))
                }
                (ConstructorShape::Record(_), ConstructorPayload::Wrapped(_)) => {
                    ConstructorShapeMismatch::Record(written)
                }
                (ConstructorShape::Enum(_), _) => ConstructorShapeMismatch::Enum(written),
                (ConstructorShape::Opaque, _) if name == "Array".intern().to::<EntityName>() => {
                    ConstructorShapeMismatch::List(written)
                }
                (ConstructorShape::Opaque, _) => ConstructorShapeMismatch::Opaque(written),
            };
            emit(
                report,
                ValueError::ConstructorShape(mismatch).with_span(value.location),
            );
            return None;
        }
        NonConstantValue::Variant(variant) => {
            let (named, arguments, written, member_type) = check_entity(
                variant.entity.reference(),
                value.location,
                expected,
                resolve,
                emit,
                report,
            )?;
            let checked = check_variant(
                variant.as_ref().with_span(value.location),
                named.shape.reference(),
                written,
                emit,
                report,
                |payload, variant, report| {
                    let declared = member_type(MemberName::Variant(variant))?;
                    let applied = named.applied_type(declared, arguments)?;
                    check_value(
                        variables,
                        parse_errors,
                        payload,
                        applied.reference(),
                        resolve,
                        emit,
                        report,
                    )
                },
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
                        variables,
                        parse_errors,
                        slot.item.item.value.reference(),
                        element,
                        resolve,
                        emit,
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

fn check_entity<'db, 'ty, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    written: &WithSpan<ValueType>,
    location: Span,
    expected: &'ty IsoType,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<(
    &'db NamedEntity<ConstructorShape>,
    &'ty [IsoType],
    WrittenValueType,
    M,
)> {
    let name = written.item.name;
    let (named, found, member_type) = resolve(written, report)?;
    let arguments = match (expected, found.reference()) {
        (IsoType::Entity(ty), WrittenValueType::Name(name)) if ty.name() == name.dereference() => {
            ty.arguments()
        }
        (IsoType::Entity(ty), WrittenValueType::Applied(applied)) if ty == applied => {
            ty.arguments()
        }
        _ => {
            emit(
                report,
                match found {
                    WrittenValueType::Name(found) => ValueError::NameMismatch(NameMismatch {
                        found,
                        expected: expected.clone(),
                    })
                    .with_span(name.location),
                    WrittenValueType::Applied(found) => {
                        ValueError::WrittenTypeMismatch(WrittenTypeMismatch {
                            found,
                            expected: expected.clone(),
                        })
                        .with_span(location)
                    }
                },
            );
            return None;
        }
    };
    (named, arguments, found, member_type).wrap_some()
}

fn check_variant<TReport>(
    variant: WithSpan<&VariantValue>,
    shape: &ConstructorShape,
    written: WrittenValueType,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
    mut check: impl FnMut(
        &WithSpan<NonConstantValue>,
        VariantName,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<VariantArgumentValue<VariableName>> {
    let WithSpan {
        item: variant,
        location,
    } = variant;
    let member = variant.variant.as_ref().ok()?;
    let name = variant.entity.item.name.item.0;
    let qualified = QualifiedVariant {
        entity: written,
        variant: member.item.0,
    };
    let declared = match shape {
        ConstructorShape::Enum(variants) => variants.get(qualified.variant.reference()).ok()?,
        ConstructorShape::Wrapper(_) | ConstructorShape::Record(_) => None,
        ConstructorShape::Opaque => {
            let error = if name == "Array".intern().to::<EntityName>() {
                ConstructorShapeMismatch::List(qualified.entity)
            } else {
                ConstructorShapeMismatch::Opaque(qualified.entity)
            };
            emit(
                report,
                ValueError::ConstructorShape(error).with_span(location),
            );
            return None;
        }
    };
    let Some(declared) = declared else {
        emit(
            report,
            ValueError::UnknownVariant(qualified).with_span(member.location),
        );
        return None;
    };
    let payload = match (declared, variant.payload.as_ref()) {
        (None, None) => None,
        (None, Some(_)) => {
            emit(
                report,
                ValueError::ConstructorShape(ConstructorShapeMismatch::Unit(qualified))
                    .with_span(location),
            );
            return None;
        }
        (Some(_), None) => {
            emit(
                report,
                ValueError::ConstructorShape(ConstructorShapeMismatch::Wrapper(
                    Constructor::Variant(qualified),
                ))
                .with_span(location),
            );
            return None;
        }
        (Some(()), Some(wrapped)) => check_wrapped(
            Constructor::Variant(qualified),
            wrapped.item.reference(),
            wrapped.location,
            emit,
            report,
            |payload, report| check(payload, member.item.0, report),
        )?
        .wrap_some(),
    };
    VariantArgumentValue {
        entity: name,
        variant: member.item.0,
        payload,
    }
    .wrap_some()
}

fn check_wrapped<TReport>(
    name: Constructor,
    wrapped: &WrappedValue,
    location: Span,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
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
        emit(
            report,
            ValueError::ConstructorShape(ConstructorShapeMismatch::Wrapper(name))
                .with_span(location),
        );
    }
    items_that_parsed(slots).for_each(|item| {
        check(item.item.0.reference(), report);
    });
    None
}

fn check_record<TReport>(
    record: &ObjectLiteral,
    keys: &MemberNames<ValueKeyName, ()>,
    location: Span,
    parse_errors: &[WithSpan<ParseError>],
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
    mut check: impl FnMut(
        &WithSpan<NonConstantValue>,
        ValueKeyName,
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
                emit(
                    report,
                    ValueError::DuplicateObjectKey(key).with_span(name.location),
                );
                return None;
            }
            let Some(()) = keys.get(key.reference()).ok()? else {
                emit(report, ValueError::UnknownKey(key).with_span(name.location));
                return None;
            };
            let value = check(entry.item.value.reference(), key, report)?;
            let mut entries = entries?;
            entries.insert(key, value);
            entries.wrap_some()
        },
    );
    let MemberNames::Complete(keys) = keys else {
        return None;
    };
    if parse_error_in(location, parse_errors).is_some() {
        return None;
    }
    keys.keys()
        .filter(|key| !seen.contains(key.dereference()))
        .for_each(|key| {
            emit(
                report,
                ValueError::MissingKey(key.dereference()).with_span(location),
            );
            entries = None;
        });
    entries
}
