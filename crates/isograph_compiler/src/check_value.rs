use common_lang_types::{EntityName, VariableName};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::IsoType;
use isograph_parser::{NonConstantValue, ParseError, Selection};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::declaration::parse_error_in;
use crate::number::fraction_or_exponent;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb, LiteralMismatch,
    MissingFieldArgument, SelectableKey, TooManyFieldArguments, UndeclaredVariableError,
    ValidationError, VariableTypeMismatch, field_argument_definitions,
};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) field: SelectableKey,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

pub(crate) fn field_scope<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    parse_errors: &'a [WithSpan<ParseError>],
) -> Scope<'a> {
    Scope {
        field,
        variables: field_argument_definitions(db, client, field.entity, field.selectable)
            .as_deref()
            .ok(),
        parse_errors,
    }
}

pub(crate) fn check_arguments(
    scope: Scope<'_>,
    selected: SelectableKey,
    declared: &[ArgumentDefinition],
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
                scope,
                selected,
                slot.item.item.0.reference(),
                definition.type_.as_ref().ok()?,
                report,
            )?;
            let mut values = values?;
            values.push(value);
            values.wrap_some()
        })
}

fn check_value(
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
            if fraction_or_exponent(number.0.lookup()).is_some() {
                report(
                    ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::FractionOrExponent)
                        .with_span(value.location),
                );
                return None;
            }
            literal("Number".intern().to())?;
            ArgumentValue::Number(number.0)
        }
        NonConstantValue::Boolean(boolean) => {
            literal("Boolean".intern().to())?;
            ArgumentValue::Boolean(boolean.0)
        }
        NonConstantValue::Entity(_) => {
            report(
                ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::WrapperValue)
                    .with_span(value.location),
            );
            return None;
        }
        NonConstantValue::List(list) => {
            let element = literal("Array".intern().to())?.first()?;
            let items = list.0.iter().fold(
                Vec::with_capacity(list.0.len()).wrap_some(),
                |items, slot| {
                    let slot = slot.item.as_ref().ok()?;
                    let item = check_value(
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
