use crate::declaration::{annotation_is_unparsed, check_parsed_annotations};
use crate::resolve_selection::resolve_field_type;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb,
    MissingFieldArgument, SelectableKey, TooManyFieldArguments, UndeclaredVariableError,
    ValidationError, VariableTypeMismatch, WrittenValueType, entity_shape,
    field_argument_definitions,
};
use common_lang_types::VariableName;
use indexmap::set::Slice;
use iso_types::{IsoType, NamedEntity, Parameter, TypeParameterName};
use iso_value_check::ValueError;
use isograph_parser::{ParseError, Selection, ValueType};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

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
    iso_value_check::check_arguments(
        scope.variables,
        scope.parse_errors,
        declared,
        selection,
        report,
        &|written, report| resolve_constructor(db, client, written, scope, report),
        &|report, error| {
            report(error.map(|problem| validation_error(problem, scope.field, selected)))
        },
    )
}

fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: &WithSpan<ValueType>,
    scope: Scope<'_>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity, WrittenValueType)> {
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
    (named, found).wrap_some()
}

fn validation_error(
    problem: ValueError,
    field: SelectableKey,
    selected: SelectableKey,
) -> ValidationError {
    match problem {
        ValueError::LiteralMismatch(error) => ValidationError::LiteralMismatch(error),
        ValueError::NotFinite(error) => ValidationError::NotFinite(error),
        ValueError::NameMismatch(error) => ValidationError::NameMismatch(error),
        ValueError::WrittenTypeMismatch(error) => ValidationError::WrittenTypeMismatch(error),
        ValueError::UnknownVariant(error) => ValidationError::UnknownVariant(error),
        ValueError::ConstructorShape(error) => ValidationError::ConstructorShape(error),
        ValueError::MissingKey(error) => ValidationError::MissingKey(error),
        ValueError::UnknownKey(error) => ValidationError::UnknownKey(error),
        ValueError::DuplicateObjectKey(error) => ValidationError::DuplicateObjectKey(error),
        ValueError::UndeclaredVariable(variable) => {
            ValidationError::UndeclaredVariable(UndeclaredVariableError { field, variable })
        }
        ValueError::VariableTypeMismatch((variable, expected)) => {
            ValidationError::VariableTypeMismatch(VariableTypeMismatch {
                field,
                variable: variable.name,
                variable_type: variable.type_,
                selected,
                expected,
            })
        }
        ValueError::MissingFieldArgument(variable) => {
            ValidationError::MissingFieldArgument(MissingFieldArgument {
                field: selected,
                variable,
            })
        }
        ValueError::TooManyFieldArguments((declared, passed)) => {
            ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                field: selected,
                declared,
                passed,
            })
        }
    }
}
