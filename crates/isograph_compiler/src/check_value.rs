use crate::declaration::{annotation_is_unparsed, constructor_shape, resolve_type_with};
use crate::resolve_selection::resolve_field_type;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb,
    MissingFieldArgument, SelectableKey, TooManyFieldArguments, UndeclaredVariableError,
    ValidationError, VariableTypeMismatch, WrittenValueType, field_argument_definitions,
};
use common_lang_types::VariableName;
use indexmap::set::Slice;
use iso_types::{IsoType, NamedEntity, TypeParameterName};
use iso_value_check::{ConstructorShape, ValueError};
use isograph_parser::{ParseError, Selection, ValueType};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) owner: SelectionOwner,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
    pub(crate) parse_errors: &'a [WithSpan<ParseError>],
}

/// The declaration that a selection is part of, as an error names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, strum::Display)]
pub enum SelectionOwner {
    #[strum(to_string = "{0}")]
    Field(SelectableKey),
    #[strum(to_string = "loadable")]
    Loadable,
}

pub(crate) fn field_scope<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    type_parameters: &'a Slice<TypeParameterName>,
    parse_errors: &'a [WithSpan<ParseError>],
) -> Scope<'a> {
    Scope {
        owner: SelectionOwner::Field(field),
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
    declared: Option<&[ArgumentDefinition]>,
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
            let entity = written.item.name.item.0;
            let member_type = move |member| {
                let (_, ty) =
                    crate::member_type(db, client, crate::EntityMember { entity, member })
                        .as_ref()?;
                match ty {
                    crate::MemberType::Key((_, ty)) => ty.wrap_some(),
                    crate::MemberType::Variant((_, payload)) => payload.as_ref(),
                }
            };
            (named, found, member_type).wrap_some()
        },
        &|report, error| {
            report(error.map(|problem| validation_error(problem, scope.owner, selected)));
        },
    )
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

fn validation_error(
    problem: ValueError,
    owner: SelectionOwner,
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
            ValidationError::UndeclaredVariable(UndeclaredVariableError { owner, variable })
        }
        ValueError::VariableTypeMismatch((variable, expected)) => {
            ValidationError::VariableTypeMismatch(VariableTypeMismatch {
                owner,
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
