use std::collections::BTreeMap;

use crate::declaration::{constructor_shape, resolve_entity_type_with, scoped_type_parameter};
use crate::validation::extra_argument_removal;
use crate::{
    ArgumentDefinition, ArgumentValue, ClientId, CompilationProfile, IsographDb, LiteralSpan,
    SelectableDefinition, SelectableKey, written_field_name,
};
use common_lang_types::{Diagnostic, EntityName, IsographDirectiveName, VariableName};
use indexmap::set::Slice;
use iso_types::{IsoType, MemberName, NamedEntity, Parameter, TypeParameterName};
use iso_value_check::{ConstructorShape, ValueError, Variables, WrittenValueType};
use isograph_parser::{ArgumentList, CloseBracket, ListItems, Selection, ValueType};
use prelude::Postfix;
use span::{Span, WithSpan};

#[derive(Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) owner: SelectionOwner<'a>,
    pub(crate) type_parameters: &'a Slice<TypeParameterName>,
    pub(crate) variables: &'a Variables,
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
    declared: &ListItems<ArgumentDefinition>,
    name: Span,
    arguments: Option<&WithSpan<ArgumentList>>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<Vec<ArgumentValue<VariableName>>> {
    let no_variables = Variables::Complete(BTreeMap::new());
    let (type_parameters, variables) = match callee {
        Callee::Field(callee) => (callee.scope.type_parameters, callee.scope.variables),
        Callee::Directive(_) => (Slice::new(), no_variables.reference()),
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
        &|report, error| {
            if let Some(error) = value_diagnostic(db, client, error, callee) {
                report(error);
            }
        },
    )
}

fn resolve_constructor<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    written: &WithSpan<ValueType>,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) -> Option<(&'db NamedEntity<ConstructorShape>, WrittenValueType)> {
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
    let named = constructor_shape(db, client, name.item.0)
        .as_ref()
        .inspect_err(|problem| {
            if let Some(message) = problem.message() {
                report(Diagnostic::new(message, LiteralSpan(name.location)));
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
        crate::MemberType::Key((_, ty)) | crate::MemberType::Variant((_, ty)) => ty.wrap_some(),
    }
}

/// `None` for an undeclared variable in an argument of a field. That mistake
/// does not depend on the field.
fn value_diagnostic<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: WithSpan<ValueError>,
    callee: Callee<'_>,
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
            let message = format!(
                "Too many arguments for `{}`. Expected {declared}, got {passed}.",
                written_field_name(db, client, callee.field)
            );
            return Diagnostic {
                code_actions: callee
                    .editable
                    .and_then(|selection| {
                        extra_argument_removal(db, client, callee.field, declared, selection)
                    })
                    .into_iter()
                    .collect(),
                ..Diagnostic::new(message, location)
            }
            .wrap_some();
        }
        (ValueError::TooManyFieldArguments((declared, passed)), Callee::Directive(directive)) => {
            format!("Too many arguments for `@{directive}`. Expected {declared}, got {passed}.")
        }
    };
    Diagnostic::new(message, location).wrap_some()
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{LiteralId, iso_literal_validation_errors};

    /// The errors of `field Root.page { <selection> }`, without those of the
    /// parser.
    fn errors_of_page(declaration: &str, selection: &str) -> Vec<String> {
        let page = format!("iso(`field Root.page {{ {selection}`)");
        let db = db_with(&[
            ("src/a.ts", format!("iso(`{declaration}`)").as_str()),
            ("src/page.ts", page.as_str()),
        ]);
        let literal = LiteralId {
            client: CLIENT,
            path: source_path("src/page.ts"),
            index: 0,
        };
        iso_literal_validation_errors(db.reference(), literal)
            .iter()
            .map(|error| error.message.to_string())
            .collect()
    }

    #[test]
    fn a_parameter_in_front_of_one_that_did_not_parse_is_checked() {
        let declaration = "field Root.f(a: String, b Number, c: String)";
        for (selection, errors) in [
            ("f }", ["Missing argument `a` for `Root.f`."].as_slice()),
            (
                "f(1, 2, 3) }",
                &["A value of type `Number` does not fit `String`."],
            ),
        ] {
            assert_eq!(
                errors_of_page(declaration, selection),
                errors,
                "{selection}"
            );
        }
    }

    #[test]
    fn a_list_that_is_not_complete_causes_no_error_about_what_it_does_not_hold() {
        let three = "field Root.f(a: String, b: Number, c: String)";
        for (declaration, selection) in [
            (three, r#"f("a" 1, "x") }"#),
            (three, r#"f(, 1, "x") }"#),
            (three, r#"f("a", 1], "x") }"#),
            (three, r#"f("a", 1 }"#),
            (three, "f(\"a\"\ng { name }\nh }"),
            ("field Root.f(, b: Number)", r#"f("a", 1) }"#),
            ("field Root.f(a: String b: Number)", r#"f("a", 1) }"#),
            ("field Root.f(p: Array<Number>)", "f([1, , 2]) }"),
            ("field Root.f(p: Array<Number>, b: Number)", "f(1, 2], 3) }"),
            (
                "struct P { a: String b: Number }`) iso(`field Root.f(p: P)",
                r#"f(P { a: "a", b: 1 }) }"#,
            ),
        ] {
            assert_eq!(
                errors_of_page(declaration, selection),
                Vec::<String>::new(),
                "{declaration} {selection}"
            );
        }
    }

    #[test]
    fn an_argument_whose_position_is_known_is_checked_in_a_list_that_is_not_complete() {
        assert_eq!(
            errors_of_page(
                "field Root.f(a: String, b: Number, c: String)",
                r#"f(1, 2 3, 4) }"#
            ),
            ["A value of type `Number` does not fit `String`."]
        );
    }

    #[test]
    fn a_surplus_item_is_an_error_in_a_list_that_is_not_complete() {
        for (selection, errors) in [
            (
                "f(1, 2, : 3) }",
                vec!["Too many arguments for `Root.f`. Expected 1, got 2."],
            ),
            (
                "f(1, , 2, 3 extra) }",
                vec!["Too many arguments for `Root.f`. Expected 1, got 3."; 2],
            ),
            (
                "g(W(1, 2, : 3)) }",
                vec!["`W` takes one value, so it is written `W(<value>)`."],
            ),
        ] {
            assert_eq!(
                errors_of_page(
                    "struct W(Number)`) iso(`field Root.f(a: Number)`) iso(`field Root.g(w: W)",
                    selection
                ),
                errors,
                "{selection}"
            );
        }
    }

    #[test]
    fn a_list_without_its_closing_bracket_has_no_surplus_items() {
        assert_eq!(
            errors_of_page("field Root.f(a: Number)", "f(1\n2\n3 }"),
            Vec::<String>::new()
        );
    }
}
