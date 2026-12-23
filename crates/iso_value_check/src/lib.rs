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
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
pub use value_error::{
    ArgumentError, Constructor, ConstructorShapeMismatch, LiteralMismatch, NameMismatch,
    QualifiedVariant, ValueError, WrittenTypeMismatch, WrittenValueType,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A member of this name can be in text that did not parse.")]
pub struct UnparsedMemberError;

impl<K: Ord, V> MemberNames<K, V> {
    pub fn get(&self, name: &K) -> Result<Option<&V>, UnparsedMemberError> {
        match self {
            Self::Complete(members) => members.get(name).wrap_ok(),
            Self::Incomplete(members) => members.get(name).map(Some).ok_or(UnparsedMemberError),
        }
    }
}

/// The variables that the body of a declaration can use.
pub type Variables = MemberNames<VariableName, Result<IsoType, ParameterTypeError>>;

pub fn check_arguments<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: &Variables,
    parse_errors: &[WithSpan<ParseError>],
    declared: &[ArgumentDefinition],
    selection: &Selection,
    report: &mut TReport,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ArgumentError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let passed = selection
        .arguments
        .as_ref()
        .map_or_else(Default::default, |list| list.item.0.as_slice());
    let unparsed = selection
        .arguments
        .as_ref()
        .and_then(|list| parse_error_in(list.location, parse_errors));
    if unparsed.is_none() {
        declared.iter().skip(passed.len()).for_each(|definition| {
            emit(
                report,
                ArgumentError::MissingFieldArgument(definition.name)
                    .with_span(selection.name.location),
            );
        });
    }
    passed.iter().skip(declared.len()).for_each(|argument| {
        emit(
            report,
            ArgumentError::TooManyFieldArguments((declared.len(), passed.len()))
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
            let type_ = definition.type_.as_ref().ok();
            let value = check_value(
                variables,
                parse_errors,
                slot.item.item.0.reference(),
                type_,
                resolve,
                &|report, error| emit(report, error.map(ArgumentError::Value)),
                report,
            )?;
            type_?;
            let mut values = values?;
            values.push(value);
            values.wrap_some()
        })
}

/// Checks each value that a selection passes to parameters that are not known.
pub fn check_argument_values<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: &Variables,
    parse_errors: &[WithSpan<ParseError>],
    selection: &Selection,
    report: &mut TReport,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
) {
    selection
        .arguments
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|argument| {
            check_value(
                variables,
                parse_errors,
                argument.item.0.reference(),
                None,
                resolve,
                emit,
                report,
            );
        });
}

