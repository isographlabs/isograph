use crate::declaration::{constructor_shape, resolve_type_with};
use crate::validation::extra_argument_removal;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb, LiteralDiagnostic,
    LiteralSpan, MissingDirectiveArgument, MissingFieldArgument, SelectableKey,
    TooManyDirectiveArguments, TooManyFieldArguments, UndeclaredVariableError, ValidationError,
    VariableInDirective, VariableTypeMismatch, WrittenValueType,
};
use common_lang_types::{Diagnostic, EntityName, IsographDirectiveName, VariableName};
use indexmap::set::Slice;
use iso_types::{IsoType, MemberName, NamedEntity, Parameter, TypeParameterName};
use iso_value_check::{ConstructorShape, ValueError};
use isograph_parser::{ArgumentList, Selection, ValueType};
use prelude::Postfix;
use span::{Span, WithSpan};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) owner: SelectionOwner,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: Option<&'a [ArgumentDefinition]>,
}

/// The declaration that a selection is part of, as an error names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, strum::Display)]
pub enum SelectionOwner {
    #[strum(to_string = "{0}")]
    Field(SelectableKey),
    #[strum(to_string = "fn")]
    Loadable,
}

/// What the arguments are passed to.
#[derive(Clone, Copy)]
pub(crate) enum Callee<'a> {
    Field(FieldCallee<'a>),
    Directive(IsographDirectiveName),
}

#[derive(Clone, Copy)]
pub(crate) struct FieldCallee<'a> {
    pub(crate) scope: Scope<'a>,
    pub(crate) field: SelectableKey,
    /// The selection that a quick fix may edit.
    pub(crate) editable: Option<&'a Selection>,
}

pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    callee: Callee<'_>,
    declared: Option<&[ArgumentDefinition]>,
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let (type_parameters, variables) = match callee {
        Callee::Field(callee) => (callee.scope.type_parameters, callee.scope.variables),
        Callee::Directive(_) => (Slice::new(), [].as_slice().wrap_some()),
    };
    iso_value_check::check_arguments(
        variables,
        declared,
        name,
        arguments,
        report,
        &|written, report| {
            let (named, found) = resolve_constructor(db, client, type_parameters, written, report)?;
            let entity = written.item.name.item.0;
            let member_type = move |member| constructor_member_type(db, client, entity, member);
            (named, found, member_type).wrap_some()
        },
        &|report, error| report(value_diagnostic(db, client, error, callee)),
    )
}

fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    written: &WithSpan<ValueType>,
    report: &mut impl FnMut(LiteralDiagnostic<ValidationError>),
) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType)> {
    let name = written.item.name;
    let found = if written.item.arguments.is_none() {
        WrittenValueType::Name(name.item.0)
    } else {
        let IsoType::Entity(applied) =
            resolve_type_with(db, client, type_parameters, written, report).ok()?
        else {
            return None;
        };
        WrittenValueType::Applied(applied)
    };
    let named = constructor_shape(db, client, name.item.0)
        .as_ref()
        .inspect_err(|problem| {
            if let Some(error) = problem.validation_error() {
                report(Diagnostic::new(error, LiteralSpan(name.location)));
            }
        })
        .ok()?;
    (named, found).wrap_some()
}

fn constructor_member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    member: MemberName,
) -> Option<&IsoType> {
    let (_, ty) =
        crate::member_type(db, client, crate::EntityMember { entity, member }).as_ref()?;
    match ty {
        crate::MemberType::Key((_, ty)) => ty.wrap_some(),
        crate::MemberType::Variant((_, payload)) => payload.as_ref(),
    }
}

fn value_diagnostic<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: WithSpan<ValueError>,
    callee: Callee<'_>,
) -> LiteralDiagnostic<ValidationError> {
    let location = LiteralSpan(error.location);
    let message = match (error.item, callee) {
        (ValueError::LiteralMismatch(error), _) => ValidationError::LiteralMismatch(error),
        (ValueError::NotFinite(error), _) => ValidationError::NotFinite(error),
        (ValueError::NameMismatch(error), _) => ValidationError::NameMismatch(error),
        (ValueError::WrittenTypeMismatch(error), _) => ValidationError::WrittenTypeMismatch(error),
        (ValueError::UnknownVariant(error), _) => ValidationError::UnknownVariant(error),
        (ValueError::ConstructorShape(error), _) => ValidationError::ConstructorShape(error),
        (ValueError::MissingKey(error), _) => ValidationError::MissingKey(error),
        (ValueError::UnknownKey(error), _) => ValidationError::UnknownKey(error),
        (ValueError::DuplicateObjectKey(error), _) => ValidationError::DuplicateObjectKey(error),
        (ValueError::UndeclaredVariable(variable), Callee::Field(callee)) => {
            ValidationError::UndeclaredVariable(UndeclaredVariableError {
                owner: callee.scope.owner,
                variable,
            })
        }
        (ValueError::VariableTypeMismatch((variable, expected)), Callee::Field(callee)) => {
            ValidationError::VariableTypeMismatch(VariableTypeMismatch {
                owner: callee.scope.owner,
                variable: variable.name,
                variable_type: variable.type_,
                selected: callee.field,
                expected,
            })
        }
        (
            ValueError::UndeclaredVariable(variable)
            | ValueError::VariableTypeMismatch((Parameter { name: variable, .. }, _)),
            Callee::Directive(directive),
        ) => ValidationError::VariableInDirective(VariableInDirective {
            directive,
            variable,
        }),
        (ValueError::MissingFieldArgument(variable), Callee::Field(callee)) => {
            ValidationError::MissingFieldArgument(MissingFieldArgument {
                field: callee.field,
                variable,
            })
        }
        (ValueError::MissingFieldArgument(parameter), Callee::Directive(directive)) => {
            ValidationError::MissingDirectiveArgument(MissingDirectiveArgument {
                directive,
                parameter,
            })
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Field(callee)) => {
            let error = ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                field: callee.field,
                declared,
                passed,
            });
            return Diagnostic {
                code_actions: callee
                    .editable
                    .and_then(|selection| {
                        extra_argument_removal(db, client, callee.field, declared, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(error, location)
            };
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Directive(directive)) => {
            ValidationError::TooManyDirectiveArguments(TooManyDirectiveArguments {
                directive,
                declared,
                passed,
            })
        }
    };
    Diagnostic::new(message, location)
}
