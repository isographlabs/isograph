mod argument_value;
mod number;
mod value_error;

pub use argument_value::{
    ArgumentDefinition, ArgumentValue, ObjectArgumentValue, VariantArgumentValue,
    WrapperArgumentValue,
};
use common_lang_types::DiagnosticResult;
use intern::string_key::Intern;
use iso_types::{
    BuiltIn, EntityName, IsoType, MemberName, NamedEntity, Parameter, Payload, Shape, ValueKeyName,
    VariableName, VariantName, written_payload,
};
use isograph_parser::{
    ArgumentList, ConstructorPayload, ListItems, NonConstantValue, ObjectLiteral, ValueType,
    VariantValue, WrappedValue,
};
pub use number::{FiniteNumber, finite_number};
use prelude::{Postfix, insert_into_set_if_unique};
use span::{Span, WithSpan, WithSpanPostfix};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
pub use value_error::{ValueError, WrittenValueType};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstructorShape {
    Opaque,
    Wrapper(Option<IsoType>),
    Record(MemberNames<ValueKeyName, ()>),
    Enum(MemberNames<VariantName, Option<()>>),
}

impl From<&BuiltIn> for ConstructorShape {
    fn from(built_in: &BuiltIn) -> Self {
        match built_in.entity.shape.reference() {
            Shape::Opaque => Self::Opaque,
            Shape::Struct(Payload::Wrapper(ty)) => Self::Wrapper(ty.clone().wrap_some()),
            Shape::Struct(Payload::Record(keys)) => Self::Record(MemberNames::Complete(
                keys.keys().copied().map(|key| (key, ())).collect(),
            )),
            Shape::Enum(variants) => Self::Enum(MemberNames::Complete(
                variants
                    .iter()
                    .map(|(name, payload)| {
                        (name.dereference(), written_payload(payload).map(|_| ()))
                    })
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

/// The types of the variables that a selection can use.
pub type Variables = MemberNames<VariableName, DiagnosticResult<IsoType>>;

impl<K: Ord, V> MemberNames<K, V> {
    pub fn members(&self) -> &BTreeMap<K, V> {
        match self {
            Self::Complete(members) | Self::Incomplete(members) => members,
        }
    }

    fn get(&self, name: &K) -> Result<Option<&V>, ()> {
        match self {
            Self::Complete(members) => members.get(name).wrap_ok(),
            Self::Incomplete(members) => members.get(name).map(Some).ok_or(()),
        }
    }
}

/// An argument is checked without an expected type when its position or its
/// parameter is not known. A missing argument is an error at `name`.
pub fn check_arguments<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: &Variables,
    declared: &ListItems<ArgumentDefinition>,
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut TReport,
    resolve: &impl Fn(
        &WithSpan<ValueType>,
        &mut TReport,
    ) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType, M)>,
    emit: &impl Fn(&mut TReport, WithSpan<ValueError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let passed = arguments.map_or_else(|| Vec::new().wrap_some(), |list| list.item.complete());
    let parameters = declared.complete();
    if let Some(passed) = passed.as_ref() {
        declared
            .positioned()
            .iter()
            .skip(passed.len())
            .for_each(|definition| {
                emit(
                    report,
                    ValueError::MissingFieldArgument(definition.name).with_span(name),
                );
            });
    }
    let surplus = arguments
        .zip(parameters)
        .into_iter()
        .flat_map(|(list, parameters)| list.item.surplus(parameters.len()))
        .collect::<Vec<_>>();
    if let Some(parameters) = parameters {
        let count = parameters.len() + surplus.len();
        for argument in surplus.reference() {
            emit(
                report,
                ValueError::TooManyFieldArguments((parameters.len(), count))
                    .with_span(argument.location),
            );
        }
    }
    let positioned = arguments.map_or(0, |list| list.item.positioned().count());
    let types = declared
        .positioned()
        .iter()
        .take(positioned)
        .map(|definition| definition.type_.as_ref().ok())
        .chain(std::iter::repeat(None));
    let values = arguments
        .into_iter()
        .flat_map(|list| {
            // A surplus argument has no other error.
            let checked = list.item.own_items().count() - surplus.len();
            list.item.own_items().take(checked)
        })
        .zip(types)
        .map(|(argument, type_)| {
            let value = check_value(
                variables,
                argument.item.0.reference(),
                type_,
                resolve,
                emit,
                report,
            )?;
            type_?;
            value.wrap_some()
        })
        .collect::<Vec<_>>();
    if passed?.len() != parameters?.len() {
        return None;
    }
    values.into_iter().collect()
}

fn check_value<'db, TReport, M: Fn(MemberName) -> Option<&'db IsoType>>(
    variables: &Variables,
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
        check_value(variables, child, ty, resolve, emit, report)
    };
    let visit_wrapped = |wrapped: &WrappedValue, report: &mut TReport| {
        wrapped.items().for_each(|slot| {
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
            ValueError::Message(format!(
                "A value of type `{found}` does not fit `{expected}`."
            ))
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
                            record.items().for_each(|slot| {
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
                        written,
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
                    format_args!("{written}.{member}"),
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
            let items = list
                .items()
                .map(|item| check(item.item.value.reference(), element, report))
                .collect::<Vec<_>>();
            list.complete()?;
            element?;
            ArgumentValue::List(items.into_iter().collect::<Option<_>>()?)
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
                match found {
                    WrittenValueType::Name(found) => ValueError::Message(format!(
                        "A value of `{found}` does not fit `{expected}`."
                    ))
                    .with_span(name),
                    WrittenValueType::Applied(found) => ValueError::Message(format!(
                        "A value of type `{found}` does not fit `{expected}`."
                    ))
                    .with_span(location),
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
        ConstructorShape::Wrapper(_) | ConstructorShape::Record(_) => None,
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

fn takes_one_value_message(constructor: impl Display) -> String {
    format!("`{constructor}` takes one value, so it is written `{constructor}(<value>)`.")
}

pub fn unknown_variant_message(entity: impl Display, variant: VariantName) -> String {
    format!("`{entity}` declares no variant `{variant}`.")
}

fn opaque_message(name: EntityName, written: &WrittenValueType) -> String {
    if name == "Array".intern().to::<EntityName>() {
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
    if let Some(location) = wrapped.not_one_item(location) {
        emit(
            report,
            ValueError::Message(takes_one_value_message(constructor)).with_span(location),
        );
    }
    let positioned = wrapped.positioned().count().min(1);
    let types = std::iter::repeat_n(expected, positioned).chain(std::iter::repeat(None));
    let values = wrapped
        .items()
        .zip(types)
        .map(|(item, type_)| check(item.item.0.reference(), type_, report))
        .collect::<Vec<_>>();
    wrapped.complete()?;
    expected?;
    let [value] = <[_; 1]>::try_from(values).ok()?;
    value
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
    let mut entries = record
        .items()
        .fold(BTreeMap::new().wrap_some(), |entries, entry| {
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
            let value = check(entry.item.value.reference(), known, report)?;
            unique.ok()?;
            known?;
            let mut entries = entries?;
            entries.insert(key, value);
            entries.wrap_some()
        });
    let MemberNames::Complete(keys) = keys else {
        return None;
    };
    record.complete()?;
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