fn check_value<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: &Variables,
    parse_errors: &[WithSpan<ParseError>],
    value: &WithSpan<NonConstantValue>,
    expected: Option<&IsoType>,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<ArgumentValue<VariableName>> {
    let check = |child: &WithSpan<NonConstantValue>, ty: Option<&IsoType>, report: &mut TReport| {
        check_value(variables, parse_errors, child, ty, resolve, emit, report)
    };
    let visit_wrapped = |wrapped: &WrappedValue, report: &mut TReport| {
        items_that_parsed(wrapped.0.reference()).for_each(|slot| {
            check(slot.item.0.reference(), None, report);
        });
    };
    let mut literal = |found: EntityName| {
        let expected = expected?;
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
            let Some(variable_type) = variables.get(variable.0.reference()).ok()? else {
                emit(
                    report,
                    ValueError::UndeclaredVariable(variable.0).with_span(value.location),
                );
                return None;
            };
            let variable_type = variable_type.as_ref().ok()?;
            let expected = expected?;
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
            if expected.is_some() {
                literal("Number".intern().to())?;
            }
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
            let visit_children = |report: &mut TReport| {
                if let Ok(payload) = entity.payload.as_ref() {
                    match payload.item.reference() {
                        ConstructorPayload::Wrapped(wrapped) => visit_wrapped(wrapped, report),
                        ConstructorPayload::Record(record) => {
                            items_that_parsed(record.0.reference()).for_each(|slot| {
                                check(slot.item.value.reference(), None, report);
                            });
                        }
                    }
                }
            };
            let Some((named, written, member_type)) = resolve(entity.entity.reference(), report)
            else {
                visit_children(report);
                return None;
            };
            let arguments = check_entity(
                entity.entity.item.name.location,
                value.location,
                expected,
                written.reference(),
                emit,
                report,
            )?;
            let payload = entity.payload.as_ref().ok()?;
            let mismatch = match (named.shape.reference(), payload.item.reference()) {
                (ConstructorShape::Wrapper(declared), ConstructorPayload::Wrapped(wrapped)) => {
                    let applied = declared
                        .as_ref()
                        .and_then(|ty| payload_type(named, ty, arguments));
                    let payload = check_wrapped(
                        Constructor::Entity(written),
                        wrapped,
                        payload.location,
                        applied.as_deref(),
                        emit,
                        report,
                        check,
                    )?;
                    let declared = declared.as_ref()?;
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
                            let applied = key
                                .and_then(|key| member_type(MemberName::Key(key)))
                                .and_then(|ty| payload_type(named, ty, arguments));
                            let value = check(child, applied.as_deref(), report);
                            applied.and(value)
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
            visit_children(report);
            return None;
        }
        NonConstantValue::Variant(variant) => {
            let visit_children = |report: &mut TReport| {
                if let Some(wrapped) = variant.payload.as_ref() {
                    visit_wrapped(wrapped.item.reference(), report);
                }
            };
            let Some((named, written, member_type)) = resolve(variant.entity.reference(), report)
            else {
                visit_children(report);
                return None;
            };
            let arguments = check_entity(
                variant.entity.item.name.location,
                value.location,
                expected,
                written.reference(),
                emit,
                report,
            )?;
            let Some(member) = check_variant(
                variant.as_ref().with_span(value.location),
                named.shape.reference(),
                written.reference(),
                emit,
                report,
            ) else {
                visit_children(report);
                return None;
            };
            let payload = if let Some(wrapped) = variant.payload.as_ref() {
                let applied = member_type(MemberName::Variant(member))
                    .and_then(|ty| payload_type(named, ty, arguments));
                check_wrapped(
                    Constructor::Variant(QualifiedVariant {
                        entity: written,
                        variant: member,
                    }),
                    wrapped.item.reference(),
                    wrapped.location,
                    applied.as_deref(),
                    emit,
                    report,
                    check,
                )?
                .wrap_some()
            } else {
                None
            };
            ArgumentValue::Variant(
                VariantArgumentValue {
                    entity: variant.entity.item.name.item.0,
                    variant: member,
                    payload,
                }
                .boxed(),
            )
        }
        NonConstantValue::List(list) => {
            let element = match expected {
                Some(_) => literal("Array".intern().to())?.first(),
                None => None,
            };
            let items = list.0.iter().fold(
                element.map(|_| Vec::with_capacity(list.0.len())),
                |items, slot| {
                    let slot = slot.item.as_ref().ok()?;
                    let item = check(slot.item.item.value.reference(), element, report)?;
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

fn payload_type<'a>(
    named: &NamedEntity<ConstructorShape>,
    declared: &'a IsoType,
    arguments: &[IsoType],
) -> Option<Cow<'a, IsoType>> {
    fn concrete(ty: &IsoType) -> Option<()> {
        match ty {
            IsoType::Entity(entity) => entity.arguments().iter().try_for_each(concrete),
            IsoType::Parameter(_) => None,
        }
    }

    if arguments.is_empty() {
        if !named.type_parameters.is_empty() {
            concrete(declared)?;
        }
        Cow::Borrowed(declared).wrap_some()
    } else {
        named.applied_type(declared, arguments).map(Cow::Owned)
    }
}

fn check_entity<'ty, TReport>(
    name: Span,
    location: Span,
    expected: Option<&'ty IsoType>,
    found: &'ty WrittenValueType,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<&'ty [IsoType]> {
    let Some(expected) = expected else {
        return match found {
            WrittenValueType::Name(_) => [].as_slice().wrap_some(),
            WrittenValueType::Applied(ty) => ty.arguments().wrap_some(),
        };
    };
    let arguments = match (expected, found) {
        (IsoType::Entity(ty), WrittenValueType::Name(name)) if ty.name() == name.dereference() => {
            ty.arguments()
        }
        (IsoType::Entity(ty), WrittenValueType::Applied(applied)) if ty == applied => {
            ty.arguments()
        }
        _ => {
            emit(
                report,
                match found.clone() {
                    WrittenValueType::Name(found) => ValueError::NameMismatch(NameMismatch {
                        found,
                        expected: expected.clone(),
                    })
                    .with_span(name),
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
    arguments.wrap_some()
}

fn check_variant<TReport>(
    variant: WithSpan<&VariantValue>,
    shape: &ConstructorShape,
    written: &WrittenValueType,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<VariantName> {
    let WithSpan {
        item: variant,
        location,
    } = variant;
    let member = variant.variant.as_ref().ok()?;
    let name = variant.entity.item.name.item.0;
    let qualified = || QualifiedVariant {
        entity: written.clone(),
        variant: member.item.0,
    };
    let declared = match shape {
        ConstructorShape::Enum(variants) => variants.get(member.item.0.reference()).ok()?,
        ConstructorShape::Wrapper(_) | ConstructorShape::Record(_) => None,
        ConstructorShape::Opaque => {
            let error = if name == "Array".intern().to::<EntityName>() {
                ConstructorShapeMismatch::List(written.clone())
            } else {
                ConstructorShapeMismatch::Opaque(written.clone())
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
            ValueError::UnknownVariant(qualified()).with_span(member.location),
        );
        return None;
    };
    match (declared, variant.payload.as_ref()) {
        (None, None) | (Some(()), Some(_)) => member.item.0.wrap_some(),
        (None, Some(_)) => {
            emit(
                report,
                ValueError::ConstructorShape(ConstructorShapeMismatch::Unit(qualified()))
                    .with_span(location),
            );
            None
        }
        (Some(_), None) => {
            emit(
                report,
                ValueError::ConstructorShape(ConstructorShapeMismatch::Wrapper(
                    Constructor::Variant(qualified()),
                ))
                .with_span(location),
            );
            None
        }
    }
}

fn check_wrapped<TReport>(
    name: Constructor,
    wrapped: &WrappedValue,
    location: Span,
    expected: Option<&IsoType>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
    check: impl Fn(
        &WithSpan<NonConstantValue>,
        Option<&IsoType>,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<ArgumentValue<VariableName>> {
    let slots = wrapped.0.as_slice();
    if slots.len() != 1
        && slots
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
    let (first, extra) = slots.split_first()?;
    let checked = first
        .item
        .as_ref()
        .ok()
        .and_then(|slot| check(slot.item.item.0.reference(), expected, report));
    items_that_parsed(extra).for_each(|item| {
        check(item.item.0.reference(), None, report);
    });
    checked.filter(|_| extra.is_empty() && expected.is_some())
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
        Option<ValueKeyName>,
        &mut TReport,
    ) -> Option<ArgumentValue<VariableName>>,
) -> Option<BTreeMap<ValueKeyName, ArgumentValue<VariableName>>> {
    let mut seen = BTreeSet::new();
    let mut entries = items_that_parsed(record.0.reference()).fold(
        BTreeMap::new().wrap_some(),
        |entries, entry| {
            let name = entry.item.name;
            let key = name.item.0;
            let unique = insert_into_set_if_unique(&mut seen, key).inspect_err(|_| {
                emit(
                    report,
                    ValueError::DuplicateObjectKey(key).with_span(name.location),
                );
            });
            let known = match keys.get(key.reference()) {
                Ok(Some(())) => key.wrap_some(),
                Ok(None) => {
                    if unique.is_ok() {
                        emit(report, ValueError::UnknownKey(key).with_span(name.location));
                    }
                    None
                }
                Err(UnparsedMemberError) => None,
            };
            let value = check(entry.item.value.reference(), known, report)?;
            unique.ok()?;
            known?;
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
