use intern::Lookup;
use iso_types::{
    BooleanLiteral, DeclarationBody, EntityName, FieldName, FloatLiteral, IntegerLiteral,
    ParameterDeclaration, PayloadDeclaration, QualifiedVariant, RecordEntry, RecordKey,
    StringLiteral, TypeParameterName, Value, ValueEntry, VariableName, VariantName, WrittenType,
    WrittenValueType,
};
use nonempty::NonEmpty;
use prelude::Postfix;
use span::WithSpan;

use crate::{
    ArgumentList, Boolean, CommaWithoutItem, ConstructorPayload, EntityBody, EntityDeclaration,
    EntrypointDeclaration, IsographFieldDirectiveList, NonConstantValue, SelectableDeclaration,
    Selection, Slot, TypeAnnotation, TypeArgumentList, TypeParameterList, UnparsedChunkItems,
    ValueType, WrappedType, WrappedValue,
};

type Parsed<T> = WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>;

/// `None` when the declaration or a node under it has a parse error.
pub fn written_entity_declaration(
    declaration: &EntityDeclaration,
) -> Option<iso_types::EntityDeclaration> {
    let body = match declaration.body.as_ref() {
        None => DeclarationBody::Opaque,
        Some(body) => match body.item.reference() {
            EntityBody::Wrapper(wrapped) => DeclarationBody::Payload(PayloadDeclaration::Wrapper(
                written_wrapped_type(wrapped)?,
            )),
            EntityBody::Record(record) => DeclarationBody::Payload(PayloadDeclaration::Record(
                every_parsed(&record.slots, &record.commas_without_item)?
                    .map(|key| {
                        RecordEntry {
                            key: RecordKey(key.key.item.0.lookup().to_string()),
                            type_: written_type(key.type_.item.reference())?,
                        }
                        .wrap_some()
                    })
                    .collect::<Option<Vec<_>>>()?,
            )),
            EntityBody::Enum(variants) => DeclarationBody::Enum(
                every_parsed(&variants.slots, &variants.commas_without_item)?
                    .map(|variant| {
                        iso_types::VariantDeclaration {
                            name: VariantName(variant.name.item.0.lookup().to_string()),
                            payload: optional(variant.payload.as_ref(), |payload| {
                                written_wrapped_type(payload.item.reference())
                            })?,
                        }
                        .wrap_some()
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
        },
    };
    parsed_directives(declaration.directive_set.as_ref())?;
    iso_types::EntityDeclaration {
        name: EntityName(declaration.name.item.0.lookup().to_string()),
        type_parameters: written_type_parameters(declaration.type_parameters.as_ref())?,
        body,
    }
    .wrap_some()
}

/// `None` when the header or a node under it has a parse error. The
/// directives, the description and the selection set are not read.
pub fn written_field_declaration(
    declaration: &SelectableDeclaration,
) -> Option<iso_types::FieldDeclaration> {
    let parameters = match declaration.variable_definitions.as_ref() {
        None => Vec::new(),
        Some(list) => every_parsed(&list.item.slots, &list.item.commas_without_item)?
            .map(|parameter| {
                ParameterDeclaration {
                    name: VariableName(parameter.name.item.0.lookup().to_string()),
                    type_: written_type(parameter.type_.item.reference())?,
                }
                .wrap_some()
            })
            .collect::<Option<Vec<_>>>()?,
    };
    iso_types::FieldDeclaration {
        parent_type_parameters: written_type_parameters(
            declaration.parent_type_parameters.as_ref(),
        )?,
        parent: written_type(declaration.parent_type.item.reference())?,
        name: FieldName(declaration.name.item.0.lookup().to_string()),
        type_parameters: written_type_parameters(declaration.type_parameters.as_ref())?,
        parameters,
        to: optional(declaration.target_type.as_ref(), |target| {
            written_type(target.item.reference())
        })?,
    }
    .wrap_some()
}

/// `None` when the selection's name, type arguments or arguments have a parse
/// error. The alias, the directives and the selection set are not read.
pub fn written_selection(selection: &Selection) -> Option<iso_types::Selection> {
    let arguments = match selection.arguments.as_ref() {
        None => Vec::new(),
        Some(list) => written_arguments(list.item.reference())?,
    };
    iso_types::Selection {
        field: FieldName(selection.name.item.0.lookup().to_string()),
        type_arguments: written_type_arguments(selection.type_arguments.as_ref())?,
        arguments,
    }
    .wrap_some()
}

/// The record type of `declaration` and the selection of its field, with
/// the field's own type arguments and without arguments. `None` when the
/// header has a parse error.
pub fn written_entrypoint(
    declaration: &EntrypointDeclaration,
) -> Option<(WrittenType, iso_types::Selection)> {
    (
        written_type(declaration.parent_type.item.reference())?,
        iso_types::Selection {
            field: FieldName(declaration.name.item.0.lookup().to_string()),
            type_arguments: written_type_arguments(declaration.type_arguments.as_ref())?,
            arguments: Vec::new(),
        },
    )
        .wrap_some()
}

fn written_arguments(list: &ArgumentList) -> Option<Vec<Value>> {
    every_parsed(&list.slots, &list.commas_without_item)?
        .map(|argument| written_value(argument.0.item.reference()))
        .collect()
}

/// `Some` when the arguments of every directive parsed with no error.
fn parsed_directives(directives: Option<&WithSpan<IsographFieldDirectiveList>>) -> Option<()> {
    directives
        .into_iter()
        .flat_map(|directives| directives.item.0.iter())
        .filter_map(|directive| directive.item.arguments.as_ref())
        .try_for_each(|arguments| written_arguments(arguments.item.reference()).map(drop))
}

fn written_type(annotation: &TypeAnnotation) -> Option<WrittenType> {
    WrittenType {
        name: EntityName(annotation.name.item.0.lookup().to_string()),
        arguments: match annotation.arguments.as_ref() {
            None => Vec::new(),
            Some(arguments) => Vec::from(written_argument_list(arguments.item.reference())?),
        },
    }
    .wrap_some()
}

fn written_value_type(value_type: &ValueType) -> Option<WrittenValueType> {
    WrittenValueType {
        name: EntityName(value_type.name.item.0.lookup().to_string()),
        arguments: match value_type.arguments.as_ref() {
            None => None,
            Some(arguments) => written_argument_list(arguments.item.as_ref())?.wrap_some(),
        },
    }
    .wrap_some()
}

/// An absent list is no type arguments.
fn written_type_arguments(
    arguments: Option<&WithSpan<TypeArgumentList>>,
) -> Option<Vec<WrittenType>> {
    match arguments {
        None => Vec::new().wrap_some(),
        Some(arguments) => written_argument_list(arguments.item.reference()).map(Vec::from),
    }
}

fn written_argument_list(arguments: &TypeArgumentList) -> Option<NonEmpty<WrittenType>> {
    if !arguments.commas_without_item.is_empty() {
        return None;
    }
    let mut written = arguments
        .slots
        .iter()
        .map(|slot| written_type(parsed(slot)?));
    NonEmpty {
        head: written.next()??,
        tail: written.collect::<Option<Vec<_>>>()?,
    }
    .wrap_some()
}

/// An absent list is no type parameters.
fn written_type_parameters(
    parameters: Option<&WithSpan<TypeParameterList>>,
) -> Option<Vec<TypeParameterName>> {
    match parameters {
        None => Vec::new().wrap_some(),
        Some(parameters) => {
            if !parameters.item.commas_without_item.is_empty() {
                return None;
            }
            parameters
                .item
                .slots
                .iter()
                .map(|slot| TypeParameterName(parsed(slot)?.0.lookup().to_string()).wrap_some())
                .collect()
        }
    }
}

fn written_wrapped_type(wrapped: &WrappedType) -> Option<WrittenType> {
    if !wrapped.extra.is_empty() || !wrapped.commas_without_item.is_empty() {
        return None;
    }
    written_type(parsed(wrapped.item.reference())?.0.item.reference())
}

fn written_wrapped_value(wrapped: &WrappedValue) -> Option<Value> {
    if !wrapped.extra.is_empty() || !wrapped.commas_without_item.is_empty() {
        return None;
    }
    written_value(parsed(wrapped.item.reference())?.0.item.reference())
}

fn written_value(value: &NonConstantValue) -> Option<Value> {
    match value {
        NonConstantValue::Variable(variable) => {
            Value::Variable(VariableName(variable.0.lookup().to_string()))
        }
        NonConstantValue::String(string) => {
            Value::String(StringLiteral(string.0.lookup().to_string()))
        }
        NonConstantValue::Integer(integer) => {
            Value::Integer(IntegerLiteral::new(integer.0.lookup().to_string())?)
        }
        NonConstantValue::Float(float) => {
            Value::Float(FloatLiteral::new(float.0.lookup().to_string())?)
        }
        NonConstantValue::Boolean(boolean) => Value::Boolean(match boolean.0 {
            Boolean::True => BooleanLiteral::True,
            Boolean::False => BooleanLiteral::False,
        }),
        NonConstantValue::List(list) => Value::List(iso_types::ListValue {
            type_: optional(list.type_.as_ref(), |type_| {
                written_value_type(type_.item.reference())
            })?,
            items: every_parsed(&list.items.item.slots, &list.items.item.commas_without_item)?
                .map(|item| written_value(item.value.item.reference()))
                .collect::<Option<Vec<_>>>()?,
        }),
        NonConstantValue::Entity(entity) => Value::Entity(iso_types::EntityValue {
            entity: written_value_type(entity.entity.item.reference())?,
            payload: match entity.payload.item.reference() {
                ConstructorPayload::Wrapped(wrapped) => {
                    iso_types::ConstructorPayload::Wrapped(written_wrapped_value(wrapped)?.boxed())
                }
                ConstructorPayload::Record(record) => iso_types::ConstructorPayload::Record(
                    every_parsed(&record.slots, &record.commas_without_item)?
                        .map(|entry| {
                            ValueEntry {
                                key: RecordKey(entry.name.item.0.lookup().to_string()),
                                value: written_value(entry.value.item.reference())?,
                            }
                            .wrap_some()
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
            },
        }),
        NonConstantValue::Variant(variant) => Value::Variant(iso_types::VariantValue {
            variant: QualifiedVariant {
                entity: written_value_type(variant.entity.item.reference())?,
                variant: VariantName(variant.variant.item.0.lookup().to_string()),
            },
            payload: optional(variant.payload.as_ref(), |payload| {
                written_wrapped_value(payload.item.reference()).map(Postfix::boxed)
            })?,
        }),
    }
    .wrap_some()
}

/// The item of a slot that parsed with no leftover.
fn parsed<T>(slot: &Parsed<T>) -> Option<&T> {
    match slot.item.reference() {
        Ok(Slot { item, extra: None }) => item.item.reference().wrap_some(),
        Ok(Slot { extra: Some(_), .. }) | Err(_) => None,
    }
}

/// The items of every slot of a list, or `None` when the list has a comma
/// without an item or a slot has a parse error.
fn every_parsed<'a, T>(
    slots: &'a [Parsed<T>],
    commas_without_item: &[CommaWithoutItem],
) -> Option<impl Iterator<Item = &'a T>> {
    if !commas_without_item.is_empty() || slots.iter().any(|slot| parsed(slot).is_none()) {
        return None;
    }
    slots.iter().filter_map(parsed).wrap_some()
}

/// `Some(None)` when `value` is absent, and `None` when `convert` fails.
fn optional<T, U>(value: Option<&T>, convert: impl FnOnce(&T) -> Option<U>) -> Option<Option<U>> {
    match value {
        None => None.wrap_some(),
        Some(value) => convert(value).map(Postfix::wrap_some),
    }
}
