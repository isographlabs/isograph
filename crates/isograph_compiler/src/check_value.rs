use crate::declaration::{
    resolve_entity_type_with, scoped_type_parameter, undefined_entity_message,
};
use crate::enclosing_types::EnclosingType;
use crate::entity_definition::{
    declared_type, declared_variant, entity_body, entity_is_defined, entity_keyword,
    record_key_type, variant_payload, wrapper_payload,
};
use crate::validation::{extra_argument_removal, unique_declaration};
use crate::written_field_name::WrittenFieldName;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, EntityKeyword, IsographDb,
    LiteralSpan, SelectableKey, field_argument_names, written_field_name,
};
use common_lang_types::{Diagnostic, IsographDirectiveName, VariableName};
use indexmap::set::Slice;
use iso_types::{EntityType, FieldType, Parameter, TypeParameterName};
use iso_value_check::{Constructor, ValueError, WrittenValueType};
use isograph_parser::{ArgumentList, CloseBracket, SelectableDeclaration, Selection, ValueType};
use prelude::Postfix;
use span::{Span, WithSpan};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) owner: SelectionOwner<'a>,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: &'a [ArgumentDefinition],
    pub(crate) enclosing_sets: EnclosingSets,
    /// The unwraps that are in scope, those of the nearest selection set first.
    /// Empty at the start of a `fn`.
    pub(crate) enclosing_types: &'a [EnclosingType],
    /// An unwrap can remove a layer from the value of a selection only if its
    /// `selection_set` is less. Between the other unwraps and the selection is
    /// a list or a nested `fn`.
    pub(crate) selection_sets_in_reach: usize,
}

impl Scope<'_> {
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

#[derive(Clone, Copy)]
pub(crate) enum EnclosingSets {
    EachIsClosed,
    OneIsUnclosed,
}

#[derive(Clone, Copy, Debug, derive_more::Display)]
pub(crate) enum SelectionOwner<'a> {
    #[display("{}", WrittenFieldName::from(*_0))]
    Field(&'a SelectableDeclaration),
    #[display("fn")]
    Loadable,
}

#[derive(Clone, Copy)]
pub(crate) enum Callee<'a> {
    Field(FieldCallee<'a>),
    Directive(IsographDirectiveName),
}

#[derive(Clone, Copy)]
pub(crate) struct FieldCallee<'a> {
    pub(crate) scope: Scope<'a>,
    pub(crate) field: SelectableKey,
    pub(crate) editable: Option<&'a Selection>,
}

pub(crate) fn check_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    callee: Callee<'_>,
    declared: &[ArgumentDefinition<FieldType>],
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
            let (declared, found) =
                resolve_constructor(db, client, type_parameters, written, report)?;
            let name = declared.name();
            Constructor {
                declared,
                is_opaque: matches!(
                    entity_keyword(db, client, name),
                    Some(EntityKeyword::Entity)
                ),
                written: found,
                shape: move || entity_body(db, client, name).as_ref()?.as_ref().ok(),
                variant: move |variant| declared_variant(db, client, name, variant).dereference(),
                wrapper_payload: move |record: &EntityType<FieldType>| {
                    wrapper_payload(db, client, record).ok()
                },
                key_type: move |record: &EntityType<FieldType>, key| {
                    record_key_type(db, client, record, key).ok()
                },
                variant_payload: move |record: &EntityType<FieldType>, variant| {
                    variant_payload(db, client, record, variant).ok()
                },
            }
            .wrap_some()
        },
        &|report, error| value_diagnostic(db, client, error, callee, arguments).map(report),
    )
}

pub(crate) fn resolve_constructor<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    written: &WithSpan<ValueType>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(EntityType, WrittenValueType)> {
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
    if !entity_is_defined(db, client, name.item.0).dereference() {
        if let Some(message) = undefined_entity_message(db, client, name.item.0) {
            report(Diagnostic::new(message, LiteralSpan(name.location)));
        }
        return None;
    }
    let declared = declared_type(db, client, name.item.0).clone()?;
    (declared, found).wrap_some()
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
            field_argument_names(db, client, callee.field)
                .as_ref()
                .ok()?;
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
