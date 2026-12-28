use crate::declaration::{resolve_entity_type_with, scoped_type_parameter, unknown_entity_message};
use crate::entity_definition::{
    entity_definition, record_key_type, variant_payload, wrapper_payload,
};
use crate::field_declaration::positioned_parameters;
use crate::validation::{extra_argument_removal, unique_declaration};
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb, LiteralSpan,
    SelectableDefinition, SelectableKey, field_value_parameters, written_field_name,
};
use common_lang_types::{Diagnostic, IsographDirectiveName, VariableName};
use indexmap::set::Slice;
use iso_types::{EntityType, Parameter, TypeParameterName};
use iso_value_check::{Constructor, ConstructorShape, ValueError, WrittenValueType};
use isograph_parser::{ArgumentList, CloseBracket, Selection, ValueType};
use prelude::Postfix;
use span::{Span, WithSpan};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) owner: SelectionOwner<'a>,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: &'a [ArgumentDefinition],
    pub(crate) enclosing_sets: EnclosingSets,
}

impl Scope<'_> {
    /// The scope in a selection set or a match that ends with `closing`.
    pub(crate) fn inside(self, closing: Option<WithSpan<CloseBracket>>) -> Self {
        match closing {
            Some(_) => self,
            None => Self {
                enclosing_sets: EnclosingSets::OneIsUnclosed,
                ..self
            },
        }
    }
}

/// Whether each selection set and each match around a selection has a `}` of
/// its own.
#[derive(Clone, Copy)]
pub(crate) enum EnclosingSets {
    EachIsClosed,
    OneIsUnclosed,
}

/// The declaration that a selection is part of, as an error names it.
#[derive(Clone, Copy, Debug, strum::Display)]
pub(crate) enum SelectionOwner<'a> {
    #[strum(to_string = "{0}")]
    Field(SelectableDefinition<'a>),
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
    declared: &[ArgumentDefinition],
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let (type_parameters, variables) = match callee {
        Callee::Field(callee) => (callee.scope.type_parameters, callee.scope.variables),
        Callee::Directive(_) => (Slice::new(), [].as_slice()),
    };
    iso_value_check::check_arguments(
        variables,
        declared,
        name,
        arguments,
        report,
        &|written, report| {
            let (declared, shape, found) =
                resolve_constructor(db, client, type_parameters, written, report)?;
            Constructor {
                declared,
                shape,
                written: found,
                wrapper_payload: move |record: &EntityType| {
                    wrapper_payload(db, client, record).ok()
                },
                key_type: move |record: &EntityType, key| {
                    record_key_type(db, client, record, key).ok()
                },
                variant_payload: move |record: &EntityType, variant| {
                    variant_payload(db, client, record, variant).ok()
                },
            }
            .wrap_some()
        },
        &|report, error| value_diagnostic(db, client, error, callee, arguments).map(report),
    )
}

pub(crate) fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    written: &WithSpan<ValueType>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(EntityType, &'db ConstructorShape, WrittenValueType)> {
    let name = written.item.name;
    if let Some(parameter) = scoped_type_parameter(type_parameters, name.item.0) {
        report(Diagnostic::new(
            format!("`{parameter}` is a type parameter, so it has no constructor."),
            LiteralSpan(name.location),
        ));
        return None;
    }
    let found = if written.item.arguments.is_none() {
        WrittenValueType::Name(name.item.0)
    } else {
        WrittenValueType::Applied(
            resolve_entity_type_with(db, client, type_parameters, written, report).ok()?,
        )
    };
    let Some(definition) = entity_definition(db, client, name.item.0) else {
        report(Diagnostic::new(
            unknown_entity_message(name.item.0),
            LiteralSpan(name.location),
        ));
        return None;
    };
    let type_parameters = definition.type_parameters.as_ref().ok()?;
    let shape = definition.body.as_ref().ok()?;
    let declared = EntityType::declared(name.item.0, type_parameters);
    (declared, shape, found).wrap_some()
}

/// `None` for an undeclared variable in an argument of a field, because that
/// mistake does not depend on the field. `None` also for an argument too many
/// when text of the parameters that did not parse can make it correct.
fn value_diagnostic<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: WithSpan<ValueError>,
    callee: Callee<'_>,
    arguments: Option<&WithSpan<ArgumentList>>,
) -> Option<Diagnostic<LiteralSpan>> {
    let location = LiteralSpan(error.location);
    let message = match (error.item, callee) {
        (ValueError::Message(message), _) => message,
        (ValueError::UndeclaredVariable(_), Callee::Field(_)) => return None,
        (ValueError::VariableTypeMismatch((variable, expected)), Callee::Field(callee)) => format!(
            "`{}` expects `{expected}`, but `{}` declares `{}` as `{}`.",
            written_field_name(db, client, callee.field),
            callee.scope.owner,
            variable.name,
            variable.type_
        ),
        (
            ValueError::UndeclaredVariable(variable)
            | ValueError::VariableTypeMismatch((Parameter { name: variable, .. }, _)),
            Callee::Directive(directive),
        ) => format!(
            "`@{directive}` does not accept the variable `{variable}`. A directive has no variables."
        ),
        (ValueError::MissingFieldArgument(variable), Callee::Field(callee)) => {
            format!(
                "Missing argument `{variable}` for `{}`.",
                written_field_name(db, client, callee.field)
            )
        }
        (ValueError::MissingFieldArgument(parameter), Callee::Directive(directive)) => {
            format!("Missing argument `{parameter}` for `@{directive}`.")
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Field(callee)) => {
            if let Some(parameters) = field_value_parameters(db, client, callee.field) {
                (positioned_parameters(parameters).count() == parameters.0.len()).to_option()?;
            }
            let message = format!(
                "Too many arguments for `{}`. Expected {declared}, got {passed}.",
                written_field_name(db, client, callee.field)
            );
            return Diagnostic {
                code_actions: callee
                    .editable
                    .and_then(|_| {
                        unique_declaration(db, client, callee.field)?;
                        extra_argument_removal(callee.field.selectable, declared, arguments?)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(message, location)
            }
            .wrap_some();
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Directive(directive)) => {
            let message = format!(
                "Too many arguments for `@{directive}`. Expected {declared}, got {passed}."
            );
            return Diagnostic {
                code_actions: extra_argument_removal(
                    format_args!("@{directive}"),
                    declared,
                    arguments?,
                )
                .into_iter()
                .collect(),
                ..Diagnostic::new(message, location)
            }
            .wrap_some();
        }
    };
    Diagnostic::new(message, location).wrap_some()
}
