use crate::declaration::{constructor_shape, resolve_type_with};
use crate::directive_set::DirectiveDefinition;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb,
    MissingDirectiveArgument, MissingFieldArgument, SelectableKey, TooManyDirectiveArguments,
    TooManyFieldArguments, UndeclaredVariableError, ValidationError, VariableInDirective,
    VariableTypeMismatch, WrittenValueType,
};
use common_lang_types::{EntityName, IsographDirectiveName, VariableName};
use indexmap::set::Slice;
use iso_types::{IsoType, MemberName, NamedEntity, Parameter, TypeParameterName};
use iso_value_check::{ConstructorShape, ValueError};
use isograph_parser::{IsographFieldDirective, Selection, ValueType};
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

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
        declared,
        selection.name.location,
        selection.arguments.as_ref(),
        report,
        &|written, report| {
            let (named, found) =
                resolve_constructor(db, client, scope.type_parameters, written, report)?;
            let entity = written.item.name.item.0;
            let member_type = move |member| constructor_member_type(db, client, entity, member);
            (named, found, member_type).wrap_some()
        },
        &|report, error| {
            let callee = Callee::Field((scope.owner, selected));
            report(error.map(|problem| validation_error(problem, callee)));
        },
    )
}

pub(crate) fn check_directive_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: &DirectiveDefinition,
    directive: &IsographFieldDirective,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    iso_value_check::check_arguments(
        [].as_slice().wrap_some(),
        definition.parameters.as_slice().wrap_some(),
        directive.name.location,
        directive.arguments.as_ref(),
        report,
        &|written, report| {
            let (named, found) = resolve_constructor(db, client, Slice::new(), written, report)?;
            let entity = written.item.name.item.0;
            let member_type = move |member| constructor_member_type(db, client, entity, member);
            (named, found, member_type).wrap_some()
        },
        &|report, error| {
            let callee = Callee::Directive(definition.name);
            report(error.map(|problem| validation_error(problem, callee)));
        },
    );
}

fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    written: &WithSpan<ValueType>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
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
                report(error.with_span(name.location));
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

/// What the arguments are passed to, as an error names it.
#[derive(Clone, Copy)]
enum Callee {
    Field((SelectionOwner, SelectableKey)),
    Directive(IsographDirectiveName),
}

fn validation_error(problem: ValueError, callee: Callee) -> ValidationError {
    match (problem, callee) {
        (ValueError::LiteralMismatch(error), _) => ValidationError::LiteralMismatch(error),
        (ValueError::NotFinite(error), _) => ValidationError::NotFinite(error),
        (ValueError::NameMismatch(error), _) => ValidationError::NameMismatch(error),
        (ValueError::WrittenTypeMismatch(error), _) => ValidationError::WrittenTypeMismatch(error),
        (ValueError::UnknownVariant(error), _) => ValidationError::UnknownVariant(error),
        (ValueError::ConstructorShape(error), _) => ValidationError::ConstructorShape(error),
        (ValueError::MissingKey(error), _) => ValidationError::MissingKey(error),
        (ValueError::UnknownKey(error), _) => ValidationError::UnknownKey(error),
        (ValueError::DuplicateObjectKey(error), _) => ValidationError::DuplicateObjectKey(error),
        (ValueError::UndeclaredVariable(variable), Callee::Field((owner, _))) => {
            ValidationError::UndeclaredVariable(UndeclaredVariableError { owner, variable })
        }
        (
            ValueError::VariableTypeMismatch((variable, expected)),
            Callee::Field((owner, selected)),
        ) => ValidationError::VariableTypeMismatch(VariableTypeMismatch {
            owner,
            variable: variable.name,
            variable_type: variable.type_,
            selected,
            expected,
        }),
        (
            ValueError::UndeclaredVariable(variable)
            | ValueError::VariableTypeMismatch((Parameter { name: variable, .. }, _)),
            Callee::Directive(directive),
        ) => ValidationError::VariableInDirective(VariableInDirective {
            directive,
            variable,
        }),
        (ValueError::MissingFieldArgument(variable), Callee::Field((_, field))) => {
            ValidationError::MissingFieldArgument(MissingFieldArgument { field, variable })
        }
        (ValueError::MissingFieldArgument(parameter), Callee::Directive(directive)) => {
            ValidationError::MissingDirectiveArgument(MissingDirectiveArgument {
                directive,
                parameter,
            })
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Field((_, field))) => {
            ValidationError::TooManyFieldArguments(TooManyFieldArguments {
                field,
                declared,
                passed,
            })
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Directive(directive)) => {
            ValidationError::TooManyDirectiveArguments(TooManyDirectiveArguments {
                directive,
                declared,
                passed,
            })
        }
    }
}
