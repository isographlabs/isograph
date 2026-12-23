use crate::compiler_errors::LiteralSite;
use crate::declaration::{annotation_is_unparsed, constructor_shape, resolve_type_with};
use crate::resolve_selection::resolve_field_type;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb,
    MissingFieldArgument, SelectableKey, TooManyFieldArguments, UndeclaredVariableError,
    ValidationError, VariableTypeMismatch, WrittenValueType,
};
use common_lang_types::{EntityName, SelectionName, VariableName};
use indexmap::set::Slice;
use iso_types::{IsoType, MemberName, NamedEntity, TypeParameterName};
use iso_value_check::{ArgumentError, ConstructorShape, ValueError, Variables};
use isograph_parser::{ParseError, Selection, ValueType};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) site: LiteralSite,
    pub(crate) field: SelectableKey,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: &'a Variables,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

/// The field that a selection names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum SelectedField {
    #[strum(to_string = "{0}")]
    Resolved(SelectableKey),
    #[strum(to_string = "{0}")]
    Unresolved(SelectionName),
}

pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectableKey,
    declared: &[ArgumentDefinition],
    selection: &Selection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    iso_value_check::check_arguments(
        scope.variables,
        scope.parse_errors,
        declared,
        selection,
        report,
        &|written, report| {
            let (named, found) = resolve_constructor(db, client, written, scope, report)?;
            let member_type = member_type_of(db, client, written.item.name.item.0);
            (named, found, member_type).wrap_some()
        },
        &|report, error| {
            report(error.map(|problem| argument_error(problem, scope.field, selected)));
        },
    )
}

pub(crate) fn check_argument_values<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    selected: SelectedField,
    selection: &Selection,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    iso_value_check::check_argument_values(
        scope.variables,
        scope.parse_errors,
        selection,
        report,
        &|written, report| {
            let (named, found) = resolve_constructor(db, client, written, scope, report)?;
            let member_type = member_type_of(db, client, written.item.name.item.0);
            (named, found, member_type).wrap_some()
        },
        &|report, error| {
            report(error.map(|problem| value_error(problem, scope.field, selected)));
        },
    );
}

fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    written: &WithSpan<ValueType>,
    scope: Scope<'_>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType)> {
    let name = written.item.name;
    let found = if written.item.arguments.is_none() {
        WrittenValueType::Name(name.item.0)
    } else {
        if annotation_is_unparsed(written, scope.parse_errors).is_some() {
            let _ = resolve_field_type(
                db,
                client,
                scope.type_parameters,
                written,
                scope.parse_errors,
                report,
            );
            return None;
        }
        let IsoType::Entity(applied) =
            resolve_type_with(db, client, scope.type_parameters, written, report).ok()?
        else {
            return None;
        };
        WrittenValueType::Applied(applied)
    };
    let named = constructor_shape(db, client, name.item.0)
        .as_ref()
        .inspect_err(|problem| {
            if let Some(error) = problem.validation_error() {
                report(error.with_span(name.location));
            }
        })
        .ok()?;
    (named, found).wrap_some()
}

fn member_type_of<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> impl Fn(MemberName) -> Option<&'db IsoType> {
    move |member| {
        let (_, ty) =
            crate::member_type(db, client, crate::EntityMember { entity, member }).as_ref()?;
        match ty {
            crate::MemberType::Key((_, ty)) => ty.wrap_some(),
            crate::MemberType::Variant((_, payload)) => payload.as_ref(),
        }
    }
}

fn argument_error(
    problem: ArgumentError,
    field: SelectableKey,
    selected: SelectableKey,
) -> ValidationError {
    match problem {
        ArgumentError::Value(problem) => {
            value_error(problem, field, SelectedField::Resolved(selected))
        }
        ArgumentError::MissingFieldArgument(variable) => {
            ValidationError::MissingFieldArgument(MissingFieldArgument {
                field: selected,
                variable,
            })
        }
        ArgumentError::TooManyFieldArguments((declared, passed)) => {
            ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                field: selected,
                declared,
                passed,
            })
        }
    }
}

fn value_error(
    problem: ValueError,
    field: SelectableKey,
    selected: SelectedField,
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
    }
}
