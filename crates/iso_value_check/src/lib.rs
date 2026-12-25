mod argument_value;
mod number;
mod value_error;

pub use argument_value::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, VariantArgumentValue,
    WrapperArgumentValue,
};
use intern::string_key::Intern;
use iso_types::{
    ARRAY, BOOLEAN, EntityName, IsoType, NUMBER, NamedEntity, Parameter, STRING, ValueKeyName,
    VariableName, VariantName,
};
use isograph_parser::{
    ArgumentList, ConstructorPayload, NonConstantValue, ObjectLiteral, ValueType, VariantValue,
    WrappedValue, every_item, items_that_parsed,
};
pub use number::{FiniteNumber, finite_number};
use prelude::{Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
pub use value_error::{ValueError, WrittenValueType};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorShape<TPayload = ()> {
    Opaque,
    Wrapper(TPayload),
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<TPayload>>),
}

impl<TPayload> ConstructorShape<TPayload> {
    pub fn without_payloads(self) -> ConstructorShape {
        match self {
            Self::Opaque => ConstructorShape::Opaque,
            Self::Wrapper(_) => ConstructorShape::Wrapper(()),
            Self::Record(keys) => ConstructorShape::Record(keys),
            Self::Enum(variants) => {
                ConstructorShape::Enum(variants.map(|payload| payload.map(|_| ())))
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberNames<K, V> {
    Complete(BTreeMap<K, V>),
    Incomplete(BTreeMap<K, V>),
}

impl<K: Ord, V> MemberNames<K, V> {
    /// The first member of this name that parsed.
    pub fn declared(&self, name: &K) -> Option<&V> {
        match self {
            Self::Complete(members) | Self::Incomplete(members) => members.get(name),
        }
    }

    /// `Err` when `name` can be a member that did not parse.
    fn get(&self, name: &K) -> Result<Option<&V>, ()> {
        match (self, self.declared(name)) {
            (Self::Incomplete(_), None) => ().wrap_err(),
            (_, declared) => declared.wrap_ok(),
        }
    }

    fn map<U>(self, map: impl Fn(V) -> U) -> MemberNames<K, U> {
        let map_all = |members: BTreeMap<K, V>| {
            members
                .into_iter()
                .map(|(name, value)| (name, map(value)))
                .collect()
        };
        match self {
            Self::Complete(members) => MemberNames::Complete(map_all(members)),
            Self::Incomplete(members) => MemberNames::Incomplete(map_all(members)),
        }
    }
}

/// The entity that a value names, and a way to look up each type in it.
pub struct Constructor<'db, W, K, V> {
    pub entity: &'db NamedEntity<ConstructorShape>,
    pub written: WrittenValueType,
    pub wrapper_payload: W,
    pub key_type: K,
    pub variant_payload: V,
}

/// `declared` is `None` when the parameters are not known. Each value is then
/// checked without an expected type. A missing argument is an error at `name`.
pub fn check_arguments<'db, TReport, W, K, V>(
    variables: Option<&[ArgumentDefinition]>,
    declared: Option<&[ArgumentDefinition]>,
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut TReport,
    resolve: &impl Fn(&WithSpan<ValueType>, &mut TReport) -> Option<Constructor<'db, W, K, V>>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
) -> Option<Vec<ArgumentValue<VariableName>>>
where
    W: Fn() -> Option<&'db IsoType>,
    K: Fn(ValueKeyName) -> Option<&'db IsoType>,
    V: Fn(VariantName) -> Option<&'db IsoType>,
{
    let passed = arguments.map_or_else(Default::default, |list| list.item.0.as_slice());
    let Some(declared) = declared else {
        items_that_parsed(passed).for_each(|argument| {
            check_value(
                variables,
                argument.item.0.reference(),
                None,
                resolve,
                emit,
                report,
            );
        });
        return None;
    };
    let arguments = every_item(passed);
    if let Some(arguments) = arguments.as_ref() {
        declared
            .iter()
            .skip(arguments.len())
            .for_each(|definition| {
                emit(
                    report,
                    ValueError::MissingFieldArgument(definition.name).with_span(name),
                );
            });
        arguments.iter().skip(declared.len()).for_each(|argument| {
            emit(
                report,
                ValueError::TooManyFieldArguments((declared.len(), arguments.len()))
                    .with_span(argument.location),
            );
        });
    }
    let checked = arguments
        .filter(|arguments| arguments.len() == declared.len())
        .map(|arguments| Vec::with_capacity(arguments.len()));
    passed
        .iter()
        .zip(declared)
        .fold(checked, |values, (argument, definition)| {
            let slot = argument.item.as_ref().ok()?;
            let type_ = definition.type_.as_ref().ok();
            let value = check_value(
                variables,
                slot.item.item.0.reference(),
                type_,
                resolve,
                emit,
                report,
            )?;
            type_?;
            let mut values = values?;
            values.push(value);
            values.wrap_some()
        })
}

fn check_value<'db, TReport, W, K, V>(
    variables: Option<&[ArgumentDefinition]>,
    value: &WithSpan<NonConstantValue>,
    expected: Option<&IsoType>,
    resolve: &impl Fn(&WithSpan<ValueType>, &mut TReport) -> Option<Constructor<'db, W, K, V>>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
    report: &mut TReport,
) -> Option<ArgumentValue<VariableName>>
where
    W: Fn() -> Option<&'db IsoType>,
    K: Fn(ValueKeyName) -> Option<&'db IsoType>,
    V: Fn(VariantName) -> Option<&'db IsoType>,
{
    let check = |child: &WithSpan<NonConstantValue>, ty: Option<&IsoType>, report: &mut TReport| {
        check_value(variables, child, ty, resolve, emit, report)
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
            ValueError::Message(wrong_type_message(found, expected)).with_span(value.location),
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
            literal(STRING.intern().to())?;
            ArgumentValue::String(string.0)
        }
        NonConstantValue::Number(number) => {
            if expected.is_some() {
                literal(NUMBER.intern().to())?;
            }
            finite_number(number.dereference())
                .map_err(|error| {
                    emit(
                        report,
                        ValueError::Message(error).with_span(value.location),
                    );
                })
                .ok()
                .map(ArgumentValue::Number)?
        }
        NonConstantValue::Boolean(boolean) => {
            literal(BOOLEAN.intern().to())?;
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
                                if let Ok(value) = slot.item.value.as_ref() {
                                    check(value, None, report);
                                }
                            });
                        }
                    }
                }
            };
            let Some(Constructor {
                entity: named,
                written,
                wrapper_payload,
                key_type,
                variant_payload: _,
            }) = resolve(entity.entity.reference(), report)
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
                (ConstructorShape::Wrapper(()), ConstructorPayload::Wrapped(wrapped)) => {
                    let declared = wrapper_payload();
                    let applied = declared.and_then(|ty| payload_type(named, ty, arguments));
                    let payload = check_wrapped(
                        written,
                        wrapped,
                        payload.location,
                        applied.as_ref(),
                        emit,
                        report,
                        check,
                    )?;
                    return ArgumentValue::Wrapper(
                        WrapperArgumentValue {
                            entity: name,
                            declared_payload: declared?.clone(),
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
                        emit,
                        report,
                        |child, key, report| {
                            let applied = key
                                .and_then(key_type.reference())
                                .and_then(|ty| payload_type(named, ty, arguments));
                            let value = check(child, applied.as_ref(), report);
                            applied.and(value)
                        },
                    )?;
                    return ArgumentValue::Object(ObjectArgumentValue {
                        entity: name,
                        entries,
                    })
                    .wrap_some();
                }
                (ConstructorShape::Wrapper(()), ConstructorPayload::Record(_)) => {
                    takes_one_value_message(written)
                }
                (ConstructorShape::Record(_), ConstructorPayload::Wrapped(_)) => format!(
                    "`{written}` is a record, so its value is written `{written} {{ <key>: <value> }}`."
                ),
                (ConstructorShape::Enum(_), _) => format!(
                    "`{written}` is an enum, so its value is one of its variants, `{written}.<Variant>`."
                ),
                (ConstructorShape::Opaque, _) => opaque_message(name, written.reference()),
            };
            emit(
                report,
                ValueError::Message(mismatch).with_span(value.location),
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
            let Some(Constructor {
                entity: named,
                written,
                variant_payload,
                wrapper_payload: _,
                key_type: _,
            }) = resolve(variant.entity.reference(), report)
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
                let applied =
                    variant_payload(member).and_then(|ty| payload_type(named, ty, arguments));
                check_wrapped(
                    format_args!("{written}.{member}"),
                    wrapped.item.reference(),
                    wrapped.location,
                    applied.as_ref(),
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
                Some(_) => literal(*ARRAY)?.first(),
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

/// `None` when the type depends on type arguments that are not known.
fn payload_type(
    named: &NamedEntity<ConstructorShape>,
    declared: &IsoType,
    arguments: &[IsoType],
) -> Option<IsoType> {
    if arguments.is_empty() {
        declared.substitute(BTreeMap::new().reference())
    } else {
        declared.with_arguments(named.type_parameters.as_ref(), arguments)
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
                match found {
                    WrittenValueType::Name(found) => ValueError::Message(format!(
                        "A value of `{found}` does not fit `{expected}`."
                    ))
                    .with_span(name),
                    WrittenValueType::Applied(found) => {
                        ValueError::Message(wrong_type_message(found, expected)).with_span(location)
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
    let variant_name = member.item.0;
    let declared = match shape {
        ConstructorShape::Enum(variants) => variants.get(member.item.0.reference()).ok()?,
        ConstructorShape::Wrapper(()) | ConstructorShape::Record(_) => None,
        ConstructorShape::Opaque => {
            emit(
                report,
                ValueError::Message(opaque_message(name, written)).with_span(location),
            );
            return None;
        }
    };
    let Some(declared) = declared else {
        emit(
            report,
            ValueError::Message(unknown_variant_message(written, variant_name))
                .with_span(member.location),
        );
        return None;
    };
    match (declared, variant.payload.as_ref()) {
        (None, None) | (Some(()), Some(_)) => member.item.0.wrap_some(),
        (None, Some(_)) => {
            emit(
                report,
                ValueError::Message(format!(
                    "`{written}.{variant_name}` takes no payload, so its value is written `{written}.{variant_name}`."
                ))
                .with_span(location),
            );
            None
        }
        (Some(_), None) => {
            emit(
                report,
                ValueError::Message(takes_one_value_message(format_args!(
                    "{written}.{variant_name}"
                )))
                .with_span(location),
            );
            None
        }
    }
}

fn wrong_type_message(found: impl Display, expected: impl Display) -> String {
    format!("A value of type `{found}` does not fit `{expected}`.")
}

fn takes_one_value_message(constructor: impl Display) -> String {
    format!("`{constructor}` takes one value, so it is written `{constructor}(<value>)`.")
}

pub fn unknown_variant_message(entity: impl Display, variant: VariantName) -> String {
    format!("`{entity}` declares no variant `{variant}`.")
}

fn opaque_message(name: EntityName, written: &WrittenValueType) -> String {
    if name == *ARRAY {
        format!("`{written}` is a list, so its value is written `[<items>]`.")
    } else {
        format!("`{written}` is an opaque entity, so it has no constructed value.")
    }
}

fn check_wrapped<TReport>(
    constructor: impl Display,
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
    if let Some(items) = every_item(slots)
        && items.len() != 1
    {
        let location = items.get(1).map_or(location, |second| second.location);
        emit(
            report,
            ValueError::Message(takes_one_value_message(constructor)).with_span(location),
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
                    ValueError::Message(format!(
                        "This object has more than one entry named `{key}`."
                    ))
                    .with_span(name.location),
                );
            });
            let known = match keys.get(key.reference()) {
                Ok(Some(())) => key.wrap_some(),
                Ok(None) => {
                    if unique.is_ok() {
                        emit(
                            report,
                            ValueError::Message(format!(
                                "The constructor of this record declares no key `{key}`."
                            ))
                            .with_span(name.location),
                        );
                    }
                    None
                }
                Err(()) => None,
            };
            let value = check(entry.item.value.as_ref().ok()?, known, report)?;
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
    every_item(record.0.reference())?;
    keys.keys()
        .filter(|key| !seen.contains(key.dereference()))
        .for_each(|key| {
            emit(
                report,
                ValueError::Message(format!("This record does not write the key `{key}`."))
                    .with_span(location),
            );
            entries = None;
        });
    entries
}
