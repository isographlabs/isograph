mod argument_value;
mod number;
mod value_error;

pub use argument_value::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, ParameterSource, VariantArgumentValue,
    WrapperArgumentValue,
};
use intern::string_key::Intern;
use iso_types::{
    ARRAY, BOOLEAN, EntityName, EntityType, IsoType, NUMBER, Parameter, STRING, ValueKeyName,
    VariableName, VariantName,
};
use isograph_parser::{
    ArgumentList, ConstructorPayload, NonConstantValue, ObjectLiteral, ValueType, VariantValue,
    WrappedValue, complete, every_item, items_that_parsed, positioned_items,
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

    /// `None` when `name` can be a member that did not parse.
    pub fn get(&self, name: &K) -> Option<Option<&V>> {
        match (self, self.declared(name)) {
            (Self::Incomplete(_), None) => None,
            (_, declared) => declared.wrap_some(),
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

/// The entity that a value names, its members, and the types of the members of
/// a record of that entity.
pub struct Constructor<S, D, W, K, V> {
    /// The entity with its own type parameters as the arguments.
    pub declared: EntityType,
    pub is_opaque: bool,
    pub written: WrittenValueType,
    /// `None` when nothing that parsed follows `struct` or `enum`.
    pub shape: S,
    /// Whether the entity declares a variant, and whether that variant has a
    /// payload. `Err` when the variant can be one that did not parse.
    pub variant: D,
    pub wrapper_payload: W,
    pub key_type: K,
    pub variant_payload: V,
}

/// `declared` holds the parameters whose position is known. `emit` returns
/// `None` for an error that it does not report. A missing argument is an error
/// at `name`. The result has a value for each parameter in `declared` that is
/// not a global.
pub fn check_arguments<'db, TReport, S, D, W, K, V>(
    variables: &[ArgumentDefinition],
    declared: &[ArgumentDefinition],
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut TReport,
    resolve: &impl Fn(&WithSpan<ValueType>, &mut TReport) -> Option<Constructor<S, D, W, K, V>>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
) -> Option<Vec<ArgumentValue<VariableName>>>
where
    S: Fn() -> Option<&'db ConstructorShape>,
    D: Fn(VariantName) -> Result<Option<Option<()>>, ()>,
    W: Fn(&EntityType) -> Option<IsoType>,
    K: Fn(&EntityType, ValueKeyName) -> Option<IsoType>,
    V: Fn(&EntityType, VariantName) -> Option<IsoType>,
{
    let passed = arguments.map_or_else(Default::default, |list| list.item.0.as_slice());
    let parameters = declared
        .iter()
        .filter(|definition| matches!(definition.source, Ok(ParameterSource::Caller)))
        .collect::<Vec<_>>();
    if complete(passed).is_some() {
        parameters.iter().skip(passed.len()).for_each(|definition| {
            emit(
                report,
                ValueError::MissingFieldArgument(definition.name).with_span(name),
            );
        });
    }
    let arguments = every_item(passed);
    if let Some(arguments) = arguments.as_ref() {
        arguments
            .iter()
            .skip(parameters.len())
            .for_each(|argument| {
                let too_many = emit(
                    report,
                    ValueError::TooManyFieldArguments((parameters.len(), arguments.len()))
                        .with_span(argument.location),
                );
                if too_many.is_none() {
                    let value = argument.item.0.reference();
                    check_value(variables, value, None, resolve, emit, report);
                }
            });
    }
    let checked = arguments
        .filter(|arguments| arguments.len() == parameters.len())
        .map(|arguments| Vec::with_capacity(arguments.len()));
    let positioned = positioned_items(passed).count();
    passed.iter().zip(parameters).enumerate().fold(
        checked,
        |values, (index, (argument, definition))| {
            let slot = argument.item.as_ref().ok()?;
            let type_ = definition
                .type_
                .as_ref()
                .ok()
                .filter(|_| index < positioned);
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
        },
    )
}

fn check_value<'db, TReport, S, D, W, K, V>(
    variables: &[ArgumentDefinition],
    value: &WithSpan<NonConstantValue>,
    expected: Option<&IsoType>,
    resolve: &impl Fn(&WithSpan<ValueType>, &mut TReport) -> Option<Constructor<S, D, W, K, V>>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
    report: &mut TReport,
) -> Option<ArgumentValue<VariableName>>
where
    S: Fn() -> Option<&'db ConstructorShape>,
    D: Fn(VariantName) -> Result<Option<Option<()>>, ()>,
    W: Fn(&EntityType) -> Option<IsoType>,
    K: Fn(&EntityType, ValueKeyName) -> Option<IsoType>,
    V: Fn(&EntityType, VariantName) -> Option<IsoType>,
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
        let written = WrittenValueType::Name(found);
        if let Some(entity) = fitting_type(expected, written.reference()) {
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
            let Some(definition) = variables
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
            if !variable_fits(variable_type, expected) {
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
                declared,
                is_opaque: _,
                written,
                shape,
                variant: _,
                wrapper_payload,
                key_type,
                variant_payload: _,
            }) = resolve(entity.entity.reference(), report)
            else {
                visit_children(report);
                return None;
            };
            let record_type = check_entity(
                entity.entity.item.name.location,
                value.location,
                expected,
                declared.reference(),
                written.reference(),
                emit,
                report,
            )?;
            let payload = entity.payload.as_ref().ok()?;
            let Some(shape) = shape() else {
                visit_children(report);
                return None;
            };
            let mismatch = match (shape, payload.item.reference()) {
                (ConstructorShape::Wrapper(()), ConstructorPayload::Wrapped(wrapped)) => {
                    let declared = wrapper_payload(declared.reference());
                    let applied = wrapper_payload(record_type)
                        .filter(|ty| is_known(ty, expected, written.reference()));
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
                            declared_payload: declared?.entity_name(),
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
                                .and_then(|key| key_type(record_type, key))
                                .filter(|ty| is_known(ty, expected, written.reference()));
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
                declared,
                is_opaque,
                written,
                shape: _,
                variant: declared_variant,
                variant_payload,
                wrapper_payload: _,
                key_type: _,
            }) = resolve(variant.entity.reference(), report)
            else {
                visit_children(report);
                return None;
            };
            let record_type = check_entity(
                variant.entity.item.name.location,
                value.location,
                expected,
                declared.reference(),
                written.reference(),
                emit,
                report,
            )?;
            let Some(member) = check_variant(
                variant.as_ref().with_span(value.location),
                is_opaque,
                declared_variant,
                written.reference(),
                emit,
                report,
            ) else {
                visit_children(report);
                return None;
            };
            let payload = if let Some(wrapped) = variant.payload.as_ref() {
                let applied = variant_payload(record_type, member)
                    .filter(|ty| is_known(ty, expected, written.reference()));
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

/// Whether the type of a member contains no type parameter that the value
/// leaves open. `Option.Some(3)` leaves `T` open when no type is expected.
pub fn is_known(ty: &IsoType, expected: Option<&IsoType>, written: &WrittenValueType) -> bool {
    match (expected, written) {
        (None, WrittenValueType::Name(_)) => ty.substitute(BTreeMap::new().reference()).is_some(),
        (Some(_), _) | (None, WrittenValueType::Applied(_)) => true,
    }
}

/// Whether a variable of type `variable` fits where a value of type `expected`
/// is needed.
pub fn variable_fits(variable: &IsoType, expected: &IsoType) -> bool {
    variable == expected
}

/// The type of a value that is written as `written` where a value of type
/// `expected` is needed. `None` when the value does not fit.
pub fn fitting_type<'a>(
    expected: &'a IsoType,
    written: &WrittenValueType,
) -> Option<&'a EntityType> {
    let IsoType::Entity(expected) = expected else {
        return None;
    };
    let fits = match written {
        WrittenValueType::Name(name) => name.dereference() == expected.name(),
        WrittenValueType::Applied(applied) => applied == expected,
    };
    if fits { expected.wrap_some() } else { None }
}

/// The type of a value that is written as `written`, an entity whose type is
/// `declared`. `None` when the value does not fit `expected`.
pub fn constructed_type<'a>(
    expected: Option<&'a IsoType>,
    declared: &'a EntityType,
    written: &'a WrittenValueType,
) -> Option<&'a EntityType> {
    match (expected, written) {
        (Some(expected), _) => fitting_type(expected, written),
        (None, WrittenValueType::Name(_)) => declared.wrap_some(),
        (None, WrittenValueType::Applied(applied)) => applied.wrap_some(),
    }
}

/// The type of the value. `None` after an error when it does not fit
/// `expected`.
fn check_entity<'ty, TReport>(
    name: Span,
    location: Span,
    expected: Option<&'ty IsoType>,
    declared: &'ty EntityType,
    found: &'ty WrittenValueType,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
    report: &mut TReport,
) -> Option<&'ty EntityType> {
    let ty = constructed_type(expected, declared, found);
    if let (None, Some(expected)) = (ty, expected) {
        emit(
            report,
            match found {
                WrittenValueType::Name(found) => {
                    ValueError::Message(format!("A value of `{found}` does not fit `{expected}`."))
                        .with_span(name)
                }
                WrittenValueType::Applied(found) => {
                    ValueError::Message(wrong_type_message(found, expected)).with_span(location)
                }
            },
        );
    }
    ty
}

fn check_variant<TReport>(
    variant: WithSpan<&VariantValue>,
    is_opaque: bool,
    declared: impl Fn(VariantName) -> Result<Option<Option<()>>, ()>,
    written: &WrittenValueType,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
    report: &mut TReport,
) -> Option<VariantName> {
    let WithSpan {
        item: variant,
        location,
    } = variant;
    let member = variant.variant.as_ref().ok()?;
    let name = variant.entity.item.name.item.0;
    let variant_name = member.item.0;
    if is_opaque {
        emit(
            report,
            ValueError::Message(opaque_message(name, written)).with_span(location),
        );
        return None;
    }
    let Some(declared) = declared(variant_name).ok()? else {
        emit(
            report,
            ValueError::Message(unknown_variant_message(written, variant_name))
                .with_span(member.location),
        );
        return None;
    };
    match (declared, variant.payload.as_ref()) {
        (None, None) | (Some(()), Some(_)) => variant_name.wrap_some(),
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
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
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
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>) -> Option<()>,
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
                Some(Some(())) => key.wrap_some(),
                Some(None) => {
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
                None => None,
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
    complete(record.0.reference())?;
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
